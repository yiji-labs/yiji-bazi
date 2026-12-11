//! Reverse Ganzhi Search: given Four Pillars (Year, Month, Day, Hour), find every matching
//! Gregorian date and two-hour window inside a year range.
//!
//! Uses modular arithmetic to prune the search space from decades down to a handful of candidate
//! dates, then re-verifies every candidate through the forward [`calculate_day_context`] engine
//! so astronomical solar-term boundaries, DST rules, and `zi-start` / `midnight` day boundaries
//! stay 100% consistent with forward casting.

use crate::{DayContextInput, EngineVersions, Pillar, calculate_day_context, julian_day_at_noon};
use chrono::{Datelike, Days, NaiveDate};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Four Pillars to search for.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GanzhiQuery {
    pub year: Pillar,
    pub month: Pillar,
    pub day: Pillar,
    pub hour: Pillar,
}

/// Inclusive Gregorian year window to search.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct YearRange {
    pub min: i32,
    pub max: i32,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GanzhiCandidate {
    /// ISO `YYYY-MM-DD` Gregorian date.
    pub local_date: String,
    /// Representative `HH:MM:SS` probe timestamp inside the two-hour branch slot.
    pub local_time: String,
    pub year: i32,
    pub month: u32,
    pub day: u32,
    /// Two-hour branch window formatted as `23:00–01:00`.
    pub hour_window: String,
    /// True when a `zi-start` Zi hour spans midnight from `23:00` into the next day.
    pub ends_on_next_day: bool,
    pub lunar_display: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GanzhiSearchError {
    /// `range.min > range.max`.
    InvalidRange,
}

impl GanzhiSearchError {
    pub fn code(self) -> &'static str {
        match self {
            Self::InvalidRange => "GANZHI_RANGE_INVALID",
        }
    }
}

fn probe_hours(branch_index: usize) -> [u32; 2] {
    [
        ((branch_index * 2 + 23) % 24) as u32,
        ((branch_index * 2) % 24) as u32,
    ]
}

/// Formats the traditional two-hour branch window (e.g., `"23:00–01:00"` for `Zi`).
pub fn hour_window(branch_index: usize) -> String {
    let start = (branch_index * 2 + 23) % 24;
    format!("{:02}:00–{:02}:00", start, (start + 2) % 24)
}

fn day_cycle_index(date: NaiveDate) -> i64 {
    (julian_day_at_noon(date) + 49).rem_euclid(60)
}

fn candidate_years(year_pillar: Pillar, range: YearRange) -> Vec<i32> {
    (range.min..=range.max)
        .filter(|year| {
            let cycle = (year - 4).rem_euclid(60);
            Pillar::from_cycle(cycle) == year_pillar
        })
        .collect()
}

fn matching_days(day_cycle: i64, month_branch_index: usize, ganzhi_year: i32) -> Vec<NaiveDate> {
    let ordinal = (month_branch_index as i32 - 2).rem_euclid(12);
    let mut start_month = 2 + ordinal;
    let mut start_year = ganzhi_year;
    if start_month > 12 {
        start_month -= 12;
        start_year += 1;
    }
    let Some(anchor) = NaiveDate::from_ymd_opt(start_year, start_month as u32, 1) else {
        return Vec::new();
    };
    let mut dates: BTreeSet<NaiveDate> = BTreeSet::new();
    for offset in -3_i64..=40 {
        let Some(day) = shift(anchor, offset) else {
            continue;
        };
        if day_cycle_index(day) != day_cycle {
            continue;
        }
        for neighbour in -1_i64..=1 {
            if let Some(shifted) = shift(day, neighbour) {
                dates.insert(shifted);
            }
        }
    }
    dates.into_iter().collect()
}

fn shift(date: NaiveDate, days: i64) -> Option<NaiveDate> {
    if days >= 0 {
        date.checked_add_days(Days::new(days as u64))
    } else {
        date.checked_sub_days(Days::new((-days) as u64))
    }
}

/// Finds every Gregorian date and two-hour window in `range` whose forward-cast Four Pillars
/// match `query` under the given `iana_timezone` and `day_boundary` (`"midnight"` or `"zi-start"`).
pub fn ganzhi_candidates(
    query: &GanzhiQuery,
    range: YearRange,
    iana_timezone: &str,
    day_boundary: &str,
    limit: usize,
    versions: EngineVersions,
) -> Result<Vec<GanzhiCandidate>, GanzhiSearchError> {
    if range.min > range.max {
        return Err(GanzhiSearchError::InvalidRange);
    }
    let hour_branch = query.hour.branch.index();
    let probes = probe_hours(hour_branch);
    let window = hour_window(hour_branch);

    let target_day_cycle = (0..60)
        .find(|cycle| Pillar::from_cycle(*cycle) == query.day)
        .map(i64::from);
    let Some(target_day_cycle) = target_day_cycle else {
        return Ok(Vec::new());
    };

    let mut found: Vec<(NaiveDate, u32, GanzhiCandidate)> = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();

    'years: for year in candidate_years(query.year, range) {
        for date in matching_days(target_day_cycle, query.month.branch.index(), year) {
            for probe in probes {
                if found.len() >= limit.saturating_mul(2) {
                    break 'years;
                }
                if date.year() < range.min || date.year() > range.max {
                    continue;
                }
                let input = DayContextInput {
                    local_datetime: format!("{date}T{probe:02}:00:00"),
                    iana_timezone: iana_timezone.to_string(),
                    hour_known: true,
                    day_boundary: day_boundary.to_string(),
                    hour_precision: Default::default(),
                };
                let Ok(context) = calculate_day_context(input, versions.clone()) else {
                    continue;
                };
                if context.year_pillar != query.year
                    || context.month_pillar != query.month
                    || context.day_pillar != query.day
                    || context.hour_pillar != Some(query.hour)
                {
                    continue;
                }
                let id = format!("{date}-{window}");
                if !seen.insert(id) {
                    continue;
                }
                found.push((
                    date,
                    probe,
                    GanzhiCandidate {
                        local_date: date.to_string(),
                        local_time: format!("{probe:02}:00:00"),
                        year: date.year(),
                        month: date.month(),
                        day: date.day(),
                        hour_window: window.clone(),
                        ends_on_next_day: false,
                        lunar_display: context.lunar_display,
                    },
                ));
            }
        }
    }

    found.sort_by_key(|(date, probe, _)| (*date, *probe));
    Ok(merge_zi(found, &window, limit))
}

fn merge_zi(
    candidates: Vec<(NaiveDate, u32, GanzhiCandidate)>,
    window: &str,
    limit: usize,
) -> Vec<GanzhiCandidate> {
    let zi_window = hour_window(0);
    let mut skip: BTreeSet<(NaiveDate, u32)> = BTreeSet::new();
    let mut out: Vec<GanzhiCandidate> = Vec::new();
    for (date, probe, candidate) in &candidates {
        if skip.contains(&(*date, *probe)) {
            continue;
        }
        let late_zi = window == zi_window && *probe == 23;
        let partner = late_zi
            .then(|| shift(*date, 1))
            .flatten()
            .and_then(|next| {
                candidates
                    .iter()
                    .find(|(other, hour, _)| *other == next && *hour == 0)
            })
            .map(|(other, hour, _)| (*other, *hour));
        let mut value = candidate.clone();
        if let Some(key) = partner {
            skip.insert(key);
            value.ends_on_next_day = true;
        }
        out.push(value);
        if out.len() >= limit {
            break;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EarthlyBranch, HeavenlyStem};

    fn versions() -> EngineVersions {
        EngineVersions::default()
    }

    fn cast(local_datetime: &str, day_boundary: &str) -> crate::DayContext {
        calculate_day_context(
            DayContextInput {
                local_datetime: local_datetime.to_string(),
                iana_timezone: "Asia/Shanghai".into(),
                hour_known: true,
                day_boundary: day_boundary.to_string(),
                hour_precision: Default::default(),
            },
            versions(),
        )
        .expect("cast")
    }

    fn search(local_datetime: &str, day_boundary: &str) -> Vec<GanzhiCandidate> {
        let context = cast(local_datetime, day_boundary);
        let query = GanzhiQuery {
            year: context.year_pillar,
            month: context.month_pillar,
            day: context.day_pillar,
            hour: context.hour_pillar.expect("hour"),
        };
        ganzhi_candidates(
            &query,
            YearRange {
                min: 1900,
                max: 2026,
            },
            "Asia/Shanghai",
            day_boundary,
            12,
            versions(),
        )
        .expect("search")
    }

    #[test]
    fn every_candidate_recasts_to_the_query() {
        for moment in [
            "1988-07-15T13:00:00",
            "1996-02-05T05:00:00",
            "2003-11-30T21:00:00",
            "2020-01-01T00:00:00",
        ] {
            let expected = cast(moment, "midnight");
            for candidate in search(moment, "midnight") {
                let recast = cast(
                    &format!("{}T{}", candidate.local_date, candidate.local_time),
                    "midnight",
                );
                assert_eq!(recast.year_pillar, expected.year_pillar, "{moment}");
                assert_eq!(recast.month_pillar, expected.month_pillar, "{moment}");
                assert_eq!(recast.day_pillar, expected.day_pillar, "{moment}");
                assert_eq!(recast.hour_pillar, expected.hour_pillar, "{moment}");
            }
        }
    }

    #[test]
    fn the_actual_birthday_is_among_the_candidates() {
        for moment in [
            "1988-07-15T13:00:00",
            "1975-03-08T09:00:00",
            "2011-12-24T17:00:00",
        ] {
            let date = &moment[..10];
            let candidates = search(moment, "midnight");
            assert!(candidates.iter().any(|item| item.local_date == date));
        }
    }

    #[test]
    fn late_zi_under_zi_start_is_found() {
        let candidates = search("1980-09-01T23:00:00", "zi-start");
        assert!(
            candidates
                .iter()
                .any(|item| item.local_date == "1980-09-01")
        );
    }

    #[test]
    fn zi_halves_merge_into_one_row() {
        let candidates = search("1980-09-01T23:00:00", "zi-start");
        let merged = candidates
            .iter()
            .find(|item| item.local_date == "1980-09-01")
            .expect("late zi row");
        assert_eq!(merged.hour_window, hour_window(0));
        assert_eq!(merged.local_time, "23:00:00");
        assert!(merged.ends_on_next_day);
        assert!(
            !candidates
                .iter()
                .any(|item| item.local_date == "1980-09-02")
        );
    }

    #[test]
    fn under_midnight_the_two_probes_of_one_day_collapse() {
        let candidates = search("2020-01-01T00:00:00", "midnight");
        let same_day: Vec<_> = candidates
            .iter()
            .filter(|item| item.local_date == "2020-01-01")
            .collect();
        assert_eq!(same_day.len(), 1);
        assert!(!same_day[0].ends_on_next_day);
    }

    #[test]
    fn the_year_pillar_narrows_two_centuries_to_a_handful() {
        let context = cast("1988-07-15T13:00:00", "midnight");
        let years = candidate_years(
            context.year_pillar,
            YearRange {
                min: 1827,
                max: 2026,
            },
        );
        assert_eq!(years, vec![1868, 1928, 1988]);
    }

    #[test]
    fn hour_windows_format_consistently() {
        assert_eq!(hour_window(0), "23:00–01:00");
        assert_eq!(hour_window(1), "01:00–03:00");
        assert_eq!(hour_window(6), "11:00–13:00");
        assert_eq!(hour_window(11), "21:00–23:00");
    }

    #[test]
    fn inverted_range_is_refused() {
        let context = cast("1988-07-15T13:00:00", "midnight");
        let query = GanzhiQuery {
            year: context.year_pillar,
            month: context.month_pillar,
            day: context.day_pillar,
            hour: context.hour_pillar.expect("hour"),
        };
        let result = ganzhi_candidates(
            &query,
            YearRange {
                min: 2026,
                max: 1900,
            },
            "Asia/Shanghai",
            "midnight",
            12,
            versions(),
        );
        assert_eq!(result.err(), Some(GanzhiSearchError::InvalidRange));
    }

    #[test]
    fn probes_fall_inside_their_own_branch() {
        for branch in 0..12_usize {
            for probe in probe_hours(branch) {
                let expected = crate::EarthlyBranch::from_index((probe.div_ceil(2) % 12) as i32);
                assert_eq!(expected, EarthlyBranch::from_index(branch as i32));
            }
        }
    }

    #[test]
    fn month_stem_matches_five_tigers_rule() {
        let context = cast("1988-07-15T13:00:00", "midnight");
        let derived = HeavenlyStem::from_index(
            ((context.year_pillar.stem.index() % 5) * 2
                + 2
                + (context.month_pillar.branch.index() as i32 - 2).rem_euclid(12) as usize)
                as i32,
        );
        assert_eq!(derived, context.month_pillar.stem);
    }
}
