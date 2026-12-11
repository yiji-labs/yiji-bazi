# `yiji-bazi-core`

Deterministic Chinese Sexagenary (Ganzhi) calendar and BaZi (Four Pillars) calculation engine in pure Rust, extracted from [Yiji Journal](https://yijijournal.com/?utm_source=crates_io&utm_medium=readme&utm_campaign=yiji-bazi-core).

## Highlights

- **Global True Solar Time v2**: Any IANA time zone and longitude (`-180°..180°`), stripping DST exactly once (including historical China DST 1986–1991, US/EU DST, and pre-1900 LMT) without shifting traditional two-hour branch slots.
- **Complete Structural BaZi Chart**: Astronomical 12-Jie solar-term boundaries, Ten Gods, hidden stems, 120-year Major Luck (大运) timelines, 10-year transits, stem & branch relation graphs (combines, clashes, punishments, harms, breaks, three harmonies/meetings, half-combines, hidden combines), Twelve Life Stages (长生十二宫), 12 canonical Symbolic Stars (神煞), and Void Branches (空亡).
- **Reverse Ganzhi Search**: Given Four Pillars, locate every matching Gregorian date and cross-midnight Zi-hour window across centuries, re-verified by the forward engine.
- **Lunar → Solar & Daily Flying Stars**: Leap-month-validated lunar-to-solar conversion and daily Nine Flying Stars (日家紫白九宫) + Three-Harmony Sha.
- **Clock-free & Locale-neutral**: Zero system-clock access; every concept is emitted as a stable ASCII Romanized key (`ten_god.bi_jian`, `pillar.jia_zi`) ready for multi-language rendering.

## Quick Example

```rust
use yiji_bazi_core::{
    DayContextInput, EngineVersions, HourPrecision,
    profile::{BaziChartInput, TimeBasis, calculate_bazi_chart},
};

let report = calculate_bazi_chart(
    BaziChartInput {
        birth: DayContextInput {
            local_datetime: "1995-08-15T07:30:00".into(),
            iana_timezone: "Asia/Shanghai".into(),
            hour_known: true,
            day_boundary: "midnight".into(),
            hour_precision: HourPrecision::Minute,
        },
        sex: "female".into(),
        at: None,
        longitude: Some(104.0668), // Chengdu
        time_basis: TimeBasis::TrueSolar,
    },
    EngineVersions::default(),
)?;
println!("Day Master: {} ({})", report.day_master.glyph(), report.day_pillar_slug);
```

## Looking for Interactive Charts & Full Personal Blueprints?

`yiji-bazi-core` intentionally stops at **deterministic structural coordinates** — it never outputs fortune-telling verdicts.

If you want an interactive True Solar Time visualizer, 60-pillar encyclopedia, or a full 7-volume structured Personal Blueprint built on this engine:

- **Global (EN / 繁體中文 / 日本語 / 한국어)**: [yijijournal.com](https://yijijournal.com/?utm_source=crates_io&utm_medium=readme&utm_campaign=yiji-bazi-core)
- **China Mainland (简体中文)**: [www.jiazidiary.com](https://www.jiazidiary.com/?utm_source=crates_io&utm_medium=readme&utm_campaign=yiji-bazi-core)

## License

Dual-licensed under [MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE).
