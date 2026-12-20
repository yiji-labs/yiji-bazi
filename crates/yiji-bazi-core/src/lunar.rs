//! Chinese lunisolar (lunar) date to Gregorian (solar) date conversion.
//!
//! Uses the same underlying calendar table as `calculate_day_context`'s forward
//! `lunar_display` conversion so forward and reverse conversions remain mutually consistent,
//! including leap-month validation.

use lunar_lite::{LunarDate, SolarDate};
use serde::{Deserialize, Serialize};

/// First lunar year covered by the conversions.
const MIN_LUNAR_YEAR: u16 = 1901;
/// Last lunar year covered by the conversions.
const MAX_LUNAR_YEAR: u16 = 2100;

const NUMERALS: [char; 10] = ['〇', '一', '二', '三', '四', '五', '六', '七', '八', '九'];
const MONTH_NAMES: [&str; 12] = [
    "正月", "二月", "三月", "四月", "五月", "六月", "七月", "八月", "九月", "十月", "冬月", "腊月",
];

fn in_range(year: i32) -> bool {
    (i32::from(MIN_LUNAR_YEAR)..=i32::from(MAX_LUNAR_YEAR)).contains(&year)
}

/// Canonical display string, such as `二〇二四　甲辰、龙年　正月　初一`.
fn format_lunar(lunar: &LunarDate) -> String {
    let year: String = lunar
        .year
        .to_string()
        .chars()
        .map(|digit| NUMERALS[digit.to_digit(10).unwrap_or(0) as usize])
        .collect();
    let stem_branch = lunar_lite::lunar_year_stem_branch(lunar.year);
    let leap = if lunar.is_leap_month { "闰" } else { "" };
    format!(
        "{year}　{stem_branch}、{}年　{leap}{}　{}",
        stem_branch.branch().chinese_zodiac(),
        MONTH_NAMES[usize::from(lunar.month - 1)],
        lunar.chinese_day_name(),
    )
}

/// Converts a Gregorian date into its canonical lunar display string, or `None` when the
/// date falls outside lunar years `MIN_LUNAR_YEAR..=MAX_LUNAR_YEAR`.
pub fn solar_to_lunar_display(year: i32, month: u32, day: u32) -> Option<String> {
    let solar = SolarDate {
        year,
        month: u8::try_from(month).ok()?,
        day: u8::try_from(day).ok()?,
    };
    let lunar = lunar_lite::solar_to_lunar(solar).ok()?;
    in_range(lunar.year).then(|| format_lunar(&lunar))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LunarDateInput {
    /// Chinese lunisolar year (note: late 12th lunar month can land in the next Gregorian year).
    pub year: u16,
    /// Lunar month `1..=12`. Leap months reuse the base month number with `is_leap_month = true`.
    pub month: u8,
    /// Lunar day `1..=30`.
    pub day: u8,
    #[serde(default)]
    pub is_leap_month: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SolarDateOutput {
    /// ISO `YYYY-MM-DD` Gregorian date string.
    pub local_date: String,
    pub year: i32,
    pub month: u32,
    pub day: u32,
    /// Round-tripped canonical Chinese lunar display string.
    pub lunar_display: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LunarConversionError {
    /// Lunar year is outside the supported calendar table range.
    OutOfRange,
    /// Month is outside `1..=12` or the requested leap month does not exist in that year.
    MonthIncorrect,
    /// Day is outside `1..=30` or the month only has 29 days.
    DayIncorrect,
}

impl LunarConversionError {
    pub fn code(self) -> &'static str {
        match self {
            Self::OutOfRange => "LUNAR_YEAR_OUT_OF_RANGE",
            Self::MonthIncorrect => "LUNAR_MONTH_INVALID",
            Self::DayIncorrect => "LUNAR_DAY_INVALID",
        }
    }
}

/// Converts a Chinese lunar date (with optional leap-month flag) into a Gregorian date.
pub fn lunar_to_solar(input: &LunarDateInput) -> Result<SolarDateOutput, LunarConversionError> {
    if !(MIN_LUNAR_YEAR..=MAX_LUNAR_YEAR).contains(&input.year) {
        return Err(LunarConversionError::OutOfRange);
    }
    let year = i32::from(input.year);
    if !(1..=12).contains(&input.month) {
        return Err(LunarConversionError::MonthIncorrect);
    }
    if !(1..=30).contains(&input.day) {
        return Err(LunarConversionError::DayIncorrect);
    }
    // `lunar_lite::lunar_to_solar` would drop a leap flag on a month that has no leap
    // instance, so check it here to keep refusing absent leap months.
    let leap_month = lunar_lite::leap_month(year).map_err(|_| LunarConversionError::OutOfRange)?;
    if input.is_leap_month && leap_month != Some(input.month) {
        return Err(LunarConversionError::MonthIncorrect);
    }
    let days = lunar_lite::lunar_month_days(year, input.month, input.is_leap_month)
        .map_err(|_| LunarConversionError::MonthIncorrect)?;
    if input.day > days {
        return Err(LunarConversionError::DayIncorrect);
    }
    let lunar = LunarDate {
        year,
        month: input.month,
        day: input.day,
        is_leap_month: input.is_leap_month,
    };
    let solar = lunar_lite::lunar_to_solar(lunar).map_err(|_| LunarConversionError::OutOfRange)?;
    let date =
        chrono::NaiveDate::from_ymd_opt(solar.year, u32::from(solar.month), u32::from(solar.day))
            .ok_or(LunarConversionError::OutOfRange)?;
    Ok(SolarDateOutput {
        local_date: date.to_string(),
        year: solar.year,
        month: u32::from(solar.month),
        day: u32::from(solar.day),
        lunar_display: format_lunar(&lunar),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn convert(year: u16, month: u8, day: u8, leap: bool) -> SolarDateOutput {
        lunar_to_solar(&LunarDateInput {
            year,
            month,
            day,
            is_leap_month: leap,
        })
        .expect("conversion")
    }

    #[test]
    fn new_year_maps_to_spring_festival() {
        assert_eq!(convert(2024, 1, 1, false).local_date, "2024-02-10");
        assert_eq!(convert(2025, 1, 1, false).local_date, "2025-01-29");
    }

    #[test]
    fn leap_month_differs_from_the_ordinary_month() {
        let ordinary = convert(2023, 2, 1, false);
        let leap = convert(2023, 2, 1, true);
        assert_ne!(ordinary.local_date, leap.local_date);
        assert_eq!(ordinary.local_date, "2023-02-20");
        assert_eq!(leap.local_date, "2023-03-22");
    }

    #[test]
    fn absent_leap_month_is_refused() {
        let result = lunar_to_solar(&LunarDateInput {
            year: 2024,
            month: 2,
            day: 1,
            is_leap_month: true,
        });
        assert_eq!(result.err(), Some(LunarConversionError::MonthIncorrect));
    }

    #[test]
    fn twelfth_month_can_fall_in_the_next_solar_year() {
        let result = convert(2025, 12, 20, false);
        assert_eq!(result.year, 2026);
    }

    #[test]
    fn out_of_range_year_is_refused() {
        let result = lunar_to_solar(&LunarDateInput {
            year: 1200,
            month: 1,
            day: 1,
            is_leap_month: false,
        });
        assert_eq!(result.err(), Some(LunarConversionError::OutOfRange));
    }

    #[test]
    fn months_starting_on_a_late_evening_new_moon_begin_on_that_day() {
        // New moons at 23:57 (2089-09-04) and 23:59 (2097-08-07) Beijing time; the Hong Kong
        // Observatory tables start lunar month 8 of 2089 and month 7 of 2097 on these days.
        let august_2089 = convert(2089, 8, 1, false);
        assert_eq!(august_2089.local_date, "2089-09-04");
        assert_eq!(
            august_2089.lunar_display,
            "二〇八九　己酉、鸡年　八月　初一"
        );
        assert_eq!(convert(2089, 7, 29, false).local_date, "2089-09-03");
        assert_eq!(convert(2097, 7, 1, false).local_date, "2097-08-07");
        assert_eq!(convert(2097, 6, 29, false).local_date, "2097-08-06");
        assert_eq!(
            solar_to_lunar_display(2097, 8, 7).as_deref(),
            Some("二〇九七　丁巳、蛇年　七月　初一")
        );
    }

    #[test]
    fn display_keeps_the_canonical_format() {
        let cases = [
            ((1901, 2, 19), "一九〇一　辛丑、牛年　正月　初一"),
            ((2024, 2, 10), "二〇二四　甲辰、龙年　正月　初一"),
            ((2023, 3, 22), "二〇二三　癸卯、兔年　闰二月　初一"),
            ((2024, 12, 1), "二〇二四　甲辰、龙年　冬月　初一"),
            ((2025, 1, 28), "二〇二四　甲辰、龙年　腊月　廿九"),
        ];
        for ((year, month, day), expected) in cases {
            assert_eq!(
                solar_to_lunar_display(year, month, day).as_deref(),
                Some(expected)
            );
        }
    }

    #[test]
    fn display_is_absent_outside_the_supported_lunar_years() {
        assert_eq!(solar_to_lunar_display(1901, 2, 18), None);
        assert!(solar_to_lunar_display(2101, 1, 28).is_some());
        assert_eq!(solar_to_lunar_display(2101, 1, 29), None);
    }

    #[test]
    fn day_beyond_the_month_is_refused() {
        let result = lunar_to_solar(&LunarDateInput {
            year: 2024,
            month: 1,
            day: 31,
            is_leap_month: false,
        });
        assert_eq!(result.err(), Some(LunarConversionError::DayIncorrect));
    }
}
