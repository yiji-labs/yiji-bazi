//! Locale-neutral abstract terminology keys emitted by the deterministic engine.
//!
//! The kernel is completely language-agnostic: every human-readable concept is
//! emitted as a stable ASCII Romanized key (e.g., `ten_god.bi_jian`,
//! `heavenly_stem.jia`). Downstream consumers map these keys to Simplified
//! Chinese, Traditional Chinese, English, Japanese, Korean, or any custom locale.

/// Heavenly Stems (`HeavenlyStem` declaration order).
pub const STEM_SLUGS: [&str; 10] = [
    "jia", "yi", "bing", "ding", "wu", "ji", "geng", "xin", "ren", "gui",
];

pub const STEM_KEYS: [&str; 10] = [
    "heavenly_stem.jia",
    "heavenly_stem.yi",
    "heavenly_stem.bing",
    "heavenly_stem.ding",
    "heavenly_stem.wu",
    "heavenly_stem.ji",
    "heavenly_stem.geng",
    "heavenly_stem.xin",
    "heavenly_stem.ren",
    "heavenly_stem.gui",
];

/// Earthly Branches (`EarthlyBranch` declaration order).
///
/// Note: `wu` (午) and stem `wu` (戊) share the same pinyin transcription but
/// always live under distinct namespaces (`earthly_branch.wu` vs `heavenly_stem.wu`).
pub const BRANCH_SLUGS: [&str; 12] = [
    "zi", "chou", "yin", "mao", "chen", "si", "wu", "wei", "shen", "you", "xu", "hai",
];

pub const BRANCH_KEYS: [&str; 12] = [
    "earthly_branch.zi",
    "earthly_branch.chou",
    "earthly_branch.yin",
    "earthly_branch.mao",
    "earthly_branch.chen",
    "earthly_branch.si",
    "earthly_branch.wu",
    "earthly_branch.wei",
    "earthly_branch.shen",
    "earthly_branch.you",
    "earthly_branch.xu",
    "earthly_branch.hai",
];

/// Ten Gods ordered by `(relative_element, same_polarity)`.
pub const TEN_GOD_SLUGS: [&str; 10] = [
    "bi_jian",
    "jie_cai",
    "shi_shen",
    "shang_guan",
    "pian_cai",
    "zheng_cai",
    "qi_sha",
    "zheng_guan",
    "pian_yin",
    "zheng_yin",
];

pub const TEN_GOD_KEYS: [&str; 10] = [
    "ten_god.bi_jian",
    "ten_god.jie_cai",
    "ten_god.shi_shen",
    "ten_god.shang_guan",
    "ten_god.pian_cai",
    "ten_god.zheng_cai",
    "ten_god.qi_sha",
    "ten_god.zheng_guan",
    "ten_god.pian_yin",
    "ten_god.zheng_yin",
];

/// Day Master placeholder key shown in the day-pillar ten-god slot.
pub const TEN_GOD_DAY_MASTER: &str = "ten_god.ri_yuan";

/// Twelve Life Stages (`LifeStage` declaration order).
pub const LIFE_STAGE_SLUGS: [&str; 12] = [
    "chang_sheng",
    "mu_yu",
    "guan_dai",
    "lin_guan",
    "di_wang",
    "shuai",
    "bing",
    "si",
    "mu",
    "jue",
    "tai",
    "yang",
];

pub const LIFE_STAGE_KEYS: [&str; 12] = [
    "life_stage.chang_sheng",
    "life_stage.mu_yu",
    "life_stage.guan_dai",
    "life_stage.lin_guan",
    "life_stage.di_wang",
    "life_stage.shuai",
    "life_stage.bing",
    "life_stage.si",
    "life_stage.mu",
    "life_stage.jue",
    "life_stage.tai",
    "life_stage.yang",
];

/// Twelve canonical Symbolic Stars (`ShenSha` declaration order).
pub const SHEN_SHA_SLUGS: [&str; 12] = [
    "tian_yi_gui_ren",
    "wen_chang",
    "lu_shen",
    "yang_ren",
    "jin_yu",
    "tao_hua",
    "yi_ma",
    "hua_gai",
    "jiang_xing",
    "jie_sha",
    "wang_shen",
    "kong_wang",
];

pub const SHEN_SHA_KEYS: [&str; 12] = [
    "shen_sha.tian_yi_gui_ren",
    "shen_sha.wen_chang",
    "shen_sha.lu_shen",
    "shen_sha.yang_ren",
    "shen_sha.jin_yu",
    "shen_sha.tao_hua",
    "shen_sha.yi_ma",
    "shen_sha.hua_gai",
    "shen_sha.jiang_xing",
    "shen_sha.jie_sha",
    "shen_sha.wang_shen",
    "shen_sha.kong_wang",
];

/// Twelve month-boundary solar terms (十二节), starting from Lichun (立春).
pub const SOLAR_TERM_SLUGS: [&str; 12] = [
    "li_chun",
    "jing_zhe",
    "qing_ming",
    "li_xia",
    "mang_zhong",
    "xiao_shu",
    "li_qiu",
    "bai_lu",
    "han_lu",
    "li_dong",
    "da_xue",
    "xiao_han",
];

pub const SOLAR_TERM_KEYS: [&str; 12] = [
    "solar_term.li_chun",
    "solar_term.jing_zhe",
    "solar_term.qing_ming",
    "solar_term.li_xia",
    "solar_term.mang_zhong",
    "solar_term.xiao_shu",
    "solar_term.li_qiu",
    "solar_term.bai_lu",
    "solar_term.han_lu",
    "solar_term.li_dong",
    "solar_term.da_xue",
    "solar_term.xiao_han",
];

/// Warning key when birth hour is unknown in a day-context lookup.
pub const WARNING_HOUR_UNKNOWN_DAY_CONTEXT: &str = "warning.hour_unknown.day_context";
/// Warning key when birth hour is unknown in a full chart snapshot.
pub const WARNING_HOUR_UNKNOWN_CHART: &str = "warning.hour_unknown.chart";

/// Warning key emitted when a timestamp falls within ±2 hours of a month-boundary solar term.
pub fn warning_solar_term_boundary(term_slug: &str) -> String {
    format!("warning.solar_term_boundary.{term_slug}")
}

/// Structural relation evidence keys (neutral structural notes, never fortune verdicts).
pub const EVIDENCE_BRANCH_COMBINE: &str = "evidence.branch.combine";
pub const EVIDENCE_BRANCH_RELATION: &str = "evidence.branch.relation";
pub const EVIDENCE_BRANCH_TRIPLE: &str = "evidence.branch.triple";
pub const EVIDENCE_BRANCH_PUNISHMENT: &str = "evidence.branch.punishment";
pub const EVIDENCE_STEM_COMBINE: &str = "evidence.stem.combine";
pub const EVIDENCE_STEM_RELATION: &str = "evidence.stem.relation";
pub const EVIDENCE_BRANCH_PARTIAL: &str = "evidence.branch.partial";
pub const EVIDENCE_BRANCH_HIDDEN: &str = "evidence.branch.hidden";

/// Builds a canonical pillar key such as `pillar.jia_zi`.
pub fn pillar_key(stem_slug: &str, branch_slug: &str) -> String {
    format!("pillar.{stem_slug}_{branch_slug}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_match_their_slugs() {
        for (slug, key) in STEM_SLUGS.iter().zip(STEM_KEYS.iter()) {
            assert_eq!(*key, format!("heavenly_stem.{slug}"));
        }
        for (slug, key) in BRANCH_SLUGS.iter().zip(BRANCH_KEYS.iter()) {
            assert_eq!(*key, format!("earthly_branch.{slug}"));
        }
        for (slug, key) in TEN_GOD_SLUGS.iter().zip(TEN_GOD_KEYS.iter()) {
            assert_eq!(*key, format!("ten_god.{slug}"));
        }
        for (slug, key) in LIFE_STAGE_SLUGS.iter().zip(LIFE_STAGE_KEYS.iter()) {
            assert_eq!(*key, format!("life_stage.{slug}"));
        }
        for (slug, key) in SHEN_SHA_SLUGS.iter().zip(SHEN_SHA_KEYS.iter()) {
            assert_eq!(*key, format!("shen_sha.{slug}"));
        }
        for (slug, key) in SOLAR_TERM_SLUGS.iter().zip(SOLAR_TERM_KEYS.iter()) {
            assert_eq!(*key, format!("solar_term.{slug}"));
        }
    }

    #[test]
    fn all_keys_are_ascii() {
        let all = STEM_KEYS
            .iter()
            .chain(BRANCH_KEYS.iter())
            .chain(TEN_GOD_KEYS.iter())
            .chain(LIFE_STAGE_KEYS.iter())
            .chain(SHEN_SHA_KEYS.iter())
            .chain(SOLAR_TERM_KEYS.iter())
            .copied()
            .chain([
                TEN_GOD_DAY_MASTER,
                WARNING_HOUR_UNKNOWN_DAY_CONTEXT,
                WARNING_HOUR_UNKNOWN_CHART,
                EVIDENCE_BRANCH_COMBINE,
                EVIDENCE_BRANCH_RELATION,
                EVIDENCE_BRANCH_TRIPLE,
                EVIDENCE_BRANCH_PUNISHMENT,
                EVIDENCE_STEM_COMBINE,
                EVIDENCE_STEM_RELATION,
                EVIDENCE_BRANCH_PARTIAL,
                EVIDENCE_BRANCH_HIDDEN,
            ]);
        for key in all {
            assert!(key.is_ascii(), "non-ASCII key: {key}");
        }
    }
}
