//! Twelve canonical Symbolic Stars (神煞) with unambiguous, deterministic classical rules.
//!
//! Includes only stars with a single consensus derivation rule grounded in pillar structure:
//! - Anchored on Day Stem: `TianYiGuiRen`, `WenChang`, `LuShen`, `YangRen` (Yang stems only), `JinYu`
//! - Anchored on Year Branch (three-harmony triad): `TaoHua`, `YiMa`, `HuaGai`, `JiangXing`, `JieSha`, `WangShen`
//! - Anchored on Day Pillar (sexagenary decade): `KongWang`
//!
//! Emits neutral terminology keys, anchor keys, and rule IDs — never auspicious/inauspicious verdicts.

use crate::{EarthlyBranch, HeavenlyStem, Pillar, terms};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub enum ShenShaAnchor {
    /// Derived from the natal Day Stem.
    DayStem,
    /// Derived from the natal Year Branch triad.
    YearBranch,
    /// Derived from the natal Day Pillar sexagenary decade (旬).
    DayPillar,
}

/// Twelve canonical Symbolic Stars in declaration order.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub enum ShenSha {
    TianYiGuiRen,
    WenChang,
    LuShen,
    YangRen,
    JinYu,
    TaoHua,
    YiMa,
    HuaGai,
    JiangXing,
    JieSha,
    WangShen,
    KongWang,
}

impl ShenSha {
    fn index(self) -> usize {
        self as usize
    }

    pub fn slug(self) -> &'static str {
        terms::SHEN_SHA_SLUGS[self.index()]
    }

    pub fn key(self) -> &'static str {
        terms::SHEN_SHA_KEYS[self.index()]
    }

    pub fn anchor(self) -> ShenShaAnchor {
        match self {
            Self::TianYiGuiRen | Self::WenChang | Self::LuShen | Self::YangRen | Self::JinYu => {
                ShenShaAnchor::DayStem
            }
            Self::TaoHua
            | Self::YiMa
            | Self::HuaGai
            | Self::JiangXing
            | Self::JieSha
            | Self::WangShen => ShenShaAnchor::YearBranch,
            Self::KongWang => ShenShaAnchor::DayPillar,
        }
    }

    /// Canonical order used for deterministic hit ordering.
    pub const ALL: [ShenSha; 12] = [
        Self::TianYiGuiRen,
        Self::WenChang,
        Self::LuShen,
        Self::YangRen,
        Self::JinYu,
        Self::TaoHua,
        Self::YiMa,
        Self::HuaGai,
        Self::JiangXing,
        Self::JieSha,
        Self::WangShen,
        Self::KongWang,
    ];
}

/// Natal anchor reference needed to evaluate symbolic stars on any target branch.
#[derive(Debug, Clone, Copy)]
pub struct ShenShaSubject {
    pub day_stem: HeavenlyStem,
    pub year_branch: EarthlyBranch,
    pub day_pillar: Pillar,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ShenShaHit {
    pub star: ShenSha,
    pub key: String,
    pub anchor: ShenShaAnchor,
    pub anchor_key: String,
    pub rule_id: String,
}

/// Lu branch (禄神 / LinGuan position) for each Heavenly Stem.
pub fn lu_branch(stem: HeavenlyStem) -> EarthlyBranch {
    use EarthlyBranch::*;
    [Yin, Mao, Si, Wu, Si, Wu, Shen, You, Hai, Zi][stem as usize]
}

/// Yang Blade (羊刃) for Yang stems only; Yin stems return `None`.
fn yang_ren_branch(stem: HeavenlyStem) -> Option<EarthlyBranch> {
    use EarthlyBranch::*;
    match stem {
        HeavenlyStem::Jia => Some(Mao),
        HeavenlyStem::Bing | HeavenlyStem::Wu => Some(Wu),
        HeavenlyStem::Geng => Some(You),
        HeavenlyStem::Ren => Some(Zi),
        _ => None,
    }
}

/// Golden Carriage (金舆) = two branches ahead of Lu.
fn jin_yu_branch(stem: HeavenlyStem) -> EarthlyBranch {
    EarthlyBranch::from_index(lu_branch(stem) as i32 + 2)
}

/// Heavenly Nobleman (天乙贵人).
fn tian_yi_branches(stem: HeavenlyStem) -> [EarthlyBranch; 2] {
    use EarthlyBranch::*;
    use HeavenlyStem as S;
    match stem {
        S::Jia | S::Wu | S::Geng => [Chou, Wei],
        S::Yi | S::Ji => [Zi, Shen],
        S::Bing | S::Ding => [Hai, You],
        S::Xin => [Wu, Yin],
        S::Ren | S::Gui => [Si, Mao],
    }
}

/// Academic Star (文昌).
fn wen_chang_branch(stem: HeavenlyStem) -> EarthlyBranch {
    use EarthlyBranch::*;
    [Si, Wu, Shen, You, Shen, You, Hai, Zi, Yin, Mao][stem as usize]
}

/// Six triad-anchored stars ordered as:
/// `[TaoHua, YiMa, HuaGai, JiangXing, JieSha, WangShen]`.
fn triad_stars(year_branch: EarthlyBranch) -> [EarthlyBranch; 6] {
    use EarthlyBranch::*;
    match year_branch {
        Yin | Wu | Xu => [Mao, Shen, Xu, Wu, Hai, Si],
        Shen | Zi | Chen => [You, Yin, Chen, Zi, Si, Hai],
        Si | You | Chou => [Wu, Hai, Chou, You, Yin, Shen],
        Hai | Mao | Wei => [Zi, Si, Wei, Mao, Shen, Yin],
    }
}

/// 0-based index (`0..60`) of a valid pillar in the sexagenary cycle; `None` for invalid parity pairs.
pub fn sexagenary_index(pillar: Pillar) -> Option<u8> {
    let stem = pillar.stem as i32;
    let branch = pillar.branch as i32;
    (0..60)
        .find(|index| index % 10 == stem && index % 12 == branch)
        .map(|index| index as u8)
}

/// Two Void Branches (空亡 / 旬空) for the decade containing `day_pillar`.
pub fn kong_wang_branches(day_pillar: Pillar) -> Option<[EarthlyBranch; 2]> {
    let index = sexagenary_index(day_pillar)? as i32;
    let head_branch = (index - index % 10).rem_euclid(12);
    Some([
        EarthlyBranch::from_index(head_branch + 10),
        EarthlyBranch::from_index(head_branch + 11),
    ])
}

/// Evaluates all symbolic stars activated on `target` relative to the natal `subject`.
pub fn shen_sha_at(subject: &ShenShaSubject, target: EarthlyBranch) -> Vec<ShenShaHit> {
    let mut hits = Vec::new();
    let triad = triad_stars(subject.year_branch);
    let kong_wang = kong_wang_branches(subject.day_pillar);

    for star in ShenSha::ALL {
        let (matched, anchor_key) = match star {
            ShenSha::TianYiGuiRen => (
                tian_yi_branches(subject.day_stem).contains(&target),
                subject.day_stem.key().to_string(),
            ),
            ShenSha::WenChang => (
                wen_chang_branch(subject.day_stem) == target,
                subject.day_stem.key().to_string(),
            ),
            ShenSha::LuShen => (
                lu_branch(subject.day_stem) == target,
                subject.day_stem.key().to_string(),
            ),
            ShenSha::YangRen => (
                yang_ren_branch(subject.day_stem) == Some(target),
                subject.day_stem.key().to_string(),
            ),
            ShenSha::JinYu => (
                jin_yu_branch(subject.day_stem) == target,
                subject.day_stem.key().to_string(),
            ),
            ShenSha::TaoHua => (triad[0] == target, subject.year_branch.key().to_string()),
            ShenSha::YiMa => (triad[1] == target, subject.year_branch.key().to_string()),
            ShenSha::HuaGai => (triad[2] == target, subject.year_branch.key().to_string()),
            ShenSha::JiangXing => (triad[3] == target, subject.year_branch.key().to_string()),
            ShenSha::JieSha => (triad[4] == target, subject.year_branch.key().to_string()),
            ShenSha::WangShen => (triad[5] == target, subject.year_branch.key().to_string()),
            ShenSha::KongWang => (
                kong_wang.is_some_and(|pair| pair.contains(&target)),
                subject.day_pillar.key(),
            ),
        };
        if matched {
            hits.push(ShenShaHit {
                star,
                key: star.key().to_string(),
                anchor: star.anchor(),
                anchor_key,
                rule_id: shen_sha_rule_id(star, subject, target),
            });
        }
    }
    hits
}

fn shen_sha_rule_id(star: ShenSha, subject: &ShenShaSubject, target: EarthlyBranch) -> String {
    let anchor_slug = match star.anchor() {
        ShenShaAnchor::DayStem => subject.day_stem.slug().to_string(),
        ShenShaAnchor::YearBranch => subject.year_branch.slug().to_string(),
        ShenShaAnchor::DayPillar => format!(
            "{}_{}",
            subject.day_pillar.stem.slug(),
            subject.day_pillar.branch.slug()
        ),
    };
    format!("shen_sha.{}.{}-{}", star.slug(), anchor_slug, target.slug())
}

#[cfg(test)]
mod tests {
    use super::*;
    use EarthlyBranch::*;
    use HeavenlyStem as S;

    const ALL_BRANCHES: [EarthlyBranch; 12] =
        [Zi, Chou, Yin, Mao, Chen, Si, Wu, Wei, Shen, You, Xu, Hai];
    const ALL_STEMS: [HeavenlyStem; 10] = [
        S::Jia,
        S::Yi,
        S::Bing,
        S::Ding,
        S::Wu,
        S::Ji,
        S::Geng,
        S::Xin,
        S::Ren,
        S::Gui,
    ];

    fn subject() -> ShenShaSubject {
        ShenShaSubject {
            day_stem: S::Geng,
            year_branch: You,
            day_pillar: Pillar::new(S::Geng, Wu),
        }
    }

    fn stars_at(target: EarthlyBranch) -> Vec<ShenSha> {
        shen_sha_at(&subject(), target)
            .into_iter()
            .map(|hit| hit.star)
            .collect()
    }

    #[test]
    fn reference_day_hits_expected_stars() {
        assert_eq!(stars_at(Chou), vec![ShenSha::TianYiGuiRen, ShenSha::HuaGai]);
    }

    #[test]
    fn lu_and_ren_agree_with_the_life_stages() {
        for stem in ALL_STEMS {
            assert_eq!(
                crate::life_stage::life_stage(stem, lu_branch(stem)),
                crate::life_stage::LifeStage::LinGuan
            );
            if let Some(ren) = yang_ren_branch(stem) {
                assert_eq!(
                    crate::life_stage::life_stage(stem, ren),
                    crate::life_stage::LifeStage::DiWang
                );
            }
        }
    }

    #[test]
    fn yin_stems_carry_no_blade() {
        for stem in [S::Yi, S::Ding, S::Ji, S::Xin, S::Gui] {
            assert_eq!(yang_ren_branch(stem), None);
            for branch in ALL_BRANCHES {
                let subject = ShenShaSubject {
                    day_stem: stem,
                    year_branch: Zi,
                    day_pillar: Pillar::new(S::Jia, Zi),
                };
                assert!(
                    !shen_sha_at(&subject, branch)
                        .iter()
                        .any(|hit| hit.star == ShenSha::YangRen)
                );
            }
        }
    }

    #[test]
    fn each_decade_empties_two_branches() {
        let expected = [
            (Pillar::new(S::Jia, Zi), [Xu, Hai]),
            (Pillar::new(S::Jia, Xu), [Shen, You]),
            (Pillar::new(S::Jia, Shen), [Wu, Wei]),
            (Pillar::new(S::Jia, Wu), [Chen, Si]),
            (Pillar::new(S::Jia, Chen), [Yin, Mao]),
            (Pillar::new(S::Jia, Yin), [Zi, Chou]),
        ];
        for (head, pair) in expected {
            assert_eq!(kong_wang_branches(head), Some(pair));
        }
    }

    #[test]
    fn pillars_in_one_decade_share_their_void() {
        assert_eq!(
            kong_wang_branches(Pillar::new(S::Gui, You)),
            kong_wang_branches(Pillar::new(S::Jia, Zi))
        );
    }

    #[test]
    fn impossible_pillars_have_no_index() {
        assert_eq!(sexagenary_index(Pillar::new(S::Jia, Chou)), None);
        assert_eq!(kong_wang_branches(Pillar::new(S::Jia, Chou)), None);
        assert_eq!(sexagenary_index(Pillar::new(S::Jia, Zi)), Some(0));
        assert_eq!(sexagenary_index(Pillar::new(S::Gui, Hai)), Some(59));
    }

    #[test]
    fn triad_stars_never_collide() {
        for year_branch in ALL_BRANCHES {
            let stars = triad_stars(year_branch);
            let unique: std::collections::BTreeSet<_> = stars.iter().collect();
            assert_eq!(unique.len(), 6);
        }
    }

    #[test]
    fn one_triad_answers_alike() {
        for group in [
            [Yin, Wu, Xu],
            [Shen, Zi, Chen],
            [Si, You, Chou],
            [Hai, Mao, Wei],
        ] {
            assert_eq!(triad_stars(group[0]), triad_stars(group[1]));
            assert_eq!(triad_stars(group[1]), triad_stars(group[2]));
        }
    }

    #[test]
    fn the_horse_clashes_the_triads_birth() {
        for (birth, horse) in [(Yin, Shen), (Shen, Yin), (Si, Hai), (Hai, Si)] {
            assert_eq!(triad_stars(birth)[1], horse);
        }
    }

    #[test]
    fn hits_keep_the_declared_order() {
        for branch in ALL_BRANCHES {
            let hits = stars_at(branch);
            let mut sorted = hits.clone();
            sorted.sort_by_key(|star| *star as usize);
            assert_eq!(hits, sorted);
        }
    }

    #[test]
    fn rule_ids_stay_ascii() {
        for branch in ALL_BRANCHES {
            for hit in shen_sha_at(&subject(), branch) {
                assert!(hit.rule_id.is_ascii());
                assert!(hit.key.is_ascii());
                assert!(hit.anchor_key.is_ascii());
            }
        }
    }
}
