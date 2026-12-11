use serde::Deserialize;
use std::fs;
use std::path::PathBuf;
use yiji_bazi_core::birth_time::{
    TRUE_SOLAR_ALGORITHM_VERSION_V2, resolve_birth_time, resolve_birth_time_zoned,
};
use yiji_bazi_core::{DayContextInput, EngineVersions, HourPrecision};

fn versions() -> EngineVersions {
    EngineVersions::default()
}

fn input(local_datetime: &str, iana_timezone: &str) -> DayContextInput {
    DayContextInput {
        local_datetime: local_datetime.into(),
        iana_timezone: iana_timezone.into(),
        hour_known: true,
        day_boundary: "midnight".into(),
        hour_precision: Default::default(),
    }
}

#[derive(Debug, Deserialize)]
struct VectorFile {
    vectors: Vec<Vector>,
}

#[derive(Debug, Deserialize)]
struct Vector {
    id: String,
    #[serde(rename = "localDatetime")]
    local_datetime: String,
    #[serde(rename = "timeZone")]
    time_zone: String,
    longitude: f64,
    #[serde(rename = "offsetMinutes")]
    offset_minutes: Option<f64>,
    #[serde(rename = "effectiveLocalDatetime")]
    effective_local_datetime: Option<String>,
    #[serde(rename = "effectiveLocalDate")]
    effective_local_date: Option<String>,
    #[serde(default)]
    nonexistent: bool,
}

fn load_vectors() -> Vec<Vector> {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("tests/fixtures/true-solar-vectors.json");
    let raw = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read vector fixture at {path:?}: {e}"));
    let file: VectorFile = serde_json::from_str(&raw).expect("vector fixture must be valid JSON");
    file.vectors
}

#[test]
fn true_solar_v2_matches_independent_vectors() {
    for vector in load_vectors() {
        let resolution = resolve_birth_time_zoned(
            input(&vector.local_datetime, &vector.time_zone),
            vector.longitude,
            versions(),
        );

        if vector.nonexistent {
            let error = resolution.unwrap_err();
            assert_eq!(error.code(), "NONEXISTENT_LOCAL_TIME", "{}", vector.id);
            continue;
        }

        let resolution = resolution.unwrap_or_else(|e| panic!("vector {}: {e}", vector.id));
        assert_eq!(
            resolution.algorithm_version, TRUE_SOLAR_ALGORITHM_VERSION_V2,
            "vector {}",
            vector.id
        );
        let true_solar = resolution
            .true_solar
            .unwrap_or_else(|| panic!("vector {}: expected true-solar candidate", vector.id));

        let expected_offset = vector.offset_minutes.unwrap();
        assert!(
            (true_solar.offset_minutes - expected_offset).abs() < 0.001,
            "vector {}: offset {} != expected {}",
            vector.id,
            true_solar.offset_minutes,
            expected_offset
        );
        assert_eq!(
            true_solar.effective_local_datetime,
            vector.effective_local_datetime.unwrap(),
            "vector {}",
            vector.id
        );
        assert_eq!(
            true_solar.local_date,
            vector.effective_local_date.unwrap(),
            "vector {}",
            vector.id
        );
    }
}

#[test]
fn urumqi_v1_and_v2_agree_inside_same_timezone() {
    let i = input("2000-06-15T12:00:00", "Asia/Shanghai");
    let v1 = resolve_birth_time(i.clone(), 87.6168, versions()).unwrap();
    let v2 = resolve_birth_time_zoned(i, 87.6168, versions()).unwrap();
    assert_eq!(
        v1.true_solar.unwrap().effective_local_datetime,
        v2.true_solar.unwrap().effective_local_datetime
    );
}

#[test]
fn unknown_hour_skips_true_solar_candidate_in_v2() {
    let mut i = input("1990-06-15T12:00:00", "Asia/Tokyo");
    i.hour_known = false;
    let resolution = resolve_birth_time_zoned(i, 139.6917, versions()).unwrap();
    assert!(resolution.true_solar.is_none());
    assert!(!resolution.requires_time_basis_choice);
}

#[test]
fn rejects_out_of_range_longitude_in_v2() {
    let error = resolve_birth_time_zoned(
        input("1990-06-15T12:00:00", "Asia/Tokyo"),
        200.0,
        versions(),
    )
    .unwrap_err();
    assert_eq!(error.code(), "INVALID_LONGITUDE");
}

#[test]
fn branch_precision_offers_no_true_solar_candidate() {
    for resolve in [resolve_birth_time, resolve_birth_time_zoned] {
        let resolution = resolve(
            DayContextInput {
                hour_precision: HourPrecision::Branch,
                ..input("1990-08-13T20:00:00", "Asia/Shanghai")
            },
            116.4074,
            versions(),
        )
        .unwrap();
        assert!(resolution.true_solar.is_none());
        assert!(!resolution.requires_time_basis_choice);
        assert_eq!(
            resolution.legal.hour_pillar.unwrap().key(),
            "pillar.bing_xu"
        );
    }
}

#[test]
fn true_solar_hour_strips_dst_exactly_once() {
    for (local, zone, longitude, branch) in [
        ("1990-06-15T12:30:00", "Asia/Shanghai", 116.4074, "_wu"),
        ("1990-06-15T20:30:00", "Europe/Berlin", 13.405, "_xu"),
    ] {
        let resolution =
            resolve_birth_time_zoned(input(local, zone), longitude, versions()).unwrap();
        let hour = resolution.true_solar.unwrap().hour_pillar.unwrap().key();
        assert!(
            hour.ends_with(branch),
            "{zone} {local}: true-solar hour {hour}, expected *{branch}"
        );
    }
}
