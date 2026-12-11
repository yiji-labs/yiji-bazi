//! Thin JSON-in / JSON-out WebAssembly bindings for `yiji-bazi-core`.
//!
//! Returning serialized JSON strings keeps the JS/WASM boundary allocation-simple,
//! deterministic, and strictly aligned with the native Rust `serde` schema.

use serde::Deserialize;
use serde_json::{Value, json};
use wasm_bindgen::prelude::*;
use yiji_bazi_core::birth_time::{
    TRUE_SOLAR_ALGORITHM_VERSION_V2, resolve_birth_time, resolve_birth_time_zoned,
};
use yiji_bazi_core::flying_star::day_flying_stars;
use yiji_bazi_core::ganzhi_search::{GanzhiQuery, YearRange, ganzhi_candidates};
use yiji_bazi_core::lunar::{LunarDateInput, lunar_to_solar};
use yiji_bazi_core::profile::{BaziChartInput, calculate_bazi_chart};
use yiji_bazi_core::{
    DayContextInput, EngineVersions, Pillar, build_relation_graph, calculate_day_context,
    calculate_day_stars,
};

fn ok_json<T: serde::Serialize>(value: T) -> String {
    serde_json::to_string(&json!({ "ok": true, "value": value })).expect("serializable ok payload")
}

fn err_json(code: &str, message: &str) -> String {
    serde_json::to_string(&json!({
        "ok": false,
        "error": { "code": code, "message": message }
    }))
    .expect("serializable error payload")
}

#[wasm_bindgen]
pub fn engine_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[wasm_bindgen]
pub fn calculate_bazi_chart_json(input_json: &str) -> String {
    let input: BaziChartInput = match serde_json::from_str(input_json) {
        Ok(v) => v,
        Err(e) => return err_json("INPUT_SCHEMA_INVALID", &e.to_string()),
    };
    match calculate_bazi_chart(input, EngineVersions::default()) {
        Ok(value) => ok_json(value),
        Err(e) => err_json(e.code(), &e.to_string()),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TrueSolarRequest {
    input: DayContextInput,
    longitude: f64,
    #[serde(default)]
    algorithm_version: Option<String>,
}

#[wasm_bindgen]
pub fn resolve_true_solar_json(input_json: &str) -> String {
    let req: TrueSolarRequest = match serde_json::from_str(input_json) {
        Ok(v) => v,
        Err(e) => return err_json("INPUT_SCHEMA_INVALID", &e.to_string()),
    };
    let res = match req.algorithm_version.as_deref() {
        Some("true-solar-v1") => {
            resolve_birth_time(req.input, req.longitude, EngineVersions::default())
        }
        Some(TRUE_SOLAR_ALGORITHM_VERSION_V2) | None => {
            resolve_birth_time_zoned(req.input, req.longitude, EngineVersions::default())
        }
        Some(other) => {
            return err_json(
                "UNSUPPORTED_ALGORITHM",
                &format!("unknown true solar algorithm: {other}"),
            );
        }
    };
    match res {
        Ok(value) => ok_json(value),
        Err(e) => err_json(e.code(), &e.to_string()),
    }
}

#[wasm_bindgen]
pub fn calculate_day_context_json(input_json: &str) -> String {
    let input: DayContextInput = match serde_json::from_str(input_json) {
        Ok(v) => v,
        Err(e) => return err_json("INPUT_SCHEMA_INVALID", &e.to_string()),
    };
    match calculate_day_context(input, EngineVersions::default()) {
        Ok(value) => ok_json(value),
        Err(e) => err_json(e.code(), &e.to_string()),
    }
}

#[wasm_bindgen]
pub fn day_flying_stars_json(local_date: &str) -> String {
    match chrono::NaiveDate::parse_from_str(local_date, "%Y-%m-%d") {
        Ok(date) => ok_json(day_flying_stars(date)),
        Err(e) => err_json("INVALID_DATE_TIME", &e.to_string()),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DayStarsRequest {
    birth: DayContextInput,
    at: DayContextInput,
}

#[wasm_bindgen]
pub fn calculate_day_stars_json(input_json: &str) -> String {
    let req: DayStarsRequest = match serde_json::from_str(input_json) {
        Ok(v) => v,
        Err(e) => return err_json("INPUT_SCHEMA_INVALID", &e.to_string()),
    };
    match calculate_day_stars(req.birth, req.at, EngineVersions::default()) {
        Ok(value) => ok_json(value),
        Err(e) => err_json(e.code(), &e.to_string()),
    }
}

#[wasm_bindgen]
pub fn lunar_to_solar_json(input_json: &str) -> String {
    let input: LunarDateInput = match serde_json::from_str(input_json) {
        Ok(v) => v,
        Err(e) => return err_json("INPUT_SCHEMA_INVALID", &e.to_string()),
    };
    match lunar_to_solar(&input) {
        Ok(value) => ok_json(value),
        Err(e) => err_json(e.code(), e.code()),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReverseSearchRequest {
    query: GanzhiQuery,
    range: YearRange,
    iana_timezone: String,
    day_boundary: String,
    #[serde(default = "default_limit")]
    limit: usize,
}

fn default_limit() -> usize {
    12
}

#[wasm_bindgen]
pub fn ganzhi_candidates_json(input_json: &str) -> String {
    let req: ReverseSearchRequest = match serde_json::from_str(input_json) {
        Ok(v) => v,
        Err(e) => return err_json("INPUT_SCHEMA_INVALID", &e.to_string()),
    };
    match ganzhi_candidates(
        &req.query,
        req.range,
        &req.iana_timezone,
        &req.day_boundary,
        req.limit.clamp(1, 60),
        EngineVersions::default(),
    ) {
        Ok(candidates) => ok_json(json!({ "candidates": candidates })),
        Err(e) => err_json(e.code(), e.code()),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RelationsRequest {
    pillars: Vec<Value>,
}

#[wasm_bindgen]
pub fn build_relations_json(input_json: &str) -> String {
    let req: RelationsRequest = match serde_json::from_str(input_json) {
        Ok(v) => v,
        Err(e) => return err_json("INPUT_SCHEMA_INVALID", &e.to_string()),
    };
    let mut parsed = Vec::with_capacity(req.pillars.len());
    for item in req.pillars {
        let pillar = match item {
            Value::String(raw) => Pillar::parse(&raw),
            other => serde_json::from_value::<Pillar>(other)
                .map_err(|_| yiji_bazi_core::EngineError::InvalidPillar),
        };
        match pillar {
            Ok(p) => parsed.push(p),
            Err(e) => return err_json(e.code(), &e.to_string()),
        }
    }
    let versions = EngineVersions::default();
    ok_json(build_relation_graph(&parsed, &versions.rule_pack))
}

#[wasm_bindgen]
pub fn parse_pillar_json(raw: &str) -> String {
    match Pillar::parse(raw) {
        Ok(p) => ok_json(json!({
            "stem": p.stem,
            "branch": p.branch,
            "key": p.key(),
            "slug": p.slug(),
            "glyph": p.glyph(),
        })),
        Err(e) => err_json(e.code(), &e.to_string()),
    }
}
