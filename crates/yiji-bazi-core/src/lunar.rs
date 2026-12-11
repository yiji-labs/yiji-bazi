//! Chinese lunisolar (lunar) date to Gregorian (solar) date conversion.
//!
//! Uses the same underlying calendar table as `calculate_day_context`'s forward
//! `lunar_display` conversion so forward and reverse conversions remain mutually consistent,
//! including leap-month validation.

use chinese_lunisolar_calendar::LunisolarDate;
use serde::{Deserialize, Serialize};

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
    use chinese_lunisolar_calendar::LunisolarDateError;

    let lunisolar =
        LunisolarDate::from_ymd(input.year, input.month, input.is_leap_month, input.day).map_err(
            |error| match error {
                LunisolarDateError::MonthIncorrect => LunarConversionError::MonthIncorrect,
                LunisolarDateError::DayIncorrect => LunarConversionError::DayIncorrect,
                _ => LunarConversionError::OutOfRange,
            },
        )?;
    let solar = lunisolar.to_solar_date().to_naive_date();
    Ok(SolarDateOutput {
        local_date: solar.to_string(),
        year: chrono::Datelike::year(&solar),
        month: chrono::Datelike::month(&solar),
        day: chrono::Datelike::day(&solar),
        lunar_display: format!("{lunisolar:#}"),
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
