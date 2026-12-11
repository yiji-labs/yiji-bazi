import { createRequire } from "node:module";

const require = createRequire(import.meta.url);

interface WasmExports {
  engine_version(): string;
  calculate_bazi_chart_json(inputJson: string): string;
  resolve_true_solar_json(inputJson: string): string;
  calculate_day_context_json(inputJson: string): string;
  day_flying_stars_json(localDate: string): string;
  calculate_day_stars_json(inputJson: string): string;
  lunar_to_solar_json(inputJson: string): string;
  ganzhi_candidates_json(inputJson: string): string;
  build_relations_json(inputJson: string): string;
  parse_pillar_json(raw: string): string;
}

const wasm: WasmExports = require("../wasm/yiji_bazi_wasm.js");

export type HeavenlyStem =
  | "Jia"
  | "Yi"
  | "Bing"
  | "Ding"
  | "Wu"
  | "Ji"
  | "Geng"
  | "Xin"
  | "Ren"
  | "Gui";

export type EarthlyBranch =
  | "Zi"
  | "Chou"
  | "Yin"
  | "Mao"
  | "Chen"
  | "Si"
  | "Wu"
  | "Wei"
  | "Shen"
  | "You"
  | "Xu"
  | "Hai";

export type FiveElement = "wood" | "fire" | "earth" | "metal" | "water";

export interface Pillar {
  stem: HeavenlyStem;
  branch: EarthlyBranch;
}

export interface DayContextInput {
  localDatetime: string;
  ianaTimezone: string;
  hourKnown: boolean;
  dayBoundary: "midnight" | "zi-start";
  hourPrecision?: "minute" | "branch";
}

export interface BaziChartInput {
  birth: DayContextInput;
  sex: "male" | "female";
  at?: DayContextInput;
  longitude?: number;
  timeBasis?: "trueSolar" | "legal";
}

export interface BirthTimeCandidate {
  effectiveLocalDatetime: string;
  localDate: string;
  offsetMinutes: number;
  yearPillar: Pillar;
  monthPillar: Pillar;
  dayPillar: Pillar;
  hourPillar: Pillar | null;
  dayBoundaryChangesDayPillar: boolean;
}

export interface BirthTimeResolution {
  algorithmVersion: string;
  legal: BirthTimeCandidate;
  trueSolar: BirthTimeCandidate | null;
  requiresTimeBasisChoice: boolean;
}

export interface HiddenStemDetail {
  stem: HeavenlyStem;
  element: FiveElement;
  tenGod: string;
}

export interface ChartColumn {
  kind:
    | "year"
    | "month"
    | "day"
    | "hour"
    | "majorLuck"
    | "transitYear"
    | "transitMonth"
    | "transitDay";
  pillar: Pillar | null;
  source: string;
  tenGod: string | null;
  hiddenStems: HeavenlyStem[];
  hiddenDetails: HiddenStemDetail[];
  stemElement: FiveElement | null;
  branchElement: FiveElement | null;
}

export interface RelationEdge {
  kind: string;
  participants: number[];
  branches: EarthlyBranch[];
  stems: HeavenlyStem[];
  element: FiveElement | null;
  missing: EarthlyBranch | null;
  transformed: boolean | null;
  ruleId: string;
  ruleVersion: string;
  evidenceKey: string;
}

export interface RelationGraph {
  edges: RelationEdge[];
  rulePackVersion: string;
}

export interface ShenShaHit {
  star: string;
  key: string;
  anchor: "dayStem" | "yearBranch" | "dayPillar";
  anchorKey: string;
  ruleId: string;
}

export interface NatalPillarStars {
  position: "year" | "month" | "day" | "hour";
  pillar: Pillar;
  lifeStage: string;
  lifeStageKey: string;
  lifeStageRuleId: string;
  shenSha: ShenShaHit[];
}

export interface LuckStartAge {
  years: number;
  months: number;
  days: number;
}

export interface LuckStart {
  direction: "forward" | "reverse";
  solarTerm: string;
  solarTermAt: string;
  intervalSeconds: number;
  age: LuckStartAge;
  startsAt: string;
  exact: boolean;
  rule: string;
}

export interface EnrichedLuckCycle {
  sequence: number;
  startAge: LuckStartAge;
  startsAt: string;
  endsAt: string;
  pillar: Pillar;
  stemElement: FiveElement;
  branchElement: FiveElement;
  solarStartYear?: number;
}

export interface PreciseLuckCycle {
  sequence: number;
  startAge: LuckStartAge;
  startsAt: string;
  endsAt: string;
  pillar: Pillar;
}

export interface TransitYear {
  year: number;
  age: number;
  pillar: Pillar;
  stemElement: FiveElement;
  branchElement: FiveElement;
}

export interface BoundaryWarning {
  code: string;
  messageKey: string;
}

export interface BaziChartReport {
  timeBasisUsed: "trueSolar" | "legal";
  effectiveBirthDatetime: string;
  timezone: string;
  lunarDisplay: string | null;
  dayMaster: HeavenlyStem;
  dayMasterElement: FiveElement;
  dayPillarSlug: string;
  trueSolarResolution?: BirthTimeResolution;
  columns: ChartColumn[];
  surfaceElements: Record<FiveElement, number>;
  kongWang: [EarthlyBranch, EarthlyBranch] | null;
  natalStars: NatalPillarStars[];
  relationGraph: RelationGraph;
  luckStart: LuckStart;
  luckCycles: EnrichedLuckCycle[];
  activeLuckCycle: PreciseLuckCycle | null;
  transitYears: TransitYear[];
  warnings: BoundaryWarning[];
  versions: { calendar: string; rulePack: string; signature: string };
}

export interface DayContext {
  localDate: string;
  timezone: string;
  yearPillar: Pillar;
  monthPillar: Pillar;
  dayPillar: Pillar;
  hourPillar: Pillar | null;
  lunarDisplay: string | null;
  columns: ChartColumn[];
  warnings: BoundaryWarning[];
  versions: { calendar: string; rulePack: string; signature: string };
}

export interface DayFlyingStars {
  dun: "yang" | "yin";
  center: number;
  palaces: Array<{ palace: string; star: number; daySha: boolean }>;
  shaPalace: string;
}

export interface DayStars {
  localDate: string;
  dayMaster: string;
  natalDayPillar: string;
  natalYearBranch: string;
  targetBranch: string;
  lifeStage: { stage: string; key: string; ruleId: string };
  shenSha: ShenShaHit[];
  versions: { calendar: string; rulePack: string; signature: string };
}

export interface LunarDateInput {
  year: number;
  month: number;
  day: number;
  isLeapMonth?: boolean;
}

export interface SolarDateOutput {
  localDate: string;
  year: number;
  month: number;
  day: number;
  lunarDisplay: string;
}

export interface GanzhiCandidate {
  localDate: string;
  localTime: string;
  year: number;
  month: number;
  day: number;
  hourWindow: string;
  endsOnNextDay: boolean;
  lunarDisplay: string | null;
}

export class YijiEngineError extends Error {
  constructor(
    public readonly code: string,
    message: string,
  ) {
    super(`${code}: ${message}`);
    this.name = "YijiEngineError";
  }
}

function unwrap<T>(rawJson: string): T {
  const parsed = JSON.parse(rawJson) as
    | { ok: true; value: T }
    | { ok: false; error: { code: string; message: string } };
  if (!parsed.ok) {
    throw new YijiEngineError(parsed.error.code, parsed.error.message);
  }
  return parsed.value;
}

export function getEngineVersion(): string {
  return wasm.engine_version();
}

export function calculateBaziChart(input: BaziChartInput): BaziChartReport {
  return unwrap<BaziChartReport>(wasm.calculate_bazi_chart_json(JSON.stringify(input)));
}

export function resolveTrueSolarTime(
  input: DayContextInput,
  longitude: number,
  algorithmVersion: "true-solar-v2" | "true-solar-v1" = "true-solar-v2",
): BirthTimeResolution {
  return unwrap<BirthTimeResolution>(
    wasm.resolve_true_solar_json(JSON.stringify({ input, longitude, algorithmVersion })),
  );
}

export function calculateDayContext(input: DayContextInput): DayContext {
  return unwrap<DayContext>(wasm.calculate_day_context_json(JSON.stringify(input)));
}

export function calculateDayFlyingStars(localDate: string): DayFlyingStars {
  return unwrap<DayFlyingStars>(wasm.day_flying_stars_json(localDate));
}

export function calculateDayStars(birth: DayContextInput, at: DayContextInput): DayStars {
  return unwrap<DayStars>(wasm.calculate_day_stars_json(JSON.stringify({ birth, at })));
}

export function convertLunarToSolar(input: LunarDateInput): SolarDateOutput {
  return unwrap<SolarDateOutput>(wasm.lunar_to_solar_json(JSON.stringify(input)));
}

export function searchGanzhiDates(params: {
  year: string | Pillar;
  month: string | Pillar;
  day: string | Pillar;
  hour: string | Pillar;
  minYear: number;
  maxYear: number;
  ianaTimezone?: string;
  dayBoundary?: "midnight" | "zi-start";
  limit?: number;
}): { candidates: GanzhiCandidate[] } {
  const toPillar = (value: string | Pillar): Pillar =>
    typeof value === "string" ? parsePillar(value) : value;
  return unwrap<{ candidates: GanzhiCandidate[] }>(
    wasm.ganzhi_candidates_json(
      JSON.stringify({
        query: {
          year: toPillar(params.year),
          month: toPillar(params.month),
          day: toPillar(params.day),
          hour: toPillar(params.hour),
        },
        range: { min: params.minYear, max: params.maxYear },
        ianaTimezone: params.ianaTimezone ?? "Asia/Shanghai",
        dayBoundary: params.dayBoundary ?? "midnight",
        limit: params.limit ?? 12,
      }),
    ),
  );
}

export function buildRelations(pillars: Array<string | Pillar>): RelationGraph {
  return unwrap<RelationGraph>(wasm.build_relations_json(JSON.stringify({ pillars })));
}

export function parsePillar(raw: string): Pillar & { key: string; slug: string; glyph: string } {
  return unwrap<Pillar & { key: string; slug: string; glyph: string }>(
    wasm.parse_pillar_json(raw),
  );
}
