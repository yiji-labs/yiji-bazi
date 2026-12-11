//! `yiji-bazi-core` — Deterministic Chinese Sexagenary (Ganzhi) calendar & BaZi (Four Pillars)
//! calculation kernel extracted from Yiji Journal.
//!
//! Design principles:
//! - **Deterministic & clock-free**: identical inputs always produce bit-for-bit identical outputs;
//!   the engine never reads the system clock.
//! - **Structural, never predictive**: computes pillars, astronomical solar-term boundaries,
//!   global True Solar Time, Ten Gods, hidden stems, relation graphs, Twelve Life Stages,
//!   canonical Symbolic Stars, daily Flying Stars, and reverse Ganzhi date candidates — without
//!   emitting fortune-telling verdicts.
//! - **Locale-neutral keys**: every term is emitted as a stable ASCII Romanized key (see [`terms`])
//!   so callers can localize cleanly into Simplified Chinese, Traditional Chinese, English,
//!   Japanese, Korean, or custom glossaries.

use chrono::{
    DateTime, Datelike, LocalResult, Months, NaiveDate, NaiveDateTime, SecondsFormat, TimeZone,
    Timelike, Utc,
};
use chrono_tz::{OffsetComponents, Tz};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::str::FromStr;
use thiserror::Error;

pub mod birth_time;
pub mod flying_star;
pub mod ganzhi_search;
pub mod life_stage;
pub mod lunar;
pub mod profile;
pub mod shen_sha;
pub mod terms;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EngineVersions {
    pub calendar: String,
    pub rule_pack: String,
    pub signature: String,
}

impl EngineVersions {
    pub fn new(calendar: &str, rule_pack: &str, signature: &str) -> Self {
        Self {
            calendar: calendar.into(),
            rule_pack: rule_pack.into(),
            signature: signature.into(),
        }
    }
}

impl Default for EngineVersions {
    fn default() -> Self {
        Self::new("calendar-1.1.0", "relations-1.0.0", "signature-1.0.0")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayContextInput {
    /// Local wall-clock timestamp formatted as `YYYY-MM-DDTHH:MM:SS`.
    pub local_datetime: String,
    /// IANA time zone identifier such as `"Asia/Shanghai"` or `"America/New_York"`.
    pub iana_timezone: String,
    /// Whether the birth/event hour is known. When `false`, the hour pillar is omitted.
    pub hour_known: bool,
    /// Day boundary rule: `"midnight"` (00:00) or `"zi-start"` (23:00).
    pub day_boundary: String,
    /// Precision of `local_datetime`: `"minute"` (default) or `"branch"` (traditional 2-hour slot).
    #[serde(default, skip_serializing_if = "HourPrecision::is_minute")]
    pub hour_precision: HourPrecision,
}

/// Precision of the supplied timestamp.
///
/// `Branch` indicates the user picked a traditional two-hour Earthly Branch slot (stored at the
/// slot's midpoint rather than a real clock reading). Civil clock adjustments such as DST removal
/// and True Solar Time offsets only apply to `Minute` readings so branch declarations are never
/// accidentally shifted into an adjacent hour.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HourPrecision {
    #[default]
    Minute,
    Branch,
}

impl HourPrecision {
    pub fn is_minute(&self) -> bool {
        *self == HourPrecision::Minute
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum EngineError {
    #[error("invalid local date-time (expected YYYY-MM-DDTHH:MM:SS)")]
    InvalidDateTime,
    #[error("invalid IANA time zone")]
    InvalidTimeZone,
    #[error("ambiguous local date-time during DST fall-back transition")]
    AmbiguousLocalTime,
    #[error("non-existent local date-time during DST spring-forward gap")]
    NonexistentLocalTime,
    #[error("unsupported day-boundary rule (expected 'midnight' or 'zi-start')")]
    UnsupportedDayBoundary,
    #[error("invalid longitude")]
    InvalidLongitude,
    #[error("invalid sex (expected 'male' or 'female')")]
    InvalidSex,
    #[error("invalid pillar or stem/branch identifier")]
    InvalidPillar,
}

impl EngineError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidDateTime => "INVALID_DATE_TIME",
            Self::InvalidTimeZone => "INVALID_TIMEZONE",
            Self::AmbiguousLocalTime => "AMBIGUOUS_LOCAL_TIME",
            Self::NonexistentLocalTime => "NONEXISTENT_LOCAL_TIME",
            Self::UnsupportedDayBoundary => "UNSUPPORTED_DAY_BOUNDARY",
            Self::InvalidLongitude => "INVALID_LONGITUDE",
            Self::InvalidSex => "INVALID_SEX",
            Self::InvalidPillar => "INVALID_PILLAR",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum HeavenlyStem {
    Jia,
    Yi,
    Bing,
    Ding,
    Wu,
    Ji,
    Geng,
    Xin,
    Ren,
    Gui,
}

impl HeavenlyStem {
    pub(crate) fn index(self) -> usize {
        self as usize
    }

    /// Lowercase ASCII slug (`"jia"`..`"gui"`).
    pub fn slug(self) -> &'static str {
        terms::STEM_SLUGS[self.index()]
    }

    /// Locale-neutral terminology key (`"heavenly_stem.jia"`..`"heavenly_stem.gui"`).
    pub fn key(self) -> &'static str {
        terms::STEM_KEYS[self.index()]
    }

    /// Classical Chinese glyph (`'甲'`..`'癸'`).
    pub fn glyph(self) -> char {
        ['甲', '乙', '丙', '丁', '戊', '己', '庚', '辛', '壬', '癸'][self.index()]
    }

    pub fn from_index(index: i32) -> Self {
        [
            Self::Jia,
            Self::Yi,
            Self::Bing,
            Self::Ding,
            Self::Wu,
            Self::Ji,
            Self::Geng,
            Self::Xin,
            Self::Ren,
            Self::Gui,
        ][index.rem_euclid(10) as usize]
    }
}

impl FromStr for HeavenlyStem {
    type Err = EngineError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "jia" | "甲" => Ok(Self::Jia),
            "yi" | "乙" => Ok(Self::Yi),
            "bing" | "丙" => Ok(Self::Bing),
            "ding" | "丁" => Ok(Self::Ding),
            "wu" | "戊" => Ok(Self::Wu),
            "ji" | "己" => Ok(Self::Ji),
            "geng" | "庚" => Ok(Self::Geng),
            "xin" | "辛" => Ok(Self::Xin),
            "ren" | "壬" => Ok(Self::Ren),
            "gui" | "癸" => Ok(Self::Gui),
            _ => Err(EngineError::InvalidPillar),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EarthlyBranch {
    Zi,
    Chou,
    Yin,
    Mao,
    Chen,
    Si,
    Wu,
    Wei,
    Shen,
    You,
    Xu,
    Hai,
}

impl EarthlyBranch {
    pub(crate) fn index(self) -> usize {
        self as usize
    }

    /// Lowercase ASCII slug (`"zi"`..`"hai"`).
    pub fn slug(self) -> &'static str {
        terms::BRANCH_SLUGS[self.index()]
    }

    /// Locale-neutral terminology key (`"earthly_branch.zi"`..`"earthly_branch.hai"`).
    pub fn key(self) -> &'static str {
        terms::BRANCH_KEYS[self.index()]
    }

    /// Classical Chinese glyph (`'子'`..`'亥'`).
    pub fn glyph(self) -> char {
        [
            '子', '丑', '寅', '卯', '辰', '巳', '午', '未', '申', '酉', '戌', '亥',
        ][self.index()]
    }

    pub fn from_index(index: i32) -> Self {
        [
            Self::Zi,
            Self::Chou,
            Self::Yin,
            Self::Mao,
            Self::Chen,
            Self::Si,
            Self::Wu,
            Self::Wei,
            Self::Shen,
            Self::You,
            Self::Xu,
            Self::Hai,
        ][index.rem_euclid(12) as usize]
    }
}

impl FromStr for EarthlyBranch {
    type Err = EngineError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "zi" | "子" => Ok(Self::Zi),
            "chou" | "丑" => Ok(Self::Chou),
            "yin" | "寅" => Ok(Self::Yin),
            "mao" | "卯" => Ok(Self::Mao),
            "chen" | "辰" => Ok(Self::Chen),
            "si" | "巳" => Ok(Self::Si),
            "wu" | "午" => Ok(Self::Wu),
            "wei" | "未" => Ok(Self::Wei),
            "shen" | "申" => Ok(Self::Shen),
            "you" | "酉" => Ok(Self::You),
            "xu" | "戌" => Ok(Self::Xu),
            "hai" | "亥" => Ok(Self::Hai),
            _ => Err(EngineError::InvalidPillar),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Pillar {
    pub stem: HeavenlyStem,
    pub branch: EarthlyBranch,
}

impl Pillar {
    pub fn new(stem: HeavenlyStem, branch: EarthlyBranch) -> Self {
        Self { stem, branch }
    }

    /// Canonical key such as `pillar.bing_wu`.
    pub fn key(self) -> String {
        terms::pillar_key(self.stem.slug(), self.branch.slug())
    }

    /// Two-character classical glyph such as `"甲子"`.
    pub fn glyph(self) -> String {
        format!("{}{}", self.stem.glyph(), self.branch.glyph())
    }

    /// URL-safe hyphenated slug such as `"jia-zi"`.
    pub fn slug(self) -> String {
        format!("{}-{}", self.stem.slug(), self.branch.slug())
    }

    pub fn from_cycle(index: i32) -> Self {
        Self::new(
            HeavenlyStem::from_index(index),
            EarthlyBranch::from_index(index),
        )
    }

    /// Parses either a 2-character Chinese pillar (`"甲子"`), hyphen/underscore slug
    /// (`"jia-zi"`, `"jia_zi"`), or space-separated pair (`"Jia Zi"`).
    pub fn parse(raw: &str) -> Result<Self, EngineError> {
        let trimmed = raw.trim();
        let chars: Vec<char> = trimmed.chars().collect();
        if chars.len() == 2 {
            let s = HeavenlyStem::from_str(&chars[0].to_string())?;
            let b = EarthlyBranch::from_str(&chars[1].to_string())?;
            return Ok(Self::new(s, b));
        }
        let cleaned = trimmed.strip_prefix("pillar.").unwrap_or(trimmed);
        let parts: Vec<&str> = cleaned
            .split(['-', '_', ' '])
            .filter(|p| !p.is_empty())
            .collect();
        if parts.len() == 2 {
            let s = HeavenlyStem::from_str(parts[0])?;
            let b = EarthlyBranch::from_str(parts[1])?;
            return Ok(Self::new(s, b));
        }
        Err(EngineError::InvalidPillar)
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ColumnKind {
    Year,
    Month,
    Day,
    Hour,
    MajorLuck,
    TransitYear,
    TransitMonth,
    TransitDay,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChartColumn {
    pub kind: ColumnKind,
    pub pillar: Option<Pillar>,
    pub source: String,
    #[serde(default)]
    pub ten_god: Option<String>,
    #[serde(default)]
    pub hidden_stems: Vec<HeavenlyStem>,
    #[serde(default)]
    pub hidden_details: Vec<HiddenStemDetail>,
    #[serde(default)]
    pub stem_element: Option<FiveElement>,
    #[serde(default)]
    pub branch_element: Option<FiveElement>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HiddenStemDetail {
    pub stem: HeavenlyStem,
    pub element: FiveElement,
    pub ten_god: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoundaryWarning {
    pub code: String,
    pub message_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayContext {
    pub local_date: String,
    pub timezone: String,
    pub year_pillar: Pillar,
    pub month_pillar: Pillar,
    pub day_pillar: Pillar,
    pub hour_pillar: Option<Pillar>,
    pub lunar_display: Option<String>,
    pub columns: Vec<ChartColumn>,
    pub warnings: Vec<BoundaryWarning>,
    pub versions: EngineVersions,
}

/// Calculates the Sexagenary (Ganzhi) Four Pillars, lunar date display, and solar-term boundary
/// warnings for a given local date-time and IANA time zone.
pub fn calculate_day_context(
    input: DayContextInput,
    versions: EngineVersions,
) -> Result<DayContext, EngineError> {
    let local = resolve_local_datetime(&input)?;
    if input.day_boundary != "midnight" && input.day_boundary != "zi-start" {
        return Err(EngineError::UnsupportedDayBoundary);
    }
    let utc = local.with_timezone(&Utc);
    let lichun = solar_term_utc(local.year(), 315.0, 2, 4);
    let sexagenary_year = if utc < lichun {
        local.year() - 1
    } else {
        local.year()
    };
    let year_cycle = (sexagenary_year - 4).rem_euclid(60);
    let year_pillar = Pillar::from_cycle(year_cycle);
    let month_ordinal = solar_month_ordinal(utc, sexagenary_year);
    let month_branch = EarthlyBranch::from_index(2 + month_ordinal as i32);
    let month_stem =
        HeavenlyStem::from_index(((year_pillar.stem.index() % 5) * 2 + 2 + month_ordinal) as i32);
    let month_pillar = Pillar::new(month_stem, month_branch);

    // Remove any active DST offset for minute-precision readings (e.g., China DST 1986–1991,
    // US/EU summer time) while preserving declared branch slots unchanged.
    let standard = match input.hour_precision {
        HourPrecision::Minute => standard_local(local),
        HourPrecision::Branch => local.naive_local(),
    };

    let mut effective_date = standard.date();
    if input.day_boundary == "zi-start" && standard.hour() == 23 {
        effective_date = effective_date
            .succ_opt()
            .ok_or(EngineError::InvalidDateTime)?;
    }
    let day_cycle = (julian_day_at_noon(effective_date) + 49).rem_euclid(60) as i32;
    let day_pillar = Pillar::from_cycle(day_cycle);
    let hour_pillar = input.hour_known.then(|| {
        let branch_index = (standard.hour().div_ceil(2) % 12) as i32;
        let stem_index = ((day_pillar.stem.index() % 5) * 2) as i32 + branch_index;
        Pillar::new(
            HeavenlyStem::from_index(stem_index),
            EarthlyBranch::from_index(branch_index),
        )
    });
    let lunar_display = chinese_lunisolar_calendar::SolarDate::from_ymd(
        local.year() as u16,
        local.month() as u8,
        local.day() as u8,
    )
    .ok()
    .and_then(|solar| chinese_lunisolar_calendar::LunisolarDate::from_solar_date(solar).ok())
    .map(|lunar| format!("{lunar:#}"));
    let mut warnings = Vec::new();
    if !input.hour_known {
        warnings.push(BoundaryWarning {
            code: "HOUR_UNKNOWN".into(),
            message_key: terms::WARNING_HOUR_UNKNOWN_DAY_CONTEXT.into(),
        });
    }
    for (index, instant) in relevant_term_boundaries(sexagenary_year) {
        if (utc - instant).num_minutes().unsigned_abs() <= 120 {
            warnings.push(BoundaryWarning {
                code: "SOLAR_TERM_BOUNDARY".into(),
                message_key: terms::warning_solar_term_boundary(terms::SOLAR_TERM_SLUGS[index]),
            });
        }
    }
    let columns = vec![
        simple_column(ColumnKind::Year, Some(year_pillar), "calendar"),
        simple_column(ColumnKind::Month, Some(month_pillar), "calendar"),
        simple_column(ColumnKind::Day, Some(day_pillar), "calendar"),
        simple_column(
            ColumnKind::Hour,
            hour_pillar,
            if input.hour_known {
                "calendar"
            } else {
                "missing"
            },
        ),
        simple_column(ColumnKind::MajorLuck, None, "profile-required"),
        simple_column(ColumnKind::TransitYear, Some(year_pillar), "calendar"),
        simple_column(ColumnKind::TransitMonth, Some(month_pillar), "calendar"),
        simple_column(ColumnKind::TransitDay, Some(day_pillar), "calendar"),
    ];
    Ok(DayContext {
        local_date: local.date_naive().to_string(),
        timezone: input.iana_timezone,
        year_pillar,
        month_pillar,
        day_pillar,
        hour_pillar,
        lunar_display,
        columns,
        warnings,
        versions,
    })
}

fn standard_local(local: DateTime<Tz>) -> NaiveDateTime {
    local.naive_local() - local.offset().dst_offset()
}

fn resolve_local_datetime(input: &DayContextInput) -> Result<DateTime<Tz>, EngineError> {
    let naive = NaiveDateTime::parse_from_str(&input.local_datetime, "%Y-%m-%dT%H:%M:%S")
        .map_err(|_| EngineError::InvalidDateTime)?;
    let tz: Tz = input
        .iana_timezone
        .parse()
        .map_err(|_| EngineError::InvalidTimeZone)?;
    match tz.from_local_datetime(&naive) {
        LocalResult::Single(value) => Ok(value),
        LocalResult::Ambiguous(_, _) => Err(EngineError::AmbiguousLocalTime),
        LocalResult::None => Err(EngineError::NonexistentLocalTime),
    }
}

fn simple_column(kind: ColumnKind, pillar: Option<Pillar>, source: &str) -> ChartColumn {
    ChartColumn {
        stem_element: pillar.map(|value| value.stem.element()),
        branch_element: pillar.map(|value| value.branch.element()),
        kind,
        pillar,
        source: source.into(),
        ten_god: None,
        hidden_stems: Vec::new(),
        hidden_details: Vec::new(),
    }
}

pub(crate) fn julian_day_at_noon(date: NaiveDate) -> i64 {
    let mut y = date.year() as i64;
    let mut m = date.month() as i64;
    let d = date.day() as i64;
    if m <= 2 {
        y -= 1;
        m += 12;
    }
    let a = y.div_euclid(100);
    let b = 2 - a + a.div_euclid(4);
    (365.25_f64 * (y + 4716) as f64).floor() as i64
        + (30.6001_f64 * (m + 1) as f64).floor() as i64
        + d
        + b
        - 1524
}

fn julian_day(instant: DateTime<Utc>) -> f64 {
    instant.timestamp_millis() as f64 / 86_400_000.0 + 2_440_587.5
}

fn solar_longitude(instant: DateTime<Utc>) -> f64 {
    let t = (julian_day(instant) - 2_451_545.0) / 36_525.0;
    let l0 = 280.46646 + 36_000.769_83 * t + 0.0003032 * t * t;
    let m = (357.52911 + 35_999.050_29 * t - 0.0001537 * t * t).to_radians();
    let c = (1.914602 - 0.004817 * t - 0.000014 * t * t) * m.sin()
        + (0.019993 - 0.000101 * t) * (2.0 * m).sin()
        + 0.000289 * (3.0 * m).sin();
    let omega = (125.04 - 1934.136 * t).to_radians();
    (l0 + c - 0.00569 - 0.00478 * omega.sin()).rem_euclid(360.0)
}

fn angle_delta(value: f64, target: f64) -> f64 {
    (value - target + 180.0).rem_euclid(360.0) - 180.0
}

pub(crate) fn solar_term_utc(year: i32, target: f64, month: u32, day: u32) -> DateTime<Utc> {
    let center = Utc
        .with_ymd_and_hms(year, month, day, 12, 0, 0)
        .single()
        .expect("valid term seed");
    let mut low = center - chrono::Duration::days(4);
    let mut high = center + chrono::Duration::days(4);
    for _ in 0..50 {
        let mid = low + (high - low) / 2;
        if angle_delta(solar_longitude(mid), target) < 0.0 {
            low = mid;
        } else {
            high = mid;
        }
    }
    high
}

/// Twelve month-boundary solar terms (十二节) in UTC, indexed to match `terms::SOLAR_TERM_SLUGS`.
pub fn relevant_term_boundaries(solar_year: i32) -> Vec<(usize, DateTime<Utc>)> {
    let data = [
        (315.0, solar_year, 2, 4),
        (345.0, solar_year, 3, 6),
        (15.0, solar_year, 4, 5),
        (45.0, solar_year, 5, 6),
        (75.0, solar_year, 6, 6),
        (105.0, solar_year, 7, 7),
        (135.0, solar_year, 8, 8),
        (165.0, solar_year, 9, 8),
        (195.0, solar_year, 10, 8),
        (225.0, solar_year, 11, 7),
        (255.0, solar_year, 12, 7),
        (285.0, solar_year + 1, 1, 6),
    ];
    data.into_iter()
        .enumerate()
        .map(|(index, (angle, year, month, day))| (index, solar_term_utc(year, angle, month, day)))
        .collect()
}

fn solar_month_ordinal(instant: DateTime<Utc>, solar_year: i32) -> usize {
    relevant_term_boundaries(solar_year)
        .into_iter()
        .enumerate()
        .filter(|(_, (_, boundary))| instant >= *boundary)
        .map(|(index, _)| index)
        .next_back()
        .unwrap_or(11)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RelationEdge {
    pub kind: String,
    pub participants: Vec<usize>,
    pub branches: Vec<EarthlyBranch>,
    #[serde(default)]
    pub stems: Vec<HeavenlyStem>,
    #[serde(default)]
    pub element: Option<FiveElement>,
    #[serde(default)]
    pub missing: Option<EarthlyBranch>,
    pub transformed: Option<bool>,
    pub rule_id: String,
    pub rule_version: String,
    pub evidence_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RelationGraph {
    pub edges: Vec<RelationEdge>,
    pub rule_pack_version: String,
}

const STEM_COMBINES: [(HeavenlyStem, HeavenlyStem); 5] = [
    (HeavenlyStem::Jia, HeavenlyStem::Ji),
    (HeavenlyStem::Yi, HeavenlyStem::Geng),
    (HeavenlyStem::Bing, HeavenlyStem::Xin),
    (HeavenlyStem::Ding, HeavenlyStem::Ren),
    (HeavenlyStem::Wu, HeavenlyStem::Gui),
];

const STEM_CLASHES: [(HeavenlyStem, HeavenlyStem); 4] = [
    (HeavenlyStem::Jia, HeavenlyStem::Geng),
    (HeavenlyStem::Yi, HeavenlyStem::Xin),
    (HeavenlyStem::Bing, HeavenlyStem::Ren),
    (HeavenlyStem::Ding, HeavenlyStem::Gui),
];

const TRIPLE_GROUPS: [(&str, [EarthlyBranch; 3], EarthlyBranch, FiveElement); 8] = [
    (
        "harmony",
        [EarthlyBranch::Shen, EarthlyBranch::Zi, EarthlyBranch::Chen],
        EarthlyBranch::Zi,
        FiveElement::Water,
    ),
    (
        "harmony",
        [EarthlyBranch::Hai, EarthlyBranch::Mao, EarthlyBranch::Wei],
        EarthlyBranch::Mao,
        FiveElement::Wood,
    ),
    (
        "harmony",
        [EarthlyBranch::Yin, EarthlyBranch::Wu, EarthlyBranch::Xu],
        EarthlyBranch::Wu,
        FiveElement::Fire,
    ),
    (
        "harmony",
        [EarthlyBranch::Si, EarthlyBranch::You, EarthlyBranch::Chou],
        EarthlyBranch::You,
        FiveElement::Metal,
    ),
    (
        "meeting",
        [EarthlyBranch::Hai, EarthlyBranch::Zi, EarthlyBranch::Chou],
        EarthlyBranch::Zi,
        FiveElement::Water,
    ),
    (
        "meeting",
        [EarthlyBranch::Yin, EarthlyBranch::Mao, EarthlyBranch::Chen],
        EarthlyBranch::Mao,
        FiveElement::Wood,
    ),
    (
        "meeting",
        [EarthlyBranch::Si, EarthlyBranch::Wu, EarthlyBranch::Wei],
        EarthlyBranch::Wu,
        FiveElement::Fire,
    ),
    (
        "meeting",
        [EarthlyBranch::Shen, EarthlyBranch::You, EarthlyBranch::Xu],
        EarthlyBranch::You,
        FiveElement::Metal,
    ),
];

fn group_element(triple: &[EarthlyBranch]) -> Option<FiveElement> {
    TRIPLE_GROUPS
        .iter()
        .find(|(_, group, _, _)| group.iter().all(|branch| triple.contains(branch)))
        .map(|(_, _, _, element)| *element)
}

fn stem_pair_hits(
    a: HeavenlyStem,
    b: HeavenlyStem,
    table: &[(HeavenlyStem, HeavenlyStem)],
) -> bool {
    table
        .iter()
        .any(|&(x, y)| (a == x && b == y) || (a == y && b == x))
}

fn push_stem_relations(edges: &mut Vec<RelationEdge>, pillars: &[Pillar], rule_version: &str) {
    let mut combines: Vec<(usize, usize)> = Vec::new();
    for i in 0..pillars.len() {
        for j in (i + 1)..pillars.len() {
            let (a, b) = (pillars[i].stem, pillars[j].stem);
            for (kind, table) in [
                ("stem-combine", &STEM_COMBINES[..]),
                ("stem-clash", &STEM_CLASHES[..]),
            ] {
                if !stem_pair_hits(a, b, table) {
                    continue;
                }
                if kind == "stem-combine" {
                    combines.push((i, j));
                }
                edges.push(RelationEdge {
                    kind: kind.into(),
                    participants: vec![i, j],
                    branches: Vec::new(),
                    stems: vec![a, b],
                    element: None,
                    missing: None,
                    transformed: (kind == "stem-combine").then_some(false),
                    rule_id: format!("stem.{}.{}-{}", &kind[5..], a.slug(), b.slug()),
                    rule_version: rule_version.into(),
                    evidence_key: if kind == "stem-combine" {
                        terms::EVIDENCE_STEM_COMBINE
                    } else {
                        terms::EVIDENCE_STEM_RELATION
                    }
                    .into(),
                });
            }
        }
    }

    for a in 0..combines.len() {
        for b in (a + 1)..combines.len() {
            let (p, q) = (combines[a], combines[b]);
            let shared = if p.0 == q.0 || p.0 == q.1 {
                Some(p.0)
            } else if p.1 == q.0 || p.1 == q.1 {
                Some(p.1)
            } else {
                None
            };
            let Some(shared) = shared else { continue };
            let mut participants = vec![p.0, p.1, q.0, q.1];
            participants.sort_unstable();
            participants.dedup();
            edges.push(RelationEdge {
                kind: "stem-contended-combine".into(),
                participants,
                branches: Vec::new(),
                stems: vec![pillars[shared].stem],
                element: None,
                missing: None,
                transformed: Some(false),
                rule_id: format!("stem.contended-combine.{}", pillars[shared].stem.slug()),
                rule_version: rule_version.into(),
                evidence_key: terms::EVIDENCE_STEM_COMBINE.into(),
            });
        }
    }
}

fn push_partial_groups(edges: &mut Vec<RelationEdge>, pillars: &[Pillar], rule_version: &str) {
    for (family, triple, prosperous, group_element) in TRIPLE_GROUPS {
        let mut full = Vec::with_capacity(3);
        for branch in triple {
            if let Some((index, _)) = pillars
                .iter()
                .enumerate()
                .find(|(index, pillar)| pillar.branch == branch && !full.contains(index))
            {
                full.push(index);
            }
        }
        if full.len() == 3 {
            continue;
        }
        for a in 0..3 {
            for b in (a + 1)..3 {
                let (first, second) = (triple[a], triple[b]);
                let Some((i, _)) = pillars.iter().enumerate().find(|(_, p)| p.branch == first)
                else {
                    continue;
                };
                let Some((j, _)) = pillars
                    .iter()
                    .enumerate()
                    .find(|(index, p)| p.branch == second && *index != i)
                else {
                    continue;
                };
                let has_prosperous = first == prosperous || second == prosperous;
                let kind = match (family, has_prosperous) {
                    ("harmony", true) => "half-combine",
                    ("harmony", false) => "half-combine-void",
                    (_, true) => "half-meeting",
                    (_, false) => "half-meeting-void",
                };
                let (low, high, low_branch, high_branch) = if i < j {
                    (i, j, first, second)
                } else {
                    (j, i, second, first)
                };
                let missing = triple
                    .into_iter()
                    .find(|branch| *branch != first && *branch != second);
                edges.push(RelationEdge {
                    kind: kind.into(),
                    participants: vec![low, high],
                    branches: vec![low_branch, high_branch],
                    stems: Vec::new(),
                    element: Some(group_element),
                    missing,
                    transformed: Some(false),
                    rule_id: format!("branch.{kind}.{}-{}", first.slug(), second.slug()),
                    rule_version: rule_version.into(),
                    evidence_key: terms::EVIDENCE_BRANCH_PARTIAL.into(),
                });
            }
        }
    }
}

fn push_hidden_combines(edges: &mut Vec<RelationEdge>, pillars: &[Pillar], rule_version: &str) {
    for i in 0..pillars.len() {
        for j in (i + 1)..pillars.len() {
            let left = hidden_stems(pillars[i].branch);
            let right = hidden_stems(pillars[j].branch);
            let mut best: Option<(bool, HeavenlyStem, HeavenlyStem)> = None;
            for (li, &a) in left.iter().enumerate() {
                for (ri, &b) in right.iter().enumerate() {
                    if !stem_pair_hits(a, b, &STEM_COMBINES) {
                        continue;
                    }
                    let principal = li == 0 && ri == 0;
                    if best.is_none() || (principal && !best.unwrap().0) {
                        best = Some((principal, a, b));
                    }
                }
            }
            let Some((principal, a, b)) = best else {
                continue;
            };
            let kind = if principal {
                "hidden-combine"
            } else {
                "hidden-combine-weak"
            };
            edges.push(RelationEdge {
                kind: kind.into(),
                participants: vec![i, j],
                branches: vec![pillars[i].branch, pillars[j].branch],
                stems: vec![a, b],
                element: None,
                missing: None,
                transformed: Some(false),
                rule_id: format!("branch.{kind}.{}-{}", a.slug(), b.slug()),
                rule_version: rule_version.into(),
                evidence_key: terms::EVIDENCE_BRANCH_HIDDEN.into(),
            });
        }
    }
}

/// Builds the complete stem and branch structural relation graph across `pillars`:
/// branch Six Combines, Clashes, Harms, Breaks, Punishments, Self-Punishments, Three Harmonies,
/// Three Meetings, Three Punishments, Half-Combines/Meetings, Hidden Combines, plus stem
/// Combines, Clashes, and Contended Combines.
pub fn build_relation_graph(pillars: &[Pillar], rule_version: &str) -> RelationGraph {
    let mut edges = Vec::new();
    let pairs: [(&str, &[(EarthlyBranch, EarthlyBranch)]); 6] = [
        (
            "combine",
            &[
                (EarthlyBranch::Zi, EarthlyBranch::Chou),
                (EarthlyBranch::Yin, EarthlyBranch::Hai),
                (EarthlyBranch::Mao, EarthlyBranch::Xu),
                (EarthlyBranch::Chen, EarthlyBranch::You),
                (EarthlyBranch::Si, EarthlyBranch::Shen),
                (EarthlyBranch::Wu, EarthlyBranch::Wei),
            ],
        ),
        (
            "clash",
            &[
                (EarthlyBranch::Zi, EarthlyBranch::Wu),
                (EarthlyBranch::Chou, EarthlyBranch::Wei),
                (EarthlyBranch::Yin, EarthlyBranch::Shen),
                (EarthlyBranch::Mao, EarthlyBranch::You),
                (EarthlyBranch::Chen, EarthlyBranch::Xu),
                (EarthlyBranch::Si, EarthlyBranch::Hai),
            ],
        ),
        (
            "harm",
            &[
                (EarthlyBranch::Zi, EarthlyBranch::Wei),
                (EarthlyBranch::Chou, EarthlyBranch::Wu),
                (EarthlyBranch::Yin, EarthlyBranch::Si),
                (EarthlyBranch::Mao, EarthlyBranch::Chen),
                (EarthlyBranch::Shen, EarthlyBranch::Hai),
                (EarthlyBranch::You, EarthlyBranch::Xu),
            ],
        ),
        (
            "break",
            &[
                (EarthlyBranch::Zi, EarthlyBranch::You),
                (EarthlyBranch::Mao, EarthlyBranch::Wu),
                (EarthlyBranch::Chen, EarthlyBranch::Chou),
                (EarthlyBranch::Wei, EarthlyBranch::Xu),
                (EarthlyBranch::Yin, EarthlyBranch::Hai),
                (EarthlyBranch::Si, EarthlyBranch::Shen),
            ],
        ),
        (
            "punishment",
            &[
                (EarthlyBranch::Zi, EarthlyBranch::Mao),
                (EarthlyBranch::Yin, EarthlyBranch::Si),
                (EarthlyBranch::Si, EarthlyBranch::Shen),
                (EarthlyBranch::Shen, EarthlyBranch::Yin),
                (EarthlyBranch::Chou, EarthlyBranch::Xu),
                (EarthlyBranch::Xu, EarthlyBranch::Wei),
                (EarthlyBranch::Wei, EarthlyBranch::Chou),
            ],
        ),
        (
            "self-punishment",
            &[
                (EarthlyBranch::Chen, EarthlyBranch::Chen),
                (EarthlyBranch::Wu, EarthlyBranch::Wu),
                (EarthlyBranch::You, EarthlyBranch::You),
                (EarthlyBranch::Hai, EarthlyBranch::Hai),
            ],
        ),
    ];
    for i in 0..pillars.len() {
        for j in (i + 1)..pillars.len() {
            for (kind, rules) in pairs {
                if rules.iter().any(|&(a, b)| {
                    (pillars[i].branch == a && pillars[j].branch == b)
                        || (pillars[i].branch == b && pillars[j].branch == a)
                }) {
                    edges.push(RelationEdge {
                        kind: kind.into(),
                        participants: vec![i, j],
                        branches: vec![pillars[i].branch, pillars[j].branch],
                        stems: Vec::new(),
                        element: None,
                        missing: None,
                        transformed: (kind == "combine").then_some(false),
                        rule_id: format!(
                            "branch.{kind}.{}-{}",
                            pillars[i].branch.slug(),
                            pillars[j].branch.slug()
                        ),
                        rule_version: rule_version.into(),
                        evidence_key: match kind {
                            "combine" => terms::EVIDENCE_BRANCH_COMBINE,
                            "punishment" | "self-punishment" => terms::EVIDENCE_BRANCH_PUNISHMENT,
                            _ => terms::EVIDENCE_BRANCH_RELATION,
                        }
                        .into(),
                    });
                }
            }
        }
    }
    let triples: [(&str, [EarthlyBranch; 3]); 10] = [
        (
            "three-harmony",
            [EarthlyBranch::Shen, EarthlyBranch::Zi, EarthlyBranch::Chen],
        ),
        (
            "three-harmony",
            [EarthlyBranch::Hai, EarthlyBranch::Mao, EarthlyBranch::Wei],
        ),
        (
            "three-harmony",
            [EarthlyBranch::Yin, EarthlyBranch::Wu, EarthlyBranch::Xu],
        ),
        (
            "three-harmony",
            [EarthlyBranch::Si, EarthlyBranch::You, EarthlyBranch::Chou],
        ),
        (
            "three-meeting",
            [EarthlyBranch::Hai, EarthlyBranch::Zi, EarthlyBranch::Chou],
        ),
        (
            "three-meeting",
            [EarthlyBranch::Yin, EarthlyBranch::Mao, EarthlyBranch::Chen],
        ),
        (
            "three-meeting",
            [EarthlyBranch::Si, EarthlyBranch::Wu, EarthlyBranch::Wei],
        ),
        (
            "three-meeting",
            [EarthlyBranch::Shen, EarthlyBranch::You, EarthlyBranch::Xu],
        ),
        (
            "three-punishment",
            [EarthlyBranch::Yin, EarthlyBranch::Si, EarthlyBranch::Shen],
        ),
        (
            "three-punishment",
            [EarthlyBranch::Chou, EarthlyBranch::Xu, EarthlyBranch::Wei],
        ),
    ];
    for (kind, triple) in triples {
        // Every member of a triple must occupy a distinct pillar position.
        let mut positions = Vec::with_capacity(3);
        for branch in triple {
            let Some((index, _)) = pillars
                .iter()
                .enumerate()
                .find(|(index, pillar)| pillar.branch == branch && !positions.contains(index))
            else {
                break;
            };
            positions.push(index);
        }
        if positions.len() == 3 {
            edges.push(RelationEdge {
                kind: kind.into(),
                participants: positions,
                branches: triple.to_vec(),
                stems: Vec::new(),
                element: group_element(&triple),
                missing: None,
                transformed: (kind != "three-punishment").then_some(false),
                rule_id: format!(
                    "branch.{kind}.{}-{}-{}",
                    triple[0].slug(),
                    triple[1].slug(),
                    triple[2].slug()
                ),
                rule_version: rule_version.into(),
                evidence_key: if kind == "three-punishment" {
                    terms::EVIDENCE_BRANCH_PUNISHMENT
                } else {
                    terms::EVIDENCE_BRANCH_TRIPLE
                }
                .into(),
            });
        }
    }
    push_stem_relations(&mut edges, pillars, rule_version);
    push_partial_groups(&mut edges, pillars, rule_version);
    push_hidden_combines(&mut edges, pillars, rule_version);
    RelationGraph {
        edges,
        rule_pack_version: rule_version.into(),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StructureSignature {
    pub id: String,
    pub features: BTreeSet<String>,
    pub digest: String,
    pub versions: EngineVersions,
}

pub fn build_structure_signature(
    id: &str,
    graph: &RelationGraph,
    versions: EngineVersions,
) -> StructureSignature {
    let features: BTreeSet<String> = graph
        .edges
        .iter()
        .flat_map(|edge| {
            [
                format!("relation:{}", edge.kind),
                format!(
                    "participants:{}",
                    edge.participants
                        .iter()
                        .map(usize::to_string)
                        .collect::<Vec<_>>()
                        .join("-")
                ),
                format!("rule:{}", edge.rule_id),
            ]
        })
        .collect();
    let canonical = features.iter().cloned().collect::<Vec<_>>().join("\n");
    let digest = format!("{:x}", Sha256::digest(canonical.as_bytes()));
    StructureSignature {
        id: id.into(),
        features,
        digest,
        versions,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimilarityExplanation {
    pub score: f32,
    pub shared: Vec<String>,
    pub different: Vec<String>,
}

pub fn compare_signatures(a: &StructureSignature, b: &StructureSignature) -> SimilarityExplanation {
    let shared: Vec<_> = a.features.intersection(&b.features).cloned().collect();
    let different: Vec<_> = a
        .features
        .symmetric_difference(&b.features)
        .cloned()
        .collect();
    let union = a.features.union(&b.features).count();
    let score = if union == 0 {
        1.0
    } else {
        shared.len() as f32 / union as f32
    };
    SimilarityExplanation {
        score,
        shared,
        different,
    }
}

/// Hidden Heavenly Stems (藏干) inside each Earthly Branch, ordered principal → middle → residual.
pub fn hidden_stems(branch: EarthlyBranch) -> Vec<HeavenlyStem> {
    match branch {
        EarthlyBranch::Zi => vec![HeavenlyStem::Gui],
        EarthlyBranch::Chou => vec![HeavenlyStem::Ji, HeavenlyStem::Gui, HeavenlyStem::Xin],
        EarthlyBranch::Yin => vec![HeavenlyStem::Jia, HeavenlyStem::Bing, HeavenlyStem::Wu],
        EarthlyBranch::Mao => vec![HeavenlyStem::Yi],
        EarthlyBranch::Chen => vec![HeavenlyStem::Wu, HeavenlyStem::Yi, HeavenlyStem::Gui],
        EarthlyBranch::Si => vec![HeavenlyStem::Bing, HeavenlyStem::Wu, HeavenlyStem::Geng],
        EarthlyBranch::Wu => vec![HeavenlyStem::Ding, HeavenlyStem::Ji],
        EarthlyBranch::Wei => vec![HeavenlyStem::Ji, HeavenlyStem::Ding, HeavenlyStem::Yi],
        EarthlyBranch::Shen => vec![HeavenlyStem::Geng, HeavenlyStem::Ren, HeavenlyStem::Wu],
        EarthlyBranch::You => vec![HeavenlyStem::Xin],
        EarthlyBranch::Xu => vec![HeavenlyStem::Wu, HeavenlyStem::Xin, HeavenlyStem::Ding],
        EarthlyBranch::Hai => vec![HeavenlyStem::Ren, HeavenlyStem::Jia],
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransitYear {
    pub year: i32,
    /// Traditional East Asian nominal age (`year - birth_year + 1`).
    pub age: i32,
    pub pillar: Pillar,
    pub stem_element: FiveElement,
    pub branch_element: FiveElement,
}

pub fn transit_year_sequence(from_year: i32, count: usize, birth_year: i32) -> Vec<TransitYear> {
    (0..count as i32)
        .map(|offset| {
            let year = from_year + offset;
            let pillar = Pillar::from_cycle((year - 4).rem_euclid(60));
            TransitYear {
                year,
                age: year - birth_year + 1,
                pillar,
                stem_element: pillar.stem.element(),
                branch_element: pillar.branch.element(),
            }
        })
        .collect()
}

fn hidden_details(day_master: HeavenlyStem, branch: EarthlyBranch) -> Vec<HiddenStemDetail> {
    hidden_stems(branch)
        .into_iter()
        .map(|stem| HiddenStemDetail {
            stem,
            element: stem.element(),
            ten_god: ten_god(day_master, stem).to_string(),
        })
        .collect()
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum FiveElement {
    Wood,
    Fire,
    Earth,
    Metal,
    Water,
}

impl FiveElement {
    pub fn key(self) -> &'static str {
        match self {
            Self::Wood => "five_element.wood",
            Self::Fire => "five_element.fire",
            Self::Earth => "five_element.earth",
            Self::Metal => "five_element.metal",
            Self::Water => "five_element.water",
        }
    }

    fn from_index(index: usize) -> Self {
        match index % 5 {
            0 => Self::Wood,
            1 => Self::Fire,
            2 => Self::Earth,
            3 => Self::Metal,
            _ => Self::Water,
        }
    }
}

impl HeavenlyStem {
    pub fn element(self) -> FiveElement {
        FiveElement::from_index(self.index() / 2)
    }
}

impl EarthlyBranch {
    pub fn element(self) -> FiveElement {
        match self {
            EarthlyBranch::Yin | EarthlyBranch::Mao => FiveElement::Wood,
            EarthlyBranch::Si | EarthlyBranch::Wu => FiveElement::Fire,
            EarthlyBranch::Chen | EarthlyBranch::Xu | EarthlyBranch::Chou | EarthlyBranch::Wei => {
                FiveElement::Earth
            }
            EarthlyBranch::Shen | EarthlyBranch::You => FiveElement::Metal,
            EarthlyBranch::Hai | EarthlyBranch::Zi => FiveElement::Water,
        }
    }
}

/// Returns the locale-neutral Ten God key for `target` relative to `day_master`.
pub fn ten_god(day_master: HeavenlyStem, target: HeavenlyStem) -> &'static str {
    let day_element = day_master.index() / 2;
    let target_element = target.index() / 2;
    let same_polarity = day_master.index() % 2 == target.index() % 2;
    let relative = (target_element + 5 - day_element) % 5;
    terms::TEN_GOD_KEYS[relative * 2 + usize::from(!same_polarity)]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BirthInput {
    pub natal: [Option<Pillar>; 4],
    pub major_luck: Pillar,
    pub transit: [Pillar; 3],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChartSnapshot {
    pub columns: Vec<ChartColumn>,
    pub relation_graph: RelationGraph,
    pub facts: Vec<String>,
    pub versions: EngineVersions,
    pub warnings: Vec<BoundaryWarning>,
}

pub fn calculate_chart(
    input: BirthInput,
    versions: EngineVersions,
) -> Result<ChartSnapshot, EngineError> {
    let day_master = input.natal[2].ok_or(EngineError::InvalidDateTime)?.stem;
    let kinds = [
        ColumnKind::Year,
        ColumnKind::Month,
        ColumnKind::Day,
        ColumnKind::Hour,
    ];
    let mut columns: Vec<ChartColumn> = input
        .natal
        .into_iter()
        .enumerate()
        .map(|(index, pillar)| {
            let ten = pillar.map(|value| {
                if index == 2 {
                    terms::TEN_GOD_DAY_MASTER
                } else {
                    ten_god(day_master, value.stem)
                }
                .to_string()
            });
            let hidden = pillar
                .map(|value| hidden_stems(value.branch))
                .unwrap_or_default();
            ChartColumn {
                kind: kinds[index],
                pillar,
                source: if pillar.is_some() { "natal" } else { "missing" }.into(),
                ten_god: ten,
                hidden_stems: hidden,
                hidden_details: pillar
                    .map(|value| hidden_details(day_master, value.branch))
                    .unwrap_or_default(),
                stem_element: pillar.map(|value| value.stem.element()),
                branch_element: pillar.map(|value| value.branch.element()),
            }
        })
        .collect();
    let moving = [
        (ColumnKind::MajorLuck, input.major_luck),
        (ColumnKind::TransitYear, input.transit[0]),
        (ColumnKind::TransitMonth, input.transit[1]),
        (ColumnKind::TransitDay, input.transit[2]),
    ];
    columns.extend(moving.into_iter().map(|(kind, pillar)| ChartColumn {
        kind,
        pillar: Some(pillar),
        source: "transit".into(),
        ten_god: Some(ten_god(day_master, pillar.stem).into()),
        hidden_stems: hidden_stems(pillar.branch),
        hidden_details: hidden_details(day_master, pillar.branch),
        stem_element: Some(pillar.stem.element()),
        branch_element: Some(pillar.branch.element()),
    }));
    let pillars: Vec<_> = columns.iter().filter_map(|column| column.pillar).collect();
    let relation_graph = build_relation_graph(&pillars, &versions.rule_pack);
    let facts = relation_graph
        .edges
        .iter()
        .map(|edge| format!("{}:{}", edge.kind, edge.rule_id))
        .collect();
    let warnings = if input.natal[3].is_none() {
        vec![BoundaryWarning {
            code: "HOUR_UNKNOWN".into(),
            message_key: terms::WARNING_HOUR_UNKNOWN_CHART.into(),
        }]
    } else {
        Vec::new()
    };
    Ok(ChartSnapshot {
        columns,
        relation_graph,
        facts,
        versions,
        warnings,
    })
}

/// Returns the sexagenary baseline year pillar and year integer for a given observation timestamp.
/// Transitions to the upcoming sexagenary year once Lidong (立冬) has passed.
pub fn baseline_year_pillar(at: &DayContextInput) -> Result<(Pillar, i32), EngineError> {
    let local = resolve_local_datetime(at)?;
    let utc = local.with_timezone(&Utc);
    let lichun = solar_term_utc(local.year(), 315.0, 2, 4);
    let sexagenary_year = if utc < lichun {
        local.year() - 1
    } else {
        local.year()
    };
    let lidong = solar_term_utc(sexagenary_year, 225.0, 11, 7);
    let baseline = if utc >= lidong {
        sexagenary_year + 1
    } else {
        sexagenary_year
    };
    let cycle = (baseline - 4).rem_euclid(60);
    Ok((Pillar::from_cycle(cycle), baseline))
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum LuckDirection {
    Forward,
    Reverse,
}

/// Conventional converted age at which the first major-luck cycle starts (3 solar days = 1 year).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LuckStartAge {
    pub years: u8,
    pub months: u8,
    pub days: u8,
}

impl LuckStartAge {
    /// Formats as an ISO 8601 duration string such as `P1Y5M23D`.
    pub fn to_iso8601(self) -> String {
        format!("P{}Y{}M{}D", self.years, self.months, self.days)
    }

    fn plus_years(self, years: u8) -> Self {
        Self {
            years: self.years.saturating_add(years),
            ..self
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LuckStart {
    pub direction: LuckDirection,
    pub solar_term: String,
    pub solar_term_at: String,
    pub interval_seconds: i64,
    pub age: LuckStartAge,
    pub starts_at: String,
    pub exact: bool,
    pub rule: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PreciseLuckCycle {
    pub sequence: u8,
    pub start_age: LuckStartAge,
    pub starts_at: String,
    pub ends_at: String,
    pub pillar: Pillar,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LuckCycleTimeline {
    pub start: LuckStart,
    pub cycles: Vec<PreciseLuckCycle>,
}

/// Calculates the exact start instant and converted age of the first Major Luck (起运) cycle.
pub fn calculate_luck_start(
    birth: &DayContextInput,
    direction: LuckDirection,
) -> Result<LuckStart, EngineError> {
    let local_birth = resolve_local_datetime(birth)?;
    let birth_utc = local_birth.with_timezone(&Utc);
    let local_year = local_birth.year();
    let boundaries = [local_year - 1, local_year]
        .into_iter()
        .flat_map(relevant_term_boundaries);
    let (solar_term_index, solar_term_at) = match direction {
        LuckDirection::Forward => boundaries
            .filter(|(_, instant)| *instant >= birth_utc)
            .min_by_key(|(_, instant)| *instant),
        LuckDirection::Reverse => boundaries
            .filter(|(_, instant)| *instant <= birth_utc)
            .max_by_key(|(_, instant)| *instant),
    }
    .expect("adjacent solar-term boundary is always generated");
    let interval_milliseconds = (solar_term_at - birth_utc)
        .num_milliseconds()
        .unsigned_abs();
    let converted_days = converted_luck_age_days(interval_milliseconds);
    let age = LuckStartAge {
        years: (converted_days / 360) as u8,
        months: ((converted_days % 360) / 30) as u8,
        days: (converted_days % 30) as u8,
    };
    let starts_at = add_luck_age(local_birth, age).ok_or(EngineError::InvalidDateTime)?;
    Ok(LuckStart {
        direction,
        solar_term: terms::SOLAR_TERM_KEYS[solar_term_index].into(),
        solar_term_at: solar_term_at.to_rfc3339_opts(SecondsFormat::Secs, true),
        interval_seconds: (interval_milliseconds / 1_000) as i64,
        age,
        starts_at: starts_at.to_rfc3339_opts(SecondsFormat::Secs, false),
        exact: birth.hour_known,
        rule: "three-days-per-year-12-jie-v1".into(),
    })
}

/// Builds 12 dated ten-year Major Luck cycles (120 years total) in the birth location's time zone.
pub fn calculate_luck_cycle_timeline(
    month_pillar: Pillar,
    birth: &DayContextInput,
    direction: LuckDirection,
) -> Result<LuckCycleTimeline, EngineError> {
    let local_birth = resolve_local_datetime(birth)?;
    let start = calculate_luck_start(birth, direction)?;
    let first_start = add_luck_age(local_birth, start.age).ok_or(EngineError::InvalidDateTime)?;
    let base = pillar_cycle_index(month_pillar);
    let step = if direction == LuckDirection::Forward {
        1
    } else {
        -1
    };
    let cycles = (0..CYCLE_COUNT)
        .map(|index| {
            let cycle_start = first_start
                .checked_add_months(Months::new(index as u32 * 120))
                .ok_or(EngineError::InvalidDateTime)?;
            let cycle_end = first_start
                .checked_add_months(Months::new((index as u32 + 1) * 120))
                .ok_or(EngineError::InvalidDateTime)?;
            Ok(PreciseLuckCycle {
                sequence: index + 1,
                start_age: start.age.plus_years(index * 10),
                starts_at: cycle_start.to_rfc3339_opts(SecondsFormat::Secs, false),
                ends_at: cycle_end.to_rfc3339_opts(SecondsFormat::Secs, false),
                pillar: Pillar::from_cycle(base + step * (index as i32 + 1)),
            })
        })
        .collect::<Result<Vec<_>, EngineError>>()?;
    Ok(LuckCycleTimeline { start, cycles })
}

/// Returns the Major Luck cycle active at `at`, or `None` if `at` precedes the first cycle start.
pub fn active_luck_cycle<'a>(
    timeline: &'a LuckCycleTimeline,
    at: &DayContextInput,
) -> Result<Option<&'a PreciseLuckCycle>, EngineError> {
    let instant = resolve_local_datetime(at)?.with_timezone(&Utc);
    let first_start = parse_rfc3339_utc(&timeline.cycles[0].starts_at)?;
    if instant < first_start {
        return Ok(None);
    }
    Ok(timeline
        .cycles
        .iter()
        .find(|cycle| {
            let starts_at = parse_rfc3339_utc(&cycle.starts_at).expect("generated start date");
            let ends_at = parse_rfc3339_utc(&cycle.ends_at).expect("generated end date");
            starts_at <= instant && instant < ends_at
        })
        .or_else(|| timeline.cycles.last()))
}

fn converted_luck_age_days(interval_milliseconds: u64) -> u64 {
    const DAY_MILLISECONDS: u128 = 86_400_000;
    ((interval_milliseconds as u128 * 120 + DAY_MILLISECONDS / 2) / DAY_MILLISECONDS) as u64
}

fn add_luck_age(local_birth: DateTime<Tz>, age: LuckStartAge) -> Option<DateTime<Tz>> {
    local_birth
        .checked_add_months(Months::new(age.years as u32 * 12 + age.months as u32))?
        .checked_add_signed(chrono::Duration::days(age.days as i64))
}

fn parse_rfc3339_utc(value: &str) -> Result<DateTime<Utc>, EngineError> {
    DateTime::parse_from_rfc3339(value)
        .map(|instant| instant.with_timezone(&Utc))
        .map_err(|_| EngineError::InvalidDateTime)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LuckCycle {
    pub start_age: u8,
    pub end_age: u8,
    pub pillar: Pillar,
}

fn pillar_cycle_index(pillar: Pillar) -> i32 {
    (0..60)
        .find(|index| Pillar::from_cycle(*index) == pillar)
        .unwrap_or(0)
}

const CYCLE_COUNT: u8 = 12;

pub fn luck_cycles(
    month_pillar: Pillar,
    direction: LuckDirection,
    start_age: u8,
) -> Vec<LuckCycle> {
    let base = pillar_cycle_index(month_pillar);
    let step = if direction == LuckDirection::Forward {
        1
    } else {
        -1
    };
    (0..CYCLE_COUNT)
        .map(|index| {
            let age = start_age.saturating_add(index * 10);
            LuckCycle {
                start_age: age,
                end_age: age.saturating_add(9),
                pillar: Pillar::from_cycle(base + step * (index as i32 + 1)),
            }
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayStars {
    pub local_date: String,
    pub day_master: String,
    pub natal_day_pillar: String,
    pub natal_year_branch: String,
    pub target_branch: String,
    pub life_stage: DayLifeStage,
    pub shen_sha: Vec<shen_sha::ShenShaHit>,
    pub versions: EngineVersions,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayLifeStage {
    pub stage: life_stage::LifeStage,
    pub key: String,
    pub rule_id: String,
}

/// Calculates the Twelve Life Stage and canonical Symbolic Stars activated by a target date's
/// day branch relative to a person's natal birth chart.
pub fn calculate_day_stars(
    birth: DayContextInput,
    at: DayContextInput,
    versions: EngineVersions,
) -> Result<DayStars, EngineError> {
    let natal = calculate_day_context(birth, versions.clone())?;
    let today = calculate_day_context(at, versions.clone())?;
    let day_master = natal.day_pillar.stem;
    let target = today.day_pillar.branch;
    let subject = shen_sha::ShenShaSubject {
        day_stem: day_master,
        year_branch: natal.year_pillar.branch,
        day_pillar: natal.day_pillar,
    };
    let stage = life_stage::life_stage(day_master, target);
    Ok(DayStars {
        local_date: today.local_date,
        day_master: day_master.key().to_string(),
        natal_day_pillar: natal.day_pillar.key(),
        natal_year_branch: natal.year_pillar.branch.key().to_string(),
        target_branch: target.key().to_string(),
        life_stage: DayLifeStage {
            stage,
            key: stage.key().to_string(),
            rule_id: life_stage::life_stage_rule_id(day_master, target),
        },
        shen_sha: shen_sha::shen_sha_at(&subject, target),
        versions,
    })
}

/// Builds a full solar-year transit time ruler (12 solar months, daily pillars, and 60 luck columns)
/// relative to a given `day_master`.
pub fn chart_time_ruler(
    day_master: HeavenlyStem,
    year: i32,
    time_zone: &str,
    day_boundary: &str,
) -> Result<serde_json::Value, EngineError> {
    let zone: Tz = time_zone
        .parse()
        .map_err(|_| EngineError::InvalidTimeZone)?;
    let column = |kind, pillar: Pillar| ChartColumn {
        kind,
        pillar: Some(pillar),
        source: "transit".into(),
        ten_god: Some(ten_god(day_master, pillar.stem).into()),
        hidden_stems: hidden_stems(pillar.branch),
        hidden_details: hidden_details(day_master, pillar.branch),
        stem_element: Some(pillar.stem.element()),
        branch_element: Some(pillar.branch.element()),
    };
    let boundaries = relevant_term_boundaries(year);
    let next = relevant_term_boundaries(year + 1)[0].1;
    let year_pillar = Pillar::from_cycle((year - 4).rem_euclid(60));
    let mut months = Vec::new();
    for (ordinal, start) in &boundaries {
        let end = boundaries.get(ordinal + 1).map(|v| v.1).unwrap_or(next);
        let pillar = Pillar::new(
            HeavenlyStem::from_index(((year_pillar.stem.index() % 5) * 2 + 2 + ordinal) as i32),
            EarthlyBranch::from_index(2 + *ordinal as i32),
        );
        let mut date = start.with_timezone(&zone).date_naive();
        let stop = end.with_timezone(&zone).date_naive();
        let mut days = Vec::new();
        while date <= stop {
            let noon = zone
                .from_local_datetime(&date.and_hms_opt(12, 0, 0).unwrap())
                .single();
            if noon.is_some_and(|v| v >= *start && v < end) {
                let context = calculate_day_context(
                    DayContextInput {
                        local_datetime: format!("{date}T12:00:00"),
                        iana_timezone: time_zone.into(),
                        hour_known: true,
                        day_boundary: day_boundary.into(),
                        hour_precision: HourPrecision::Minute,
                    },
                    EngineVersions::default(),
                )?;
                days.push(serde_json::json!({
                    "date": date.to_string(),
                    "column": column(ColumnKind::TransitDay, context.day_pillar)
                }));
            }
            date = date.succ_opt().ok_or(EngineError::InvalidDateTime)?;
        }
        months.push(serde_json::json!({
            "ordinal": ordinal,
            "start": start.to_rfc3339(),
            "end": end.to_rfc3339(),
            "column": column(ColumnKind::TransitMonth, pillar),
            "days": days
        }));
    }
    let years: Vec<_> = ((year - 10)..year + 10)
        .map(|y| {
            serde_json::json!({
                "year": y,
                "column": column(ColumnKind::TransitYear, Pillar::from_cycle((y - 4).rem_euclid(60)))
            })
        })
        .collect();
    Ok(serde_json::json!({
        "year": year,
        "column": column(ColumnKind::TransitYear, year_pillar),
        "years": years,
        "months": months,
        "luckColumns": (0..60)
            .map(|i| column(ColumnKind::MajorLuck, Pillar::from_cycle(i)))
            .collect::<Vec<_>>()
    }))
}

#[cfg(test)]
mod luck_start_unit_tests {
    use super::converted_luck_age_days;

    #[test]
    fn converts_elapsed_time_with_the_three_days_per_year_rule() {
        assert_eq!(converted_luck_age_days(3 * 86_400_000), 360);
        assert_eq!(converted_luck_age_days(86_400_000), 120);
        assert_eq!(converted_luck_age_days(2 * 3_600_000), 10);
    }
}
