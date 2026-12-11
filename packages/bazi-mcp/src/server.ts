import { McpServer, ResourceTemplate } from "@modelcontextprotocol/sdk/server/mcp.js";
import { z } from "zod";
import {
  buildRelations,
  calculateBaziChart,
  calculateDayContext,
  calculateDayFlyingStars,
  calculateDayStars,
  convertLunarToSolar,
  getEngineVersion,
  parsePillar,
  resolveTrueSolarTime,
  searchGanzhiDates,
} from "./engine.js";
import {
  formatBaziChartResult,
  formatDailyGanzhiResult,
  formatDayStarsResult,
  formatLunarToSolarResult,
  formatRelationsResult,
  formatReverseSearchResult,
  formatTrueSolarResult,
} from "./formatter.js";
import { getGlossary, normalizeLocale, SUPPORTED_LOCALES } from "./glossary.js";

const LocaleSchema = z
  .string()
  .optional()
  .describe("Output locale: zh-Hans, zh-Hant, en (default), ja, or ko");

const DayBoundarySchema = z
  .enum(["midnight", "zi-start"])
  .default("midnight")
  .describe("Day-pillar boundary rule: 'midnight' (00:00) or 'zi-start' (23:00)");

const HourPrecisionSchema = z
  .enum(["minute", "branch"])
  .default("minute")
  .describe("'minute' for exact clock readings, 'branch' for traditional 2-hour branch slots");

function pad2(v: string): string {
  return v.padStart(2, "0");
}

/**
 * Normalizes lenient LLM date/time inputs such as "1995-08-15 7:30", "1995/8/15T07:30",
 * or date-only "1995-08-15" into canonical "YYYY-MM-DDTHH:MM:SS". Invalid shapes pass
 * through untouched so the Rust kernel emits a deterministic INVALID_DATE_TIME error.
 */
export function normalizeLocalDatetime(raw: string): string {
  const trimmed = raw.trim();
  const full = trimmed.match(
    /^(\d{4})[-/](\d{1,2})[-/](\d{1,2})[T\s](\d{1,2}):(\d{1,2})(?::(\d{1,2}))?$/,
  );
  if (full) {
    const [, y, m, d, hh, mm, ss = "00"] = full;
    return `${y}-${pad2(m)}-${pad2(d)}T${pad2(hh)}:${pad2(mm)}:${pad2(ss)}`;
  }
  const dateOnly = trimmed.match(/^(\d{4})[-/](\d{1,2})[-/](\d{1,2})$/);
  if (dateOnly) {
    const [, y, m, d] = dateOnly;
    return `${y}-${pad2(m)}-${pad2(d)}T12:00:00`;
  }
  return trimmed;
}

export function normalizeLocalDate(raw: string): string {
  const trimmed = raw.trim();
  const match = trimmed.match(/^(\d{4})[-/](\d{1,2})[-/](\d{1,2})$/);
  if (match) {
    const [, y, m, d] = match;
    return `${y}-${pad2(m)}-${pad2(d)}`;
  }
  return trimmed;
}

export function normalizeLocalTime(raw: string): string {
  const trimmed = raw.trim();
  const match = trimmed.match(/^(\d{1,2}):(\d{1,2})(?::(\d{1,2}))?$/);
  if (match) {
    const [, hh, mm, ss = "00"] = match;
    return `${pad2(hh)}:${pad2(mm)}:${pad2(ss)}`;
  }
  return trimmed;
}

export function createBaziMcpServer(): McpServer {
  const server = new McpServer(
    {
      name: "yiji-bazi-mcp",
      version: getEngineVersion(),
    },
    {
      instructions:
        "Deterministic Chinese Sexagenary (Ganzhi) calendar & BaZi (Four Pillars) calculation engine by Yiji Journal. All outputs are structural astronomical coordinates — never fortune-telling verdicts. Always pass exact user-supplied local datetime, IANA timezone, and longitude (when known) for True Solar Time accuracy.",
    },
  );

  // 1. Complete BaZi Chart
  server.registerTool(
    "bazi_chart",
    {
      title: "Calculate Full BaZi Chart",
      description:
        "Cast a deterministic BaZi (Four Pillars) chart with optional global True Solar Time v2 correction, Ten Gods, hidden stems, surface Five Elements tally, 120-year Major Luck timeline, 10-year transits, stem/branch relation graph, Twelve Life Stages, 12 canonical Symbolic Stars (Shen Sha), and Void Branches (Kong Wang).",
      inputSchema: {
        localDatetime: z
          .string()
          .describe("Birth local date-time in ISO format YYYY-MM-DDTHH:MM:SS"),
        sex: z.enum(["male", "female"]).describe("Sex for forward/reverse Major Luck direction"),
        ianaTimezone: z
          .string()
          .default("Asia/Shanghai")
          .describe("IANA time zone identifier, e.g. 'Asia/Shanghai', 'America/New_York'"),
        longitude: z
          .number()
          .min(-180)
          .max(180)
          .optional()
          .describe("Optional birthplace longitude (-180..180) to enable True Solar Time v2"),
        timeBasis: z
          .enum(["trueSolar", "legal"])
          .default("trueSolar")
          .describe("When longitude is provided, cast using True Solar Time or legal civil clock"),
        hourKnown: z
          .boolean()
          .default(true)
          .describe("Set false if birth hour is unknown (omits hour pillar)"),
        dayBoundary: DayBoundarySchema,
        hourPrecision: HourPrecisionSchema,
        atLocalDatetime: z
          .string()
          .optional()
          .describe(
            "Optional observation timestamp YYYY-MM-DDTHH:MM:SS for active Major Luck & transits",
          ),
        locale: LocaleSchema,
      },
    },
    async (args) => {
      const locale = normalizeLocale(args.locale);
      const report = calculateBaziChart({
        birth: {
          localDatetime: normalizeLocalDatetime(args.localDatetime),
          ianaTimezone: args.ianaTimezone,
          hourKnown: args.hourKnown,
          dayBoundary: args.dayBoundary,
          hourPrecision: args.hourPrecision,
        },
        sex: args.sex,
        longitude: args.longitude,
        timeBasis: args.timeBasis,
        ...(args.atLocalDatetime
          ? {
              at: {
                localDatetime: normalizeLocalDatetime(args.atLocalDatetime),
                ianaTimezone: args.ianaTimezone,
                hourKnown: true,
                dayBoundary: args.dayBoundary,
                hourPrecision: "minute" as const,
              },
            }
          : {}),
      });
      const formatted = formatBaziChartResult(report, locale);
      return {
        content: [
          { type: "text", text: formatted.markdown },
          { type: "text", text: JSON.stringify(formatted.payload, null, 2) },
        ],
      };
    },
  );

  // 2. Global True Solar Time v2 Resolution
  server.registerTool(
    "true_solar_time",
    {
      title: "Resolve Global True Solar Time",
      description:
        "Compare legal civil clock pillars against True Solar Time (Equation of Time + longitudinal offset + single-pass historical DST & pre-1900 LMT correction) for any IANA time zone and longitude worldwide.",
      inputSchema: {
        localDatetime: z.string().describe("Local date-time YYYY-MM-DDTHH:MM:SS"),
        longitude: z.number().min(-180).max(180).describe("Longitude in degrees (-180..180)"),
        ianaTimezone: z.string().default("Asia/Shanghai").describe("IANA time zone identifier"),
        dayBoundary: DayBoundarySchema,
        hourPrecision: HourPrecisionSchema,
        locale: LocaleSchema,
      },
    },
    async (args) => {
      const locale = normalizeLocale(args.locale);
      const resolution = resolveTrueSolarTime(
        {
          localDatetime: normalizeLocalDatetime(args.localDatetime),
          ianaTimezone: args.ianaTimezone,
          hourKnown: true,
          dayBoundary: args.dayBoundary,
          hourPrecision: args.hourPrecision,
        },
        args.longitude,
      );
      const formatted = formatTrueSolarResult(
        resolution,
        args.longitude,
        args.ianaTimezone,
        locale,
      );
      return {
        content: [
          { type: "text", text: formatted.markdown },
          { type: "text", text: JSON.stringify(formatted.payload, null, 2) },
        ],
      };
    },
  );

  // 3. Daily Ganzhi + Nine Flying Stars
  server.registerTool(
    "daily_ganzhi",
    {
      title: "Daily Ganzhi Almanac & Flying Stars",
      description:
        "Compute the Sexagenary (Ganzhi) pillars, Chinese lunar date, solar-term boundary warnings, daily Nine Flying Stars (日家紫白九宫), and Three-Harmony Daily Sha palace for any Gregorian date.",
      inputSchema: {
        localDate: z.string().describe("Gregorian date YYYY-MM-DD"),
        localTime: z.string().default("12:00:00").describe("Optional local time HH:MM:SS"),
        ianaTimezone: z.string().default("Asia/Shanghai").describe("IANA time zone"),
        dayBoundary: DayBoundarySchema,
        locale: LocaleSchema,
      },
    },
    async (args) => {
      const locale = normalizeLocale(args.locale);
      const localDate = normalizeLocalDate(args.localDate);
      const localTime = normalizeLocalTime(args.localTime);
      const dayContext = calculateDayContext({
        localDatetime: `${localDate}T${localTime}`,
        ianaTimezone: args.ianaTimezone,
        hourKnown: true,
        dayBoundary: args.dayBoundary,
        hourPrecision: "minute",
      });
      const flyingStars = calculateDayFlyingStars(localDate);
      const formatted = formatDailyGanzhiResult(dayContext, flyingStars, locale);
      return {
        content: [
          { type: "text", text: formatted.markdown },
          { type: "text", text: JSON.stringify(formatted.payload, null, 2) },
        ],
      };
    },
  );

  // 4. Personal Daily Life Stage & Symbolic Stars
  server.registerTool(
    "daily_personal_stars",
    {
      title: "Personal Daily Life Stage & Symbolic Stars",
      description:
        "Evaluate how a target date's Earthly Branch activates the Twelve Life Stages (长生十二宫) and 12 canonical Symbolic Stars (神煞) relative to a person's natal birth pillars.",
      inputSchema: {
        birthLocalDatetime: z.string().describe("Natal birth timestamp YYYY-MM-DDTHH:MM:SS"),
        targetLocalDate: z.string().describe("Target Gregorian date YYYY-MM-DD"),
        ianaTimezone: z.string().default("Asia/Shanghai").describe("IANA time zone"),
        dayBoundary: DayBoundarySchema,
        locale: LocaleSchema,
      },
    },
    async (args) => {
      const locale = normalizeLocale(args.locale);
      const stars = calculateDayStars(
        {
          localDatetime: normalizeLocalDatetime(args.birthLocalDatetime),
          ianaTimezone: args.ianaTimezone,
          hourKnown: true,
          dayBoundary: args.dayBoundary,
          hourPrecision: "minute",
        },
        {
          localDatetime: `${normalizeLocalDate(args.targetLocalDate)}T12:00:00`,
          ianaTimezone: args.ianaTimezone,
          hourKnown: true,
          dayBoundary: args.dayBoundary,
          hourPrecision: "minute",
        },
      );
      const formatted = formatDayStarsResult(stars, locale);
      return {
        content: [
          { type: "text", text: formatted.markdown },
          { type: "text", text: JSON.stringify(formatted.payload, null, 2) },
        ],
      };
    },
  );

  // 5. Chinese Lunar to Solar Date Conversion
  server.registerTool(
    "lunar_to_solar",
    {
      title: "Convert Chinese Lunar Date to Gregorian",
      description:
        "Convert a Chinese lunisolar (lunar) date — including strict leap-month validation — into its exact Gregorian date and canonical lunar display.",
      inputSchema: {
        year: z.number().int().min(1901).max(2100).describe("Chinese lunar year"),
        month: z.number().int().min(1).max(12).describe("Lunar month 1..12"),
        day: z.number().int().min(1).max(30).describe("Lunar day 1..30"),
        isLeapMonth: z.boolean().default(false).describe("True if the lunar month is a leap month"),
        locale: LocaleSchema,
      },
    },
    async (args) => {
      const locale = normalizeLocale(args.locale);
      const out = convertLunarToSolar({
        year: args.year,
        month: args.month,
        day: args.day,
        isLeapMonth: args.isLeapMonth,
      });
      const formatted = formatLunarToSolarResult(out, locale);
      return {
        content: [
          { type: "text", text: formatted.markdown },
          { type: "text", text: JSON.stringify(formatted.payload, null, 2) },
        ],
      };
    },
  );

  // 6. Reverse Ganzhi Search
  server.registerTool(
    "ganzhi_to_solar_dates",
    {
      title: "Reverse Search Gregorian Dates from Four Pillars",
      description:
        "Given four Ganzhi pillars (accepts Hanzi like '甲子' or slugs like 'jia-zi'), find every matching Gregorian date and two-hour window in a year range, re-verified by the forward astronomical engine.",
      inputSchema: {
        yearPillar: z.string().describe("Year pillar, e.g. '戊辰' or 'wu-chen'"),
        monthPillar: z.string().describe("Month pillar, e.g. '己未' or 'ji-wei'"),
        dayPillar: z.string().describe("Day pillar, e.g. '辛未' or 'xin-wei'"),
        hourPillar: z.string().describe("Hour pillar, e.g. '甲午' or 'jia-wu'"),
        minYear: z.number().int().default(1900).describe("Inclusive minimum Gregorian year"),
        maxYear: z.number().int().default(2100).describe("Inclusive maximum Gregorian year"),
        ianaTimezone: z.string().default("Asia/Shanghai").describe("IANA time zone"),
        dayBoundary: DayBoundarySchema,
        limit: z.number().int().min(1).max(60).default(12).describe("Max candidates to return"),
        locale: LocaleSchema,
      },
    },
    async (args) => {
      const locale = normalizeLocale(args.locale);
      const res = searchGanzhiDates({
        year: args.yearPillar,
        month: args.monthPillar,
        day: args.dayPillar,
        hour: args.hourPillar,
        minYear: args.minYear,
        maxYear: args.maxYear,
        ianaTimezone: args.ianaTimezone,
        dayBoundary: args.dayBoundary,
        limit: args.limit,
      });
      const formatted = formatReverseSearchResult(res.candidates, locale);
      return {
        content: [
          { type: "text", text: formatted.markdown },
          { type: "text", text: JSON.stringify(formatted.payload, null, 2) },
        ],
      };
    },
  );

  // 7. Stem & Branch Relation Graph
  server.registerTool(
    "bazi_relations",
    {
      title: "Analyze Stem & Branch Relations",
      description:
        "Compute the complete deterministic stem and branch relation graph (combines, clashes, harms, breaks, punishments, three harmonies/meetings, half-combines, hidden combines, contended combines) across any sequence of pillars.",
      inputSchema: {
        pillars: z
          .array(z.string())
          .min(2)
          .max(12)
          .describe("List of pillars such as ['甲子', '丙午', '庚寅', '壬亥'] or ['jia-zi', ...]"),
        locale: LocaleSchema,
      },
    },
    async (args) => {
      const locale = normalizeLocale(args.locale);
      const parsed = args.pillars.map((p) => parsePillar(p));
      const graph = buildRelations(parsed);
      const formatted = formatRelationsResult(parsed, graph, locale);
      return {
        content: [
          { type: "text", text: formatted.markdown },
          { type: "text", text: JSON.stringify(formatted.payload, null, 2) },
        ],
      };
    },
  );

  // Prompt: Neutral structural self-reflection guidance
  server.registerPrompt(
    "analyze_bazi_structure",
    {
      title: "Structured BaZi Self-Reflection Guide",
      description:
        "Instructs the model to call bazi_chart first and provide a grounded, non-predictive structural summary using exact computed facts.",
      argsSchema: {
        localDatetime: z.string().describe("Birth date-time YYYY-MM-DDTHH:MM:SS"),
        sex: z.enum(["male", "female"]).describe("Sex for luck cycle direction"),
        locationNote: z
          .string()
          .optional()
          .describe("Birth city or longitude note if True Solar Time should be applied"),
        locale: LocaleSchema,
      },
    },
    ({ localDatetime, sex, locationNote, locale }) => {
      const norm = normalizeLocale(locale);
      return {
        messages: [
          {
            role: "user",
            content: {
              type: "text",
              text: [
                `Please call the \`bazi_chart\` tool first with localDatetime="${localDatetime}", sex="${sex}", locale="${norm}"${locationNote ? ` (location context: ${locationNote})` : ""}.`,
                "After receiving the deterministic chart JSON:",
                "1. Never recalculate pillars by hand — cite only the exact pillars, Ten Gods, hidden stems, Major Luck cycles, Life Stages, Symbolic Stars, and relation edges returned by the engine.",
                "2. Keep the framing grounded, cultural, and reflective — avoid deterministic fortune-telling verdicts, medical/legal/financial claims, or fatalistic language.",
                "3. If a True Solar Time boundary shift or solar-term boundary warning is flagged, explicitly explain it to the user.",
              ].join("\n"),
            },
          },
        ],
      };
    },
  );

  // Resource: Public 5-locale terminology glossary
  server.registerResource(
    "public-glossary",
    new ResourceTemplate("yiji://glossary/{locale}", {
      list: async () => ({
        resources: SUPPORTED_LOCALES.map((loc) => ({
          uri: `yiji://glossary/${loc}`,
          name: `Yiji Public BaZi Glossary (${loc})`,
          description: `Deterministic BaZi & Ganzhi terminology mapping for ${loc}`,
          mimeType: "application/json",
        })),
      }),
    }),
    {
      title: "Public BaZi Terminology Glossary",
      description:
        "Locale-neutral key → localized display mapping across zh-Hans, zh-Hant, en, ja, and ko.",
      mimeType: "application/json",
    },
    async (uri, variables) => {
      const locParam = Array.isArray(variables.locale) ? variables.locale[0] : variables.locale;
      const locale = normalizeLocale(locParam);
      return {
        contents: [
          {
            uri: uri.href,
            mimeType: "application/json",
            text: JSON.stringify({ locale, terms: getGlossary(locale) }, null, 2),
          },
        ],
      };
    },
  );

  return server;
}
