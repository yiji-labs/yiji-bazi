//! Global True Solar Time (真太阳时) resolution with IANA tzdb DST & historical LMT support.
//!
//! Converts legal civil clock readings into True Solar Time candidates using:
//! `true_solar = standard_local + 4 * (longitude - zone_meridian) + equation_of_time(day_of_year)`
//!
//! Key guarantees:
//! - Handles any IANA time zone worldwide (`resolve_birth_time_zoned` / `true-solar-v2`).
//! - Strips Daylight Saving Time (including historical China DST 1986–1991 and US/EU DST)
//!   before applying longitudinal and Equation of Time offsets, without double-subtracting DST.
//! - Respects historical Local Mean Time (LMT) offsets before standard time zones existed.
//! - Skips clock corrections when `HourPrecision::Branch` is used (the user declared a traditional
//!   two-hour earthly-branch slot rather than a wall-clock minute reading).

use crate::{
    DayContextInput, EngineError, EngineVersions, HourPrecision, Pillar, calculate_day_context,
};
use chrono::{Datelike, Duration, LocalResult, NaiveDateTime, TimeZone};
use chrono_tz::{OffsetComponents, Tz};
use serde::{Deserialize, Serialize};

pub const TRUE_SOLAR_ALGORITHM_VERSION: &str = "true-solar-v1";
pub const TRUE_SOLAR_ALGORITHM_VERSION_V2: &str = "true-solar-v2";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BirthTimeCandidate {
    pub effective_local_datetime: String,
    pub local_date: String,
    pub offset_minutes: f64,
    pub year_pillar: Pillar,
    pub month_pillar: Pillar,
    pub day_pillar: Pillar,
    pub hour_pillar: Option<Pillar>,
    pub day_boundary_changes_day_pillar: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BirthTimeResolution {
    pub algorithm_version: String,
    pub legal: BirthTimeCandidate,
    pub true_solar: Option<BirthTimeCandidate>,
    pub requires_time_basis_choice: bool,
}

/// Equation of Time approximation in minutes for a given 1-based day of year.
pub fn equation_of_time_minutes(day_of_year: u32) -> f64 {
    let b = 2.0 * std::f64::consts::PI * (day_of_year as f64 - 81.0) / 364.0;
    9.87 * (2.0 * b).sin() - 7.53 * b.cos() - 1.5 * b.sin()
}

/// True solar offset in minutes relative to the 120°E (UTC+8) standard meridian.
pub fn true_solar_offset_minutes(day_of_year: u32, longitude: f64) -> f64 {
    4.0 * (longitude - 120.0) + equation_of_time_minutes(day_of_year)
}

/// True Solar Time v1 (China UTC+8 / 120°E meridian, longitudes 73°E–136°E).
pub fn resolve_birth_time(
    input: DayContextInput,
    longitude: f64,
    versions: EngineVersions,
) -> Result<BirthTimeResolution, EngineError> {
    if !longitude.is_finite() || !(73.0..=136.0).contains(&longitude) {
        return Err(EngineError::InvalidLongitude);
    }
    let naive = NaiveDateTime::parse_from_str(&input.local_datetime, "%Y-%m-%dT%H:%M:%S")
        .map_err(|_| EngineError::InvalidDateTime)?;
    let legal = candidate(input.clone(), 0.0, versions.clone())?;
    if !input.hour_known || input.hour_precision == HourPrecision::Branch {
        return Ok(BirthTimeResolution {
            algorithm_version: TRUE_SOLAR_ALGORITHM_VERSION.into(),
            legal,
            true_solar: None,
            requires_time_basis_choice: false,
        });
    }

    let raw_offset = true_solar_offset_minutes(naive.ordinal(), longitude);
    let offset_milliseconds = (raw_offset * 60_000.0).round() as i64;
    let effective = naive
        .checked_add_signed(Duration::milliseconds(offset_milliseconds))
        .ok_or(EngineError::InvalidDateTime)?;
    let true_input = DayContextInput {
        local_datetime: effective.format("%Y-%m-%dT%H:%M:%S").to_string(),
        ..input
    };
    let true_solar = candidate(true_input, round_three(raw_offset), versions)?;
    let requires_time_basis_choice = legal.year_pillar != true_solar.year_pillar
        || legal.month_pillar != true_solar.month_pillar
        || legal.day_pillar != true_solar.day_pillar
        || legal.hour_pillar != true_solar.hour_pillar;

    Ok(BirthTimeResolution {
        algorithm_version: TRUE_SOLAR_ALGORITHM_VERSION.into(),
        legal,
        true_solar: Some(true_solar),
        requires_time_basis_choice,
    })
}

/// True Solar Time v2 for any IANA time zone and global longitude (`-180.0..=180.0`).
///
/// Formula: `standard_local + 4 * (longitude - zone_meridian) + EoT(day_of_year)`, where
/// `standard_local` has any active DST offset removed and `zone_meridian` is derived from the
/// time zone's standard (non-DST) UTC offset on that date. Pre-1900 LMT offsets in tzdb
/// naturally converge `zone_meridian` to the city's longitude without special-casing.
///
/// The returned `effective_local_datetime` is projected back onto the zone's civil wall clock
/// via UTC so downstream `calculate_day_context` applies DST removal exactly once, even if
/// the offset crosses a DST transition boundary.
pub fn resolve_birth_time_zoned(
    input: DayContextInput,
    longitude: f64,
    versions: EngineVersions,
) -> Result<BirthTimeResolution, EngineError> {
    if !longitude.is_finite() || !(-180.0..=180.0).contains(&longitude) {
        return Err(EngineError::InvalidLongitude);
    }
    let tz: Tz = input
        .iana_timezone
        .parse()
        .map_err(|_| EngineError::InvalidTimeZone)?;
    let naive = NaiveDateTime::parse_from_str(&input.local_datetime, "%Y-%m-%dT%H:%M:%S")
        .map_err(|_| EngineError::InvalidDateTime)?;
    let local = match tz.from_local_datetime(&naive) {
        LocalResult::Single(value) => value,
        LocalResult::Ambiguous(_, _) => return Err(EngineError::AmbiguousLocalTime),
        LocalResult::None => return Err(EngineError::NonexistentLocalTime),
    };

    let legal = candidate(input.clone(), 0.0, versions.clone())?;
    if !input.hour_known || input.hour_precision == HourPrecision::Branch {
        return Ok(BirthTimeResolution {
            algorithm_version: TRUE_SOLAR_ALGORITHM_VERSION_V2.into(),
            legal,
            true_solar: None,
            requires_time_basis_choice: false,
        });
    }

    let standard_local = local.naive_local() - local.offset().dst_offset();
    let zone_longitude = 15.0 * (local.offset().base_utc_offset().num_seconds() as f64 / 3600.0);
    let raw_offset =
        4.0 * (longitude - zone_longitude) + equation_of_time_minutes(standard_local.ordinal());
    let offset_milliseconds = (raw_offset * 60_000.0).round() as i64;
    let effective_standard = standard_local
        .checked_add_signed(Duration::milliseconds(offset_milliseconds))
        .ok_or(EngineError::InvalidDateTime)?;

    let zone_offset = Duration::seconds(local.offset().base_utc_offset().num_seconds());
    let effective = tz
        .from_utc_datetime(&(effective_standard - zone_offset))
        .naive_local();
    let true_input = DayContextInput {
        local_datetime: effective.format("%Y-%m-%dT%H:%M:%S").to_string(),
        ..input
    };
    let true_solar = candidate(true_input, round_three(raw_offset), versions)?;
    let requires_time_basis_choice = legal.year_pillar != true_solar.year_pillar
        || legal.month_pillar != true_solar.month_pillar
        || legal.day_pillar != true_solar.day_pillar
        || legal.hour_pillar != true_solar.hour_pillar;

    Ok(BirthTimeResolution {
        algorithm_version: TRUE_SOLAR_ALGORITHM_VERSION_V2.into(),
        legal,
        true_solar: Some(true_solar),
        requires_time_basis_choice,
    })
}

fn candidate(
    input: DayContextInput,
    offset_minutes: f64,
    versions: EngineVersions,
) -> Result<BirthTimeCandidate, EngineError> {
    let context = calculate_day_context(input.clone(), versions.clone())?;
    let alternative_boundary = if input.hour_known {
        let boundary = if input.day_boundary == "midnight" {
            "zi-start"
        } else {
            "midnight"
        };
        calculate_day_context(
            DayContextInput {
                day_boundary: boundary.into(),
                ..input.clone()
            },
            versions,
        )?
        .day_pillar
    } else {
        context.day_pillar
    };
    Ok(BirthTimeCandidate {
        effective_local_datetime: input.local_datetime,
        local_date: context.local_date,
        offset_minutes,
        year_pillar: context.year_pillar,
        month_pillar: context.month_pillar,
        day_pillar: context.day_pillar,
        hour_pillar: context.hour_pillar,
        day_boundary_changes_day_pillar: alternative_boundary != context.day_pillar,
    })
}

fn round_three(value: f64) -> f64 {
    (value * 1_000.0).round() / 1_000.0
}
