import { createRequire } from "node:module";

export type SupportedLocale = "zh-Hans" | "zh-Hant" | "en" | "ja" | "ko";

export const SUPPORTED_LOCALES: readonly SupportedLocale[] = [
  "zh-Hans",
  "zh-Hant",
  "en",
  "ja",
  "ko",
] as const;

type GlossaryMap = Record<SupportedLocale, Record<string, string>>;

const require = createRequire(import.meta.url);
const GLOSSARY: GlossaryMap = require("./glossary-data.json");

const STEM_GLYPHS: Record<string, string> = {
  Jia: "甲",
  Yi: "乙",
  Bing: "丙",
  Ding: "丁",
  Wu: "戊",
  Ji: "己",
  Geng: "庚",
  Xin: "辛",
  Ren: "壬",
  Gui: "癸",
};

const BRANCH_GLYPHS: Record<string, string> = {
  Zi: "子",
  Chou: "丑",
  Yin: "寅",
  Mao: "卯",
  Chen: "辰",
  Si: "巳",
  Wu: "午",
  Wei: "未",
  Shen: "申",
  You: "酉",
  Xu: "戌",
  Hai: "亥",
};

const RELATION_KIND_LABELS: Record<SupportedLocale, Record<string, string>> = {
  "zh-Hans": {
    combine: "地支六合",
    clash: "地支六冲",
    harm: "地支六害",
    break: "地支相破",
    punishment: "地支相刑",
    "self-punishment": "地支自刑",
    "three-harmony": "地支三合局",
    "three-meeting": "地支三会方",
    "three-punishment": "地支三刑",
    "half-combine": "地支半合（带旺神）",
    "half-combine-void": "地支拱合（缺旺神）",
    "half-meeting": "地支半会（带旺神）",
    "half-meeting-void": "地支拱会（缺旺神）",
    "hidden-combine": "地支暗合（本气）",
    "hidden-combine-weak": "地支暗合（中余气）",
    "stem-combine": "天干五合",
    "stem-clash": "天干相冲",
    "stem-contended-combine": "天干争合",
  },
  "zh-Hant": {
    combine: "地支六合",
    clash: "地支六沖",
    harm: "地支六害",
    break: "地支相破",
    punishment: "地支相刑",
    "self-punishment": "地支自刑",
    "three-harmony": "地支三合局",
    "three-meeting": "地支三會方",
    "three-punishment": "地支三刑",
    "half-combine": "地支半合（帶旺神）",
    "half-combine-void": "地支拱合（缺旺神）",
    "half-meeting": "地支半會（帶旺神）",
    "half-meeting-void": "地支拱會（缺旺神）",
    "hidden-combine": "地支暗合（本氣）",
    "hidden-combine-weak": "地支暗合（中餘氣）",
    "stem-combine": "天干五合",
    "stem-clash": "天干相沖",
    "stem-contended-combine": "天干爭合",
  },
  en: {
    combine: "Branch Six-Combine",
    clash: "Branch Clash",
    harm: "Branch Harm",
    break: "Branch Break",
    punishment: "Branch Punishment",
    "self-punishment": "Branch Self-Punishment",
    "three-harmony": "Three Harmony Frame",
    "three-meeting": "Seasonal Three-Meeting",
    "three-punishment": "Full Three-Punishment",
    "half-combine": "Half-Combine (With Cardinal Branch)",
    "half-combine-void": "Arching Half-Combine (Missing Cardinal)",
    "half-meeting": "Half-Meeting (With Cardinal Branch)",
    "half-meeting-void": "Arching Half-Meeting (Missing Cardinal)",
    "hidden-combine": "Hidden Stem Combine (Principal)",
    "hidden-combine-weak": "Hidden Stem Combine (Secondary)",
    "stem-combine": "Stem Five-Combine",
    "stem-clash": "Stem Clash",
    "stem-contended-combine": "Stem Contended Combine",
  },
  ja: {
    combine: "地支六合",
    clash: "地支六衝",
    harm: "地支六害",
    break: "地支相破",
    punishment: "地支相刑",
    "self-punishment": "地支自刑",
    "three-harmony": "三合局",
    "three-meeting": "三会方",
    "three-punishment": "三刑",
    "half-combine": "半合（旺神あり）",
    "half-combine-void": "拱合（旺神なし）",
    "half-meeting": "半会（旺神あり）",
    "half-meeting-void": "拱会（旺神なし）",
    "hidden-combine": "暗合（本気）",
    "hidden-combine-weak": "暗合（中・余気）",
    "stem-combine": "干合",
    "stem-clash": "天干相剋・衝",
    "stem-contended-combine": "干合の争合",
  },
  ko: {
    combine: "지지 육합",
    clash: "지지 육충",
    harm: "지지 육해",
    break: "지지 상파",
    punishment: "지지 상형",
    "self-punishment": "지지 자형",
    "three-harmony": "삼합국",
    "three-meeting": "방합(삼회)",
    "three-punishment": "삼형",
    "half-combine": "반합(왕지 포함)",
    "half-combine-void": "공합(왕지 부재)",
    "half-meeting": "반회(왕지 포함)",
    "half-meeting-void": "공회(왕지 부재)",
    "hidden-combine": "암합(본기)",
    "hidden-combine-weak": "암합(중·여기)",
    "stem-combine": "천간 합",
    "stem-clash": "천간 충",
    "stem-contended-combine": "천간 쟁합",
  },
};

const PALACE_LABELS: Record<SupportedLocale, Record<string, string>> = {
  "zh-Hans": {
    kan: "坎宫（正北）",
    kun: "坤宫（西南）",
    zhen: "震宫（正东）",
    xun: "巽宫（东南）",
    qian: "乾宫（西北）",
    dui: "兑宫（正西）",
    gen: "艮宫（东北）",
    li: "离宫（正南）",
  },
  "zh-Hant": {
    kan: "坎宮（正北）",
    kun: "坤宮（西南）",
    zhen: "震宮（正東）",
    xun: "巽宮（東南）",
    qian: "乾宮（西北）",
    dui: "兌宮（正西）",
    gen: "艮宮（東北）",
    li: "離宮（正南）",
  },
  en: {
    kan: "Kan (North)",
    kun: "Kun (Southwest)",
    zhen: "Zhen (East)",
    xun: "Xun (Southeast)",
    qian: "Qian (Northwest)",
    dui: "Dui (West)",
    gen: "Gen (Northeast)",
    li: "Li (South)",
  },
  ja: {
    kan: "坎宮（北）",
    kun: "坤宮（南西）",
    zhen: "震宮（東）",
    xun: "巽宮（南東）",
    qian: "乾宮（北西）",
    dui: "兌宮（西）",
    gen: "艮宮（北東）",
    li: "離宮（南）",
  },
  ko: {
    kan: "감궁 (북)",
    kun: "곤궁 (남서)",
    zhen: "진궁 (동)",
    xun: "손궁 (남동)",
    qian: "건궁 (북서)",
    dui: "태궁 (서)",
    gen: "간궁 (북동)",
    li: "리궁 (남)",
  },
};

export function normalizeLocale(raw?: string): SupportedLocale {
  if (!raw) return "en";
  const lower = raw.trim().toLowerCase();
  if (lower === "zh" || lower === "zh-cn" || lower === "zh-hans" || lower === "zh-sg") {
    return "zh-Hans";
  }
  if (lower === "zh-tw" || lower === "zh-hk" || lower === "zh-hant" || lower === "zh-mo") {
    return "zh-Hant";
  }
  if (lower.startsWith("ja")) return "ja";
  if (lower.startsWith("ko")) return "ko";
  return "en";
}

export function getGlossary(locale: SupportedLocale): Readonly<Record<string, string>> {
  return GLOSSARY[locale];
}

export function localizeTerm(key: string, locale: SupportedLocale): string {
  return GLOSSARY[locale][key] ?? GLOSSARY.en[key] ?? key;
}

export function stemGlyph(stem: string): string {
  return STEM_GLYPHS[stem] ?? stem;
}

export function branchGlyph(branch: string): string {
  return BRANCH_GLYPHS[branch] ?? branch;
}

export function pillarGlyph(pillar: { stem: string; branch: string }): string {
  return `${stemGlyph(pillar.stem)}${branchGlyph(pillar.branch)}`;
}

export function pillarSlug(pillar: { stem: string; branch: string }): string {
  return `${pillar.stem.toLowerCase()}-${pillar.branch.toLowerCase()}`;
}

export function formatPillar(
  pillar: { stem: string; branch: string },
  locale: SupportedLocale,
): string {
  const glyph = pillarGlyph(pillar);
  if (locale === "zh-Hans" || locale === "zh-Hant" || locale === "ja") {
    return glyph;
  }
  const stemLabel = localizeTerm(`heavenly_stem.${pillar.stem.toLowerCase()}`, locale);
  const branchLabel = localizeTerm(`earthly_branch.${pillar.branch.toLowerCase()}`, locale);
  return `${stemLabel}-${branchLabel} (${glyph})`;
}

export function localizeRelationKind(kind: string, locale: SupportedLocale): string {
  return RELATION_KIND_LABELS[locale][kind] ?? RELATION_KIND_LABELS.en[kind] ?? kind;
}

export function localizePalace(slug: string, locale: SupportedLocale): string {
  return PALACE_LABELS[locale][slug] ?? slug;
}
