//! Twelve Life Stages (长生十二宫 / 十二运) of a Heavenly Stem across the twelve Earthly Branches.
//!
//! Follows the classical Ziping convention:
//! - Yang stems walk forward; Yin stems walk backward.
//! - Earth borrows Fire (`Wu` follows `Bing`, `Ji` follows `Ding`).
//! - Emits neutral structural stage keys and rule IDs without auspicious/inauspicious verdicts.

use crate::{EarthlyBranch, HeavenlyStem, terms};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub enum LifeStage {
    ChangSheng,
    MuYu,
    GuanDai,
    LinGuan,
    DiWang,
    Shuai,
    Bing,
    Si,
    Mu,
    Jue,
    Tai,
    Yang,
}

impl LifeStage {
    fn from_offset(offset: usize) -> Self {
        [
            Self::ChangSheng,
            Self::MuYu,
            Self::GuanDai,
            Self::LinGuan,
            Self::DiWang,
            Self::Shuai,
            Self::Bing,
            Self::Si,
            Self::Mu,
            Self::Jue,
            Self::Tai,
            Self::Yang,
        ][offset % 12]
    }

    fn index(self) -> usize {
        self as usize
    }

    pub fn slug(self) -> &'static str {
        terms::LIFE_STAGE_SLUGS[self.index()]
    }

    pub fn key(self) -> &'static str {
        terms::LIFE_STAGE_KEYS[self.index()]
    }
}

/// Origin branch (ChangSheng / 长生) for each Heavenly Stem; Earth borrows Fire.
const CHANG_SHENG_ORIGIN: [EarthlyBranch; 10] = [
    EarthlyBranch::Hai,  // Jia
    EarthlyBranch::Wu,   // Yi
    EarthlyBranch::Yin,  // Bing
    EarthlyBranch::You,  // Ding
    EarthlyBranch::Yin,  // Wu (borrows Bing)
    EarthlyBranch::You,  // Ji (borrows Ding)
    EarthlyBranch::Si,   // Geng
    EarthlyBranch::Zi,   // Xin
    EarthlyBranch::Shen, // Ren
    EarthlyBranch::Mao,  // Gui
];

/// Returns the Twelve Life Stage of `day_master` on `branch`.
pub fn life_stage(day_master: HeavenlyStem, branch: EarthlyBranch) -> LifeStage {
    let origin = CHANG_SHENG_ORIGIN[day_master as usize] as i32;
    let target = branch as i32;
    let forward = (day_master as usize).is_multiple_of(2);
    let offset = if forward {
        target - origin
    } else {
        origin - target
    };
    LifeStage::from_offset(offset.rem_euclid(12) as usize)
}

/// Returns a deterministic rule identifier such as `life_stage.jia-hai`.
pub fn life_stage_rule_id(day_master: HeavenlyStem, branch: EarthlyBranch) -> String {
    format!("life_stage.{}-{}", day_master.slug(), branch.slug())
}

#[cfg(test)]
mod tests {
    use super::*;
    use EarthlyBranch::*;
    use HeavenlyStem as S;

    #[test]
    fn jia_walks_forward_from_hai() {
        let expected = [
            (Hai, LifeStage::ChangSheng),
            (Zi, LifeStage::MuYu),
            (Chou, LifeStage::GuanDai),
            (Yin, LifeStage::LinGuan),
            (Mao, LifeStage::DiWang),
            (Chen, LifeStage::Shuai),
            (Si, LifeStage::Bing),
            (Wu, LifeStage::Si),
            (Wei, LifeStage::Mu),
            (Shen, LifeStage::Jue),
            (You, LifeStage::Tai),
            (Xu, LifeStage::Yang),
        ];
        for (branch, stage) in expected {
            assert_eq!(life_stage(S::Jia, branch), stage);
        }
    }

    #[test]
    fn yi_walks_backward_from_wu() {
        let expected = [
            (Wu, LifeStage::ChangSheng),
            (Si, LifeStage::MuYu),
            (Chen, LifeStage::GuanDai),
            (Mao, LifeStage::LinGuan),
            (Yin, LifeStage::DiWang),
            (Chou, LifeStage::Shuai),
            (Zi, LifeStage::Bing),
            (Hai, LifeStage::Si),
            (Xu, LifeStage::Mu),
            (You, LifeStage::Jue),
            (Shen, LifeStage::Tai),
            (Wei, LifeStage::Yang),
        ];
        for (branch, stage) in expected {
            assert_eq!(life_stage(S::Yi, branch), stage);
        }
    }

    #[test]
    fn geng_meets_chou_in_the_tomb() {
        assert_eq!(life_stage(S::Geng, Chou), LifeStage::Mu);
    }

    #[test]
    fn earth_borrows_the_fire_stems() {
        for branch in [Zi, Chou, Yin, Mao, Chen, Si, Wu, Wei, Shen, You, Xu, Hai] {
            assert_eq!(life_stage(S::Wu, branch), life_stage(S::Bing, branch));
            assert_eq!(life_stage(S::Ji, branch), life_stage(S::Ding, branch));
        }
    }

    #[test]
    fn each_stem_covers_every_stage_exactly_once() {
        for stem in [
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
        ] {
            let mut seen = std::collections::BTreeSet::new();
            for branch in [Zi, Chou, Yin, Mao, Chen, Si, Wu, Wei, Shen, You, Xu, Hai] {
                seen.insert(life_stage(stem, branch));
            }
            assert_eq!(seen.len(), 12);
        }
    }

    #[test]
    fn lin_guan_is_the_lu_branch() {
        for stem in [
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
        ] {
            let lu = crate::shen_sha::lu_branch(stem);
            assert_eq!(life_stage(stem, lu), LifeStage::LinGuan);
        }
    }
}
