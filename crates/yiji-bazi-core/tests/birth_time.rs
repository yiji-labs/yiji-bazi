use yiji_bazi_core::birth_time::{TRUE_SOLAR_ALGORITHM_VERSION, resolve_birth_time};
use yiji_bazi_core::{DayContextInput, EngineVersions};

fn versions() -> EngineVersions {
    EngineVersions::default()
}

fn input(local_datetime: &str, hour_known: bool) -> DayContextInput {
    DayContextInput {
        local_datetime: local_datetime.into(),
        iana_timezone: "Asia/Shanghai".into(),
        hour_known,
        day_boundary: "midnight".into(),
        hour_precision: Default::default(),
    }
}

#[test]
fn urumqi_true_solar_candidate_crosses_previous_date() {
    let resolution =
        resolve_birth_time(input("1990-01-01T00:30:00", true), 87.6168, versions()).unwrap();
    assert_eq!(resolution.algorithm_version, TRUE_SOLAR_ALGORITHM_VERSION);
    assert!(resolution.true_solar.as_ref().unwrap().offset_minutes < -120.0);
    assert_eq!(resolution.legal.local_date, "1990-01-01");
    assert_eq!(
        resolution.true_solar.as_ref().unwrap().local_date,
        "1989-12-31"
    );
    assert!(resolution.requires_time_basis_choice);
}

#[test]
fn unknown_hour_has_no_alternative_candidate() {
    let resolution =
        resolve_birth_time(input("1990-01-01T12:00:00", false), 87.6168, versions()).unwrap();
    assert!(resolution.true_solar.is_none());
    assert!(!resolution.requires_time_basis_choice);
    assert!(!resolution.legal.day_boundary_changes_day_pillar);
}

#[test]
fn day_boundary_choice_is_only_required_during_zi_hour() {
    let near_midnight =
        resolve_birth_time(input("1990-01-01T23:30:00", true), 121.4737, versions()).unwrap();
    assert!(near_midnight.legal.day_boundary_changes_day_pillar);
    let noon =
        resolve_birth_time(input("1990-01-01T12:00:00", true), 121.4737, versions()).unwrap();
    assert!(!noon.legal.day_boundary_changes_day_pillar);
}

#[test]
fn rejects_longitude_outside_v1_bounds() {
    let error =
        resolve_birth_time(input("1990-01-01T12:00:00", true), 180.0, versions()).unwrap_err();
    assert_eq!(error.code(), "INVALID_LONGITUDE");
}
