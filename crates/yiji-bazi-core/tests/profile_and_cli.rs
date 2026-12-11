use serde_json::Value;
use std::io::Write;
use std::process::{Command, Stdio};
use yiji_bazi_core::profile::{BaziChartInput, TimeBasis, calculate_bazi_chart};
use yiji_bazi_core::{DayContextInput, EngineVersions, HourPrecision};

#[test]
fn calculate_bazi_chart_integrates_true_solar_luck_and_stars() {
    let report = calculate_bazi_chart(
        BaziChartInput {
            birth: DayContextInput {
                local_datetime: "1990-01-01T00:30:00".into(),
                iana_timezone: "Asia/Shanghai".into(),
                hour_known: true,
                day_boundary: "midnight".into(),
                hour_precision: HourPrecision::Minute,
            },
            sex: "male".into(),
            at: Some(DayContextInput {
                local_datetime: "2026-06-15T12:00:00".into(),
                iana_timezone: "Asia/Shanghai".into(),
                hour_known: true,
                day_boundary: "midnight".into(),
                hour_precision: HourPrecision::Minute,
            }),
            longitude: Some(87.6168),
            time_basis: TimeBasis::TrueSolar,
        },
        EngineVersions::default(),
    )
    .unwrap();

    assert_eq!(report.time_basis_used, TimeBasis::TrueSolar);
    assert!(report.effective_birth_datetime.starts_with("1989-12-31"));
    assert!(
        report
            .true_solar_resolution
            .as_ref()
            .unwrap()
            .requires_time_basis_choice
    );
    assert_eq!(report.columns.len(), 8);
    assert_eq!(report.natal_stars.len(), 4);
    assert_eq!(report.luck_cycles.len(), 12);
    assert_eq!(report.transit_years.len(), 10);
    assert!(report.kong_wang.is_some());
    assert_eq!(
        report.surface_elements.wood
            + report.surface_elements.fire
            + report.surface_elements.earth
            + report.surface_elements.metal
            + report.surface_elements.water,
        8
    );
}

#[test]
fn cli_subcommands_and_json_mode_work() {
    let bin = env!("CARGO_BIN_EXE_yiji-bazi");

    let out = Command::new(bin)
        .args([
            "chart",
            "--datetime",
            "1995-08-15T07:30:00",
            "--sex",
            "female",
            "--lon",
            "104.0668",
            "--tz",
            "Asia/Shanghai",
            "--at",
            "2026-12-11T12:00:00",
        ])
        .output()
        .expect("run chart subcommand");
    assert!(out.status.success());
    let parsed: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(parsed["ok"], true);
    assert_eq!(parsed["value"]["timeBasisUsed"], "trueSolar");

    let reverse = Command::new(bin)
        .args([
            "reverse", "--year", "戊辰", "--month", "己未", "--day", "辛未", "--hour", "甲午",
            "--min", "1950", "--max", "2020",
        ])
        .output()
        .expect("run reverse subcommand");
    assert!(reverse.status.success());
    let rev_json: Value = serde_json::from_slice(&reverse.stdout).unwrap();
    assert_eq!(rev_json["ok"], true);
    assert!(
        rev_json["value"]["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["localDate"] == "1988-07-15")
    );

    let mut child = Command::new(bin)
        .arg("json")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn json mode");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(br#"{"operation":"day-flying-stars","localDate":"2026-10-08"}"#)
        .unwrap();
    let json_out = child.wait_with_output().unwrap();
    assert!(json_out.status.success());
    let fly: Value = serde_json::from_slice(&json_out.stdout).unwrap();
    assert_eq!(fly["ok"], true);
    assert_eq!(fly["value"]["center"], 3);
    assert_eq!(fly["value"]["shaPalace"], "dui");
}
