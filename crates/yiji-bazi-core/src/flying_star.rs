//! Daily Nine Flying Stars (日家紫白九宫) and Three-Harmony Daily Sha Direction (三合日煞).
//!
//! Conventions:
//! - Anchor: first Jia-Zi (甲子) day strictly after the Winter Solstice (Yang Dun, star 1 enters
//!   center, flying forward) and strictly after the Summer Solstice (Yin Dun, star 9 enters
//!   center, flying backward). Solstice dates are evaluated in UTC+8 per traditional almanacs.
//! - Flight path follows the classical Lo Shu sequence:
//!   Center → Qian → Dui → Gen → Li → Kan → Kun → Zhen → Xun.
//! - Emits neutral palace star numbers and directional flags without fortune verdicts.

use chrono::{Datelike, Duration, NaiveDate};
use serde::Serialize;

use crate::{julian_day_at_noon, solar_term_utc};

/// Fixed ordering of the eight outer Lo Shu palaces (excluding center).
pub const PALACE_SLUGS: [&str; 8] = ["kan", "kun", "zhen", "xun", "qian", "dui", "gen", "li"];

/// Lo Shu flight path after center palace.
const FLIGHT_PATH: [&str; 8] = ["qian", "dui", "gen", "li", "kan", "kun", "zhen", "xun"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Dun {
    Yang,
    Yin,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FlyingStarPalace {
    pub palace: &'static str,
    /// Flying star number (`1..=9`).
    pub star: u8,
    /// True if the daily Three-Harmony Sha falls in this palace.
    pub day_sha: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DayFlyingStars {
    pub dun: Dun,
    /// Center palace star (`1..=9`).
    pub center: u8,
    /// Eight outer palaces ordered by `PALACE_SLUGS`.
    pub palaces: Vec<FlyingStarPalace>,
    pub sha_palace: &'static str,
}

fn day_cycle(date: NaiveDate) -> i64 {
    (julian_day_at_noon(date) + 49).rem_euclid(60)
}

fn solstice_date(year: i32, summer: bool) -> NaiveDate {
    let instant = if summer {
        solar_term_utc(year, 90.0, 6, 21)
    } else {
        solar_term_utc(year, 270.0, 12, 22)
    };
    (instant + Duration::hours(8)).date_naive()
}

fn first_jiazi_after(date: NaiveDate) -> NaiveDate {
    let k = day_cycle(date);
    date + Duration::days(60 - k)
}

/// Three-Harmony Daily Sha: Shen-Zi-Chen → South (Li), Yin-Wu-Xu → North (Kan),
/// Hai-Mao-Wei → West (Dui), Si-You-Chou → East (Zhen).
fn sha_palace(branch_index: i64) -> &'static str {
    match branch_index {
        8 | 0 | 4 => "li",
        2 | 6 | 10 => "kan",
        11 | 3 | 7 => "dui",
        _ => "zhen",
    }
}

/// Calculates the daily Nine Flying Stars and Three-Harmony Sha palace for a Gregorian date.
pub fn day_flying_stars(date: NaiveDate) -> DayFlyingStars {
    let year = date.year();
    let (anchor, dun) = (year - 1..=year)
        .flat_map(|y| {
            [
                (first_jiazi_after(solstice_date(y, true)), Dun::Yin),
                (first_jiazi_after(solstice_date(y, false)), Dun::Yang),
            ]
        })
        .filter(|(anchor, _)| *anchor <= date)
        .max_by_key(|(anchor, _)| *anchor)
        .expect("a solstice anchor within the previous year");

    let offset = (date - anchor).num_days();
    let center = match dun {
        Dun::Yang => offset.rem_euclid(9) + 1,
        Dun::Yin => (8 - offset).rem_euclid(9) + 1,
    };
    let star_at = |step: i64| -> u8 {
        let value = match dun {
            Dun::Yang => (center - 1 + step).rem_euclid(9) + 1,
            Dun::Yin => (center - 1 - step).rem_euclid(9) + 1,
        };
        value as u8
    };

    let sha = sha_palace(day_cycle(date) % 12);
    let palaces = PALACE_SLUGS
        .iter()
        .map(|slug| {
            let step = FLIGHT_PATH
                .iter()
                .position(|p| p == slug)
                .expect("palace on path") as i64
                + 1;
            FlyingStarPalace {
                palace: slug,
                star: star_at(step),
                day_sha: *slug == sha,
            }
        })
        .collect();

    DayFlyingStars {
        dun,
        center: center as u8,
        palaces,
        sha_palace: sha,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    fn star(chart: &DayFlyingStars, palace: &str) -> u8 {
        chart
            .palaces
            .iter()
            .find(|p| p.palace == palace)
            .unwrap()
            .star
    }

    #[test]
    fn matches_reference_centers() {
        for (date, center) in [
            ("2026-10-08", 3),
            ("2026-10-09", 2),
            ("2026-06-12", 6),
            ("2024-12-26", 1),
            ("2022-06-01", 7),
        ] {
            assert_eq!(day_flying_stars(d(date)).center, center, "{date}");
        }
    }

    #[test]
    fn yang_dun_flies_forward() {
        let chart = day_flying_stars(d("2026-06-12"));
        assert_eq!(chart.dun, Dun::Yang);
        let expected = [
            ("qian", 7),
            ("dui", 8),
            ("gen", 9),
            ("li", 1),
            ("kan", 2),
            ("kun", 3),
            ("zhen", 4),
            ("xun", 5),
        ];
        for (palace, value) in expected {
            assert_eq!(star(&chart, palace), value, "{palace}");
        }
    }

    #[test]
    fn yin_dun_flies_backward() {
        let chart = day_flying_stars(d("2026-10-08"));
        assert_eq!(chart.dun, Dun::Yin);
        let expected = [
            ("qian", 2),
            ("dui", 1),
            ("gen", 9),
            ("li", 8),
            ("kan", 7),
            ("kun", 6),
            ("zhen", 5),
            ("xun", 4),
        ];
        for (palace, value) in expected {
            assert_eq!(star(&chart, palace), value, "{palace}");
        }
    }

    #[test]
    fn switches_on_first_jiazi_after_solstice() {
        assert_eq!(day_flying_stars(d("2026-08-17")).dun, Dun::Yang);
        let switch = day_flying_stars(d("2026-08-18"));
        assert_eq!((switch.dun, switch.center), (Dun::Yin, 9));
    }

    #[test]
    fn jiazi_on_the_solstice_day_does_not_count() {
        assert_eq!(day_cycle(d("2025-12-21")), 0);
        assert_eq!(day_flying_stars(d("2025-12-21")).dun, Dun::Yin);
        let switch = day_flying_stars(d("2026-02-19"));
        assert_eq!((switch.dun, switch.center), (Dun::Yang, 1));
    }

    #[test]
    fn day_sha_follows_the_triad() {
        let chart = day_flying_stars(d("2026-10-08"));
        assert_eq!(chart.sha_palace, "dui");
        assert_eq!(chart.palaces.iter().filter(|p| p.day_sha).count(), 1);
    }

    #[test]
    fn every_star_appears_once() {
        let mut date = d("2024-01-01");
        while date < d("2028-01-01") {
            let chart = day_flying_stars(date);
            let mut seen: Vec<u8> = chart.palaces.iter().map(|p| p.star).collect();
            seen.push(chart.center);
            seen.sort();
            assert_eq!(seen, (1..=9).collect::<Vec<u8>>(), "{date}");
            date += Duration::days(1);
        }
    }
}
