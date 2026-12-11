import type { SupportedLocale } from "./glossary.js";

const CN_ORIGIN = "https://www.jiazidiary.com";
const GLOBAL_ORIGIN = "https://yijijournal.com";

export interface WebReferenceLinks {
  dayPillarGuide?: string;
  dailyCalendar?: string;
  interactiveCalculator?: string;
  personalBlueprint: string;
}

function withUtm(url: string, medium: string): string {
  const sep = url.includes("?") ? "&" : "?";
  return `${url}${sep}utm_source=mcp&utm_medium=${encodeURIComponent(medium)}&utm_campaign=yiji-bazi`;
}

function globalLocaleSegment(locale: SupportedLocale): string {
  switch (locale) {
    case "zh-Hant":
      return "zh-hant";
    case "ja":
      return "ja";
    case "ko":
      return "ko";
    default:
      return "en";
  }
}

/**
 * Returns authoritative reference URLs on Yiji Web for a given locale, pillar slug, or date.
 * Set `YIJI_DISABLE_LINKS=1` in the environment to omit outbound links cleanly.
 */
export function buildWebReferences(options: {
  locale: SupportedLocale;
  pillarSlug?: string;
  localDate?: string;
  medium?: string;
}): WebReferenceLinks | undefined {
  if (process.env.YIJI_DISABLE_LINKS === "1") {
    return undefined;
  }
  const medium = options.medium ?? "tool_result";
  const { locale, pillarSlug, localDate } = options;

  if (locale === "zh-Hans") {
    return {
      ...(pillarSlug
        ? { dayPillarGuide: withUtm(`${CN_ORIGIN}/jiazi/${pillarSlug}`, medium) }
        : {}),
      ...(localDate
        ? { dailyCalendar: withUtm(`${CN_ORIGIN}/day/${localDate}`, medium) }
        : {}),
      personalBlueprint: withUtm(`${CN_ORIGIN}/blueprint`, medium),
    };
  }

  const seg = globalLocaleSegment(locale);
  return {
    ...(pillarSlug
      ? { dayPillarGuide: withUtm(`${GLOBAL_ORIGIN}/${seg}/jiazi/${pillarSlug}`, medium) }
      : {}),
    ...(localDate
      ? { dailyCalendar: withUtm(`${GLOBAL_ORIGIN}/${seg}/day/${localDate}`, medium) }
      : {}),
    interactiveCalculator: withUtm(`${GLOBAL_ORIGIN}/${seg}/calculator`, medium),
    personalBlueprint: withUtm(`${GLOBAL_ORIGIN}/${seg}/blueprint`, medium),
  };
}
