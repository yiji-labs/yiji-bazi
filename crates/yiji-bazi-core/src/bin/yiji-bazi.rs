//! `yiji-bazi` — Native CLI for the deterministic `yiji-bazi-core` engine.
//!
//! Supports both ergonomic subcommands (`chart`, `solar-time`, `day`, `lunar`, `reverse`,
//! `relations`, `stars`) and `stdin` JSON operation mode (`yiji-bazi json`) for batch pipelines.

use serde::Deserialize;
use serde_json::{Value, json};
use std::env;
use std::io::{self, Read};
use yiji_bazi_core::birth_time::{
    TRUE_SOLAR_ALGORITHM_VERSION_V2, resolve_birth_time, resolve_birth_time_zoned,
};
use yiji_bazi_core::flying_star::day_flying_stars;
use yiji_bazi_core::ganzhi_search::{GanzhiQuery, YearRange, ganzhi_candidates};
use yiji_bazi_core::lunar::{LunarDateInput, lunar_to_solar};
use yiji_bazi_core::profile::{BaziChartInput, TimeBasis, calculate_bazi_chart};
use yiji_bazi_core::{
    BirthInput, DayContextInput, EngineVersions, HourPrecision, Pillar, build_relation_graph,
    calculate_chart, calculate_day_context, calculate_day_stars, chart_time_ruler,
};

#[derive(Deserialize)]
#[serde(tag = "operation", rename_all = "kebab-case")]
enum JsonCommand {
    BaziChart {
        #[serde(flatten)]
        input: BaziChartInput,
    },
    DayContext {
        input: DayContextInput,
    },
    Chart {
        input: BirthInput,
    },
    BirthTimeResolution {
        input: DayContextInput,
        longitude: f64,
        #[serde(default, rename = "algorithmVersion")]
        algorithm_version: Option<String>,
    },
    DayStars {
        birth: DayContextInput,
        at: DayContextInput,
    },
    LunarToSolar {
        input: LunarDateInput,
    },
    GanzhiCandidates {
        query: GanzhiQuery,
        range: YearRange,
        #[serde(rename = "ianaTimezone")]
        iana_timezone: String,
        #[serde(rename = "dayBoundary")]
        day_boundary: String,
        #[serde(default = "default_candidate_limit")]
        limit: usize,
    },
    DayFlyingStars {
        #[serde(rename = "localDate")]
        local_date: String,
    },
    Relations {
        pillars: Vec<Pillar>,
    },
    ChartTimeRuler {
        #[serde(rename = "dayMaster")]
        day_master: yiji_bazi_core::HeavenlyStem,
        year: i32,
        #[serde(rename = "timeZone")]
        time_zone: String,
        #[serde(rename = "dayBoundary")]
        day_boundary: String,
    },
}

fn default_candidate_limit() -> usize {
    12
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help" | "help") {
        print_help();
        return;
    }
    if matches!(args[0].as_str(), "-V" | "--version") {
        println!("yiji-bazi {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    let versions = EngineVersions::default();
    let result = match args[0].as_str() {
        "json" => run_json_stdin(versions),
        "chart" => run_chart(&args[1..], versions),
        "solar-time" => run_solar_time(&args[1..], versions),
        "day" => run_day(&args[1..], versions),
        "lunar" => run_lunar(&args[1..]),
        "reverse" => run_reverse(&args[1..], versions),
        "relations" => run_relations(&args[1..], versions),
        other => fail(&format!("UNKNOWN_SUBCOMMAND: {other}")),
    };
    println!(
        "{}",
        serde_json::to_string_pretty(&result).expect("serializable JSON output")
    );
}

fn print_help() {
    println!(
        r#"yiji-bazi {} — Deterministic Chinese Sexagenary (Ganzhi) & BaZi CLI

USAGE:
  yiji-bazi chart --datetime YYYY-MM-DDTHH:MM:SS --sex male|female [OPTIONS]
  yiji-bazi solar-time --datetime YYYY-MM-DDTHH:MM:SS --lon <DEG> [--tz Asia/Shanghai]
  yiji-bazi day --date YYYY-MM-DD [--time HH:MM:SS] [--tz Asia/Shanghai]
  yiji-bazi lunar --year <Y> --month <M> --day <D> [--leap]
  yiji-bazi reverse --year <P> --month <P> --day <P> --hour <P> [--min 1900 --max 2100]
  yiji-bazi relations <PILLAR> <PILLAR> [...]
  yiji-bazi json < request.json

OPTIONS:
  --tz <IANA>             IANA time zone (default: Asia/Shanghai)
  --lon <DEGREES>         Longitude (-180..180) for global True Solar Time v2
  --basis true-solar|legal  Time basis when --lon is supplied (default: true-solar)
  --boundary midnight|zi-start  Day boundary rule (default: midnight)
  --at YYYY-MM-DDTHH:MM:SS  Observation timestamp for active luck & transit pillars
  --hour-unknown          Omit hour pillar when birth hour is unknown

Interactive True Solar Time chart & 7-volume Personal Blueprint:
  Global: https://yijijournal.com/?utm_source=cli&utm_medium=help&utm_campaign=yiji-bazi
  CN:     https://www.jiazidiary.com/?utm_source=cli&utm_medium=help&utm_campaign=yiji-bazi"#,
        env!("CARGO_PKG_VERSION")
    );
}

fn flag_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find(|pair| pair[0] == name)
        .map(|pair| pair[1].clone())
}

fn has_flag(args: &[String], name: &str) -> bool {
    args.iter().any(|arg| arg == name)
}

fn run_chart(args: &[String], versions: EngineVersions) -> Value {
    let datetime = flag_value(args, "--datetime").unwrap_or_else(|| fail("MISSING_DATETIME"));
    let sex = flag_value(args, "--sex").unwrap_or_else(|| fail("MISSING_SEX"));
    let tz = flag_value(args, "--tz").unwrap_or_else(|| "Asia/Shanghai".into());
    let boundary = flag_value(args, "--boundary").unwrap_or_else(|| "midnight".into());
    let hour_known = !has_flag(args, "--hour-unknown");
    let longitude = flag_value(args, "--lon").map(|raw| {
        raw.parse::<f64>()
            .unwrap_or_else(|_| fail("INVALID_LONGITUDE"))
    });
    let time_basis = match flag_value(args, "--basis").as_deref() {
        Some("legal") => TimeBasis::Legal,
        _ => TimeBasis::TrueSolar,
    };
    let at = flag_value(args, "--at").map(|local_datetime| DayContextInput {
        local_datetime,
        iana_timezone: tz.clone(),
        hour_known: true,
        day_boundary: boundary.clone(),
        hour_precision: HourPrecision::Minute,
    });
    let input = BaziChartInput {
        birth: DayContextInput {
            local_datetime: datetime,
            iana_timezone: tz,
            hour_known,
            day_boundary: boundary,
            hour_precision: HourPrecision::Minute,
        },
        sex,
        at,
        longitude,
        time_basis,
    };
    match calculate_bazi_chart(input, versions) {
        Ok(value) => json!({ "ok": true, "value": value }),
        Err(err) => fail(err.code()),
    }
}

fn run_solar_time(args: &[String], versions: EngineVersions) -> Value {
    let datetime = flag_value(args, "--datetime").unwrap_or_else(|| fail("MISSING_DATETIME"));
    let lon_raw = flag_value(args, "--lon").unwrap_or_else(|| fail("MISSING_LONGITUDE"));
    let longitude: f64 = lon_raw
        .parse()
        .unwrap_or_else(|_| fail("INVALID_LONGITUDE"));
    let tz = flag_value(args, "--tz").unwrap_or_else(|| "Asia/Shanghai".into());
    let boundary = flag_value(args, "--boundary").unwrap_or_else(|| "midnight".into());
    let input = DayContextInput {
        local_datetime: datetime,
        iana_timezone: tz,
        hour_known: true,
        day_boundary: boundary,
        hour_precision: HourPrecision::Minute,
    };
    match resolve_birth_time_zoned(input, longitude, versions) {
        Ok(value) => json!({ "ok": true, "value": value }),
        Err(err) => fail(err.code()),
    }
}

fn run_day(args: &[String], versions: EngineVersions) -> Value {
    let date = flag_value(args, "--date").unwrap_or_else(|| fail("MISSING_DATE"));
    let time = flag_value(args, "--time").unwrap_or_else(|| "12:00:00".into());
    let tz = flag_value(args, "--tz").unwrap_or_else(|| "Asia/Shanghai".into());
    let boundary = flag_value(args, "--boundary").unwrap_or_else(|| "midnight".into());
    let naive_date = chrono::NaiveDate::parse_from_str(&date, "%Y-%m-%d")
        .unwrap_or_else(|_| fail("INVALID_DATE_TIME"));
    let ctx = calculate_day_context(
        DayContextInput {
            local_datetime: format!("{date}T{time}"),
            iana_timezone: tz,
            hour_known: true,
            day_boundary: boundary,
            hour_precision: HourPrecision::Minute,
        },
        versions,
    )
    .unwrap_or_else(|err| fail(err.code()));
    let flying_stars = day_flying_stars(naive_date);
    json!({ "ok": true, "value": { "dayContext": ctx, "flyingStars": flying_stars } })
}

fn run_lunar(args: &[String]) -> Value {
    let year: u16 = flag_value(args, "--year")
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| fail("INVALID_LUNAR_YEAR"));
    let month: u8 = flag_value(args, "--month")
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| fail("INVALID_LUNAR_MONTH"));
    let day: u8 = flag_value(args, "--day")
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| fail("INVALID_LUNAR_DAY"));
    let is_leap_month = has_flag(args, "--leap");
    match lunar_to_solar(&LunarDateInput {
        year,
        month,
        day,
        is_leap_month,
    }) {
        Ok(value) => json!({ "ok": true, "value": value }),
        Err(err) => fail(err.code()),
    }
}

fn run_reverse(args: &[String], versions: EngineVersions) -> Value {
    let parse = |flag: &str| {
        let raw = flag_value(args, flag).unwrap_or_else(|| fail("MISSING_PILLAR"));
        Pillar::parse(&raw).unwrap_or_else(|err| fail(err.code()))
    };
    let query = GanzhiQuery {
        year: parse("--year"),
        month: parse("--month"),
        day: parse("--day"),
        hour: parse("--hour"),
    };
    let min: i32 = flag_value(args, "--min")
        .and_then(|v| v.parse().ok())
        .unwrap_or(1900);
    let max: i32 = flag_value(args, "--max")
        .and_then(|v| v.parse().ok())
        .unwrap_or(2100);
    let tz = flag_value(args, "--tz").unwrap_or_else(|| "Asia/Shanghai".into());
    let boundary = flag_value(args, "--boundary").unwrap_or_else(|| "midnight".into());
    let limit: usize = flag_value(args, "--limit")
        .and_then(|v| v.parse().ok())
        .unwrap_or(12)
        .clamp(1, 60);
    match ganzhi_candidates(
        &query,
        YearRange { min, max },
        &tz,
        &boundary,
        limit,
        versions,
    ) {
        Ok(candidates) => json!({ "ok": true, "value": { "candidates": candidates } }),
        Err(err) => fail(err.code()),
    }
}

fn run_relations(args: &[String], versions: EngineVersions) -> Value {
    if args.len() < 2 {
        fail("AT_LEAST_TWO_PILLARS_REQUIRED");
    }
    let pillars: Vec<Pillar> = args
        .iter()
        .map(|raw| Pillar::parse(raw).unwrap_or_else(|err| fail(err.code())))
        .collect();
    let graph = build_relation_graph(&pillars, &versions.rule_pack);
    json!({ "ok": true, "value": graph })
}

fn run_json_stdin(versions: EngineVersions) -> Value {
    let mut raw = String::new();
    if io::stdin().read_to_string(&mut raw).is_err() {
        fail("INPUT_READ_FAILED");
    }
    let command: JsonCommand = match serde_json::from_str(&raw) {
        Ok(value) => value,
        Err(_) => fail("INPUT_SCHEMA_INVALID"),
    };
    match command {
        JsonCommand::BaziChart { input } => match calculate_bazi_chart(input, versions) {
            Ok(value) => json!({ "ok": true, "value": value }),
            Err(err) => fail(err.code()),
        },
        JsonCommand::DayContext { input } => match calculate_day_context(input, versions) {
            Ok(value) => json!({ "ok": true, "value": value }),
            Err(err) => fail(err.code()),
        },
        JsonCommand::Chart { input } => match calculate_chart(input, versions) {
            Ok(value) => json!({ "ok": true, "value": value }),
            Err(err) => fail(err.code()),
        },
        JsonCommand::BirthTimeResolution {
            input,
            longitude,
            algorithm_version,
        } => {
            let resolved = if algorithm_version.as_deref() == Some(TRUE_SOLAR_ALGORITHM_VERSION_V2)
            {
                resolve_birth_time_zoned(input, longitude, versions)
            } else {
                resolve_birth_time(input, longitude, versions)
            };
            match resolved {
                Ok(value) => json!({ "ok": true, "value": value }),
                Err(err) => fail(err.code()),
            }
        }
        JsonCommand::DayStars { birth, at } => match calculate_day_stars(birth, at, versions) {
            Ok(value) => json!({ "ok": true, "value": value }),
            Err(err) => fail(err.code()),
        },
        JsonCommand::LunarToSolar { input } => match lunar_to_solar(&input) {
            Ok(value) => json!({ "ok": true, "value": value }),
            Err(err) => fail(err.code()),
        },
        JsonCommand::GanzhiCandidates {
            query,
            range,
            iana_timezone,
            day_boundary,
            limit,
        } => match ganzhi_candidates(
            &query,
            range,
            &iana_timezone,
            &day_boundary,
            limit.clamp(1, 60),
            versions,
        ) {
            Ok(candidates) => json!({ "ok": true, "value": { "candidates": candidates } }),
            Err(err) => fail(err.code()),
        },
        JsonCommand::DayFlyingStars { local_date } => {
            match chrono::NaiveDate::parse_from_str(&local_date, "%Y-%m-%d") {
                Ok(date) => json!({ "ok": true, "value": day_flying_stars(date) }),
                Err(_) => fail("INPUT_SCHEMA_INVALID"),
            }
        }
        JsonCommand::Relations { pillars } => {
            json!({ "ok": true, "value": build_relation_graph(&pillars, &versions.rule_pack) })
        }
        JsonCommand::ChartTimeRuler {
            day_master,
            year,
            time_zone,
            day_boundary,
        } => {
            if !(1600..=2400).contains(&year) {
                fail("INVALID_YEAR");
            }
            match chart_time_ruler(day_master, year, &time_zone, &day_boundary) {
                Ok(value) => json!({ "ok": true, "value": value }),
                Err(err) => fail(err.code()),
            }
        }
    }
}

fn fail(code: &str) -> ! {
    println!("{}", json!({ "ok": false, "error": { "code": code } }));
    std::process::exit(2)
}
