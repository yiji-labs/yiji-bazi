//! High-level one-shot BaZi (Four Pillars) profile casting API.
//!
//! Combines optional True Solar Time v2 resolution, natal Four Pillars, Ten Gods, hidden stems,
//! Five Elements surface tally, 120-year Major Luck (大运) timeline, 10-year transit sequence,
//! stem/branch relation graph, natal Twelve Life Stages, natal Symbolic Stars (神煞), and Void
//! Branches (空亡) into a single structured snapshot.

use crate::birth_time::{BirthTimeResolution, resolve_birth_time_zoned};
use crate::life_stage::{LifeStage, life_stage, life_stage_rule_id};
use crate::shen_sha::{ShenShaHit, ShenShaSubject, kong_wang_branches, shen_sha_at};
use crate::{
    BirthInput, BoundaryWarning, ChartColumn, DayContextInput, EarthlyBranch, EngineError,
    EngineVersions, FiveElement, HeavenlyStem, LuckDirection, LuckStart, Pillar, PreciseLuckCycle,
    RelationGraph, TransitYear, active_luck_cycle, baseline_year_pillar, build_relation_graph,
    calculate_chart, calculate_day_context, calculate_luck_cycle_timeline, transit_year_sequence,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum TimeBasis {
    /// Use True Solar Time when `longitude` is supplied (falls back to legal civil time if absent).
    #[default]
    TrueSolar,
    /// Always cast using the legal civil wall clock (still removing active DST).
    Legal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BaziChartInput {
    pub birth: DayContextInput,
    /// `"male"` or `"female"` (determines forward/reverse Major Luck direction).
    pub sex: String,
    /// Optional observation moment for active Major Luck and transit pillars.
    /// Defaults to `birth` if omitted.
    #[serde(default)]
    pub at: Option<DayContextInput>,
    /// Optional birthplace longitude in degrees (`-180.0..=180.0`) for True Solar Time v2.
    #[serde(default)]
    pub longitude: Option<f64>,
    /// Whether to cast the chart using True Solar Time or legal civil time when `longitude` is set.
    #[serde(default)]
    pub time_basis: TimeBasis,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ElementCounts {
    pub wood: u8,
    pub fire: u8,
    pub earth: u8,
    pub metal: u8,
    pub water: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NatalPillarStars {
    pub position: String,
    pub pillar: Pillar,
    pub life_stage: LifeStage,
    pub life_stage_key: String,
    pub life_stage_rule_id: String,
    pub shen_sha: Vec<ShenShaHit>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnrichedLuckCycle {
    pub sequence: u8,
    pub start_age: crate::LuckStartAge,
    pub starts_at: String,
    pub ends_at: String,
    pub pillar: Pillar,
    pub stem_element: FiveElement,
    pub branch_element: FiveElement,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub solar_start_year: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BaziChartReport {
    pub time_basis_used: TimeBasis,
    pub effective_birth_datetime: String,
    pub timezone: String,
    pub lunar_display: Option<String>,
    pub day_master: HeavenlyStem,
    pub day_master_element: FiveElement,
    pub day_pillar_slug: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub true_solar_resolution: Option<BirthTimeResolution>,
    pub columns: Vec<ChartColumn>,
    pub surface_elements: ElementCounts,
    pub kong_wang: Option<[EarthlyBranch; 2]>,
    pub natal_stars: Vec<NatalPillarStars>,
    pub relation_graph: RelationGraph,
    pub luck_start: LuckStart,
    pub luck_cycles: Vec<EnrichedLuckCycle>,
    pub active_luck_cycle: Option<PreciseLuckCycle>,
    pub transit_years: Vec<TransitYear>,
    pub warnings: Vec<BoundaryWarning>,
    pub versions: EngineVersions,
}

/// Casts a full deterministic BaZi chart with optional global True Solar Time v2 resolution.
pub fn calculate_bazi_chart(
    input: BaziChartInput,
    versions: EngineVersions,
) -> Result<BaziChartReport, EngineError> {
    if input.sex != "male" && input.sex != "female" {
        return Err(EngineError::InvalidSex);
    }

    let true_solar_resolution = match input.longitude {
        Some(lon) => Some(resolve_birth_time_zoned(
            input.birth.clone(),
            lon,
            versions.clone(),
        )?),
        None => None,
    };

    let (time_basis_used, effective_birth) = match (&true_solar_resolution, input.time_basis) {
        (Some(res), TimeBasis::TrueSolar) => match &res.true_solar {
            Some(ts) => (
                TimeBasis::TrueSolar,
                DayContextInput {
                    local_datetime: ts.effective_local_datetime.clone(),
                    ..input.birth.clone()
                },
            ),
            None => (TimeBasis::Legal, input.birth.clone()),
        },
        _ => (TimeBasis::Legal, input.birth.clone()),
    };

    let at = input.at.unwrap_or_else(|| effective_birth.clone());
    let birth_context = calculate_day_context(effective_birth.clone(), versions.clone())?;
    let at_context = calculate_day_context(at.clone(), versions.clone())?;

    let yang_year = (birth_context.year_pillar.stem as usize).is_multiple_of(2);
    let direction = if (input.sex == "male") == yang_year {
        LuckDirection::Forward
    } else {
        LuckDirection::Reverse
    };

    let timeline =
        calculate_luck_cycle_timeline(birth_context.month_pillar, &effective_birth, direction)?;
    let active_cycle = active_luck_cycle(&timeline, &at)?.cloned();
    let major_luck = active_cycle
        .as_ref()
        .or_else(|| timeline.cycles.first())
        .expect("non-empty luck cycles")
        .pillar;

    let birth_input = BirthInput {
        natal: [
            Some(birth_context.year_pillar),
            Some(birth_context.month_pillar),
            Some(birth_context.day_pillar),
            birth_context.hour_pillar,
        ],
        major_luck,
        transit: [
            at_context.year_pillar,
            at_context.month_pillar,
            at_context.day_pillar,
        ],
    };

    let mut chart = calculate_chart(birth_input, versions.clone())?;
    if active_cycle.is_none() {
        chart.columns[4].pillar = None;
        chart.columns[4].source = "not-started".into();
        chart.columns[4].ten_god = None;
        chart.columns[4].hidden_stems.clear();
        chart.columns[4].hidden_details.clear();
        let pillars: Vec<_> = chart
            .columns
            .iter()
            .filter_map(|column| column.pillar)
            .collect();
        chart.relation_graph = build_relation_graph(&pillars, &chart.versions.rule_pack);
    }

    let mut warnings = birth_context.warnings;
    for w in chart.warnings {
        if !warnings.iter().any(|existing| existing.code == w.code) {
            warnings.push(w);
        }
    }

    let day_master = birth_context.day_pillar.stem;
    let subject = ShenShaSubject {
        day_stem: day_master,
        year_branch: birth_context.year_pillar.branch,
        day_pillar: birth_context.day_pillar,
    };

    let natal_slots: [(&'static str, Option<Pillar>); 4] = [
        ("year", Some(birth_context.year_pillar)),
        ("month", Some(birth_context.month_pillar)),
        ("day", Some(birth_context.day_pillar)),
        ("hour", birth_context.hour_pillar),
    ];

    let mut surface = ElementCounts {
        wood: 0,
        fire: 0,
        earth: 0,
        metal: 0,
        water: 0,
    };
    let mut natal_stars = Vec::with_capacity(4);
    for (position, maybe_pillar) in natal_slots {
        let Some(pillar) = maybe_pillar else { continue };
        for elem in [pillar.stem.element(), pillar.branch.element()] {
            match elem {
                FiveElement::Wood => surface.wood += 1,
                FiveElement::Fire => surface.fire += 1,
                FiveElement::Earth => surface.earth += 1,
                FiveElement::Metal => surface.metal += 1,
                FiveElement::Water => surface.water += 1,
            }
        }
        let stage = life_stage(day_master, pillar.branch);
        natal_stars.push(NatalPillarStars {
            position: position.to_string(),
            pillar,
            life_stage: stage,
            life_stage_key: stage.key().to_string(),
            life_stage_rule_id: life_stage_rule_id(day_master, pillar.branch),
            shen_sha: shen_sha_at(&subject, pillar.branch),
        });
    }

    let luck_cycles: Vec<EnrichedLuckCycle> = timeline
        .cycles
        .iter()
        .map(|cycle| {
            let solar_start_year = cycle.starts_at.get(..19).and_then(|dt| {
                let start_input = DayContextInput {
                    local_datetime: dt.into(),
                    iana_timezone: effective_birth.iana_timezone.clone(),
                    hour_known: true,
                    day_boundary: effective_birth.day_boundary.clone(),
                    hour_precision: crate::HourPrecision::Minute,
                };
                baseline_year_pillar(&start_input)
                    .ok()
                    .map(|(_, year)| year)
            });
            EnrichedLuckCycle {
                sequence: cycle.sequence,
                start_age: cycle.start_age,
                starts_at: cycle.starts_at.clone(),
                ends_at: cycle.ends_at.clone(),
                pillar: cycle.pillar,
                stem_element: cycle.pillar.stem.element(),
                branch_element: cycle.pillar.branch.element(),
                solar_start_year,
            }
        })
        .collect();

    let birth_year: i32 = effective_birth
        .local_datetime
        .get(..4)
        .and_then(|slice| slice.parse().ok())
        .unwrap_or(0);
    let from_year: i32 = active_cycle
        .as_ref()
        .and_then(|cycle| cycle.starts_at.get(..4))
        .and_then(|slice| slice.parse().ok())
        .or_else(|| at.local_datetime.get(..4).and_then(|s| s.parse().ok()))
        .unwrap_or(birth_year);
    let transit_years = transit_year_sequence(from_year, 10, birth_year);

    let day_pillar_slug = format!(
        "{}-{}",
        birth_context.day_pillar.stem.slug(),
        birth_context.day_pillar.branch.slug()
    );

    Ok(BaziChartReport {
        time_basis_used,
        effective_birth_datetime: effective_birth.local_datetime,
        timezone: birth_context.timezone,
        lunar_display: birth_context.lunar_display,
        day_master,
        day_master_element: day_master.element(),
        day_pillar_slug,
        true_solar_resolution,
        columns: chart.columns,
        surface_elements: surface,
        kong_wang: kong_wang_branches(birth_context.day_pillar),
        natal_stars,
        relation_graph: chart.relation_graph,
        luck_start: timeline.start,
        luck_cycles,
        active_luck_cycle: active_cycle,
        transit_years,
        warnings,
        versions,
    })
}
