import type {
  BaziChartReport,
  BirthTimeResolution,
  DayContext,
  DayFlyingStars,
  DayStars,
  GanzhiCandidate,
  RelationGraph,
  SolarDateOutput,
} from "./engine.js";
import {
  formatPillar,
  localizePalace,
  localizeRelationKind,
  localizeTerm,
  pillarGlyph,
  pillarSlug,
  type SupportedLocale,
} from "./glossary.js";
import { buildWebReferences, type WebReferenceLinks } from "./links.js";

const COLUMN_NAMES: Record<SupportedLocale, Record<string, string>> = {
  "zh-Hans": {
    year: "年柱",
    month: "月柱",
    day: "日柱",
    hour: "时柱",
    majorLuck: "当前大运",
    transitYear: "流年",
    transitMonth: "流月",
    transitDay: "流日",
  },
  "zh-Hant": {
    year: "年柱",
    month: "月柱",
    day: "日柱",
    hour: "時柱",
    majorLuck: "當前大運",
    transitYear: "流年",
    transitMonth: "流月",
    transitDay: "流日",
  },
  en: {
    year: "Year",
    month: "Month",
    day: "Day",
    hour: "Hour",
    majorLuck: "Major Luck",
    transitYear: "Transit Year",
    transitMonth: "Transit Month",
    transitDay: "Transit Day",
  },
  ja: {
    year: "年柱",
    month: "月柱",
    day: "日柱",
    hour: "時柱",
    majorLuck: "大運",
    transitYear: "流年",
    transitMonth: "流月",
    transitDay: "流日",
  },
  ko: {
    year: "년주",
    month: "월주",
    day: "일주",
    hour: "시주",
    majorLuck: "대운",
    transitYear: "세운",
    transitMonth: "월운",
    transitDay: "일운",
  },
};

function renderReferencesFooter(refs: WebReferenceLinks | undefined, locale: SupportedLocale): string {
  if (!refs) return "";
  const lines: string[] = [];
  if (locale === "zh-Hans") {
    lines.push("", "---", "**进一步参考（易己官网）**");
    if (refs.dayPillarGuide) lines.push(`- 日柱百科详解：${refs.dayPillarGuide}`);
    if (refs.dailyCalendar) lines.push(`- 当日干支历详情：${refs.dailyCalendar}`);
    lines.push(
      `- 交互式真太阳时排盘与七卷个人蓝图：${refs.personalBlueprint}`,
    );
  } else if (locale === "zh-Hant") {
    lines.push("", "---", "**延伸閱讀（易己 Yiji Journal）**");
    if (refs.dayPillarGuide) lines.push(`- 日柱百科詳解：${refs.dayPillarGuide}`);
    if (refs.dailyCalendar) lines.push(`- 當日干支曆詳情：${refs.dailyCalendar}`);
    if (refs.interactiveCalculator) lines.push(`- 線上干支計算器：${refs.interactiveCalculator}`);
    lines.push(`- 互動式真太陽時排盤與七卷個人藍圖：${refs.personalBlueprint}`);
  } else {
    lines.push("", "---", "**References (Yiji Journal)**");
    if (refs.dayPillarGuide) lines.push(`- Day Pillar Encyclopedia: ${refs.dayPillarGuide}`);
    if (refs.dailyCalendar) lines.push(`- Daily Sexagenary Almanac: ${refs.dailyCalendar}`);
    if (refs.interactiveCalculator) {
      lines.push(`- Interactive Ganzhi Calculator: ${refs.interactiveCalculator}`);
    }
    lines.push(
      `- Interactive True Solar Time Chart & 7-Volume Personal Blueprint: ${refs.personalBlueprint}`,
    );
  }
  return lines.join("\n");
}

export function formatBaziChartResult(report: BaziChartReport, locale: SupportedLocale) {
  const colNames = COLUMN_NAMES[locale];
  const natalCols = report.columns.slice(0, 4);
  const fourPillarsStr = natalCols
    .map((c) => (c.pillar ? formatPillar(c.pillar, locale) : "—"))
    .join(" / ");

  const rows = report.columns.map((col) => {
    const p = col.pillar ? formatPillar(col.pillar, locale) : "—";
    const tg = col.tenGod ? localizeTerm(col.tenGod, locale) : "—";
    const hidden =
      col.hiddenDetails.length > 0
        ? col.hiddenDetails
            .map(
              (h) =>
                `${localizeTerm(`heavenly_stem.${h.stem.toLowerCase()}`, locale)}(${localizeTerm(h.tenGod, locale)})`,
            )
            .join(", ")
        : "—";
    return `| ${colNames[col.kind] ?? col.kind} | ${p} | ${tg} | ${hidden} |`;
  });

  const elemLine = (["wood", "fire", "earth", "metal", "water"] as const)
    .map((e) => `${localizeTerm(`five_element.${e}`, locale)}: ${report.surfaceElements[e]}`)
    .join(" · ");

  const starsLines = report.natalStars.map((ns) => {
    const stage = localizeTerm(ns.lifeStageKey, locale);
    const stars =
      ns.shenSha.length > 0
        ? ns.shenSha.map((s) => localizeTerm(s.key, locale)).join(", ")
        : "—";
    return `- **${colNames[ns.position] ?? ns.position}** (${formatPillar(ns.pillar, locale)}): ${stage} | ${stars}`;
  });

  const presentColumns = report.columns.filter((c) => c.pillar !== null);
  const NATAL_KINDS = new Set(["year", "month", "day", "hour"]);
  const formatEdgeLine = (e: BaziChartReport["relationGraph"]["edges"][number]) => {
    const kindLabel = localizeRelationKind(e.kind, locale);
    const posLabels = e.participants
      .map((idx) => {
        const col = presentColumns[idx];
        return col ? (colNames[col.kind] ?? col.kind) : `#${idx}`;
      })
      .join(" × ");
    const involved =
      e.branches.length > 0
        ? e.branches.map((b) => localizeTerm(`earthly_branch.${b.toLowerCase()}`, locale)).join("-")
        : e.stems.map((s) => localizeTerm(`heavenly_stem.${s.toLowerCase()}`, locale)).join("-");
    const extra: string[] = [];
    if (e.element) {
      extra.push(localizeTerm(`five_element.${e.element}`, locale));
    }
    if (e.missing) {
      extra.push(`missing ${localizeTerm(`earthly_branch.${e.missing.toLowerCase()}`, locale)}`);
    }
    const suffix = extra.length > 0 ? ` [${extra.join(", ")}]` : "";
    return `- [${posLabels}] ${kindLabel}: ${involved}${suffix} (\`${e.ruleId}\`)`;
  };

  const natalEdges = report.relationGraph.edges.filter((e) =>
    e.participants.every((idx) => {
      const col = presentColumns[idx];
      return col !== undefined && NATAL_KINDS.has(col.kind);
    }),
  );
  const transitEdges = report.relationGraph.edges.filter(
    (e) =>
      !e.participants.every((idx) => {
        const col = presentColumns[idx];
        return col !== undefined && NATAL_KINDS.has(col.kind);
      }),
  );
  const natalRelLines = natalEdges.map(formatEdgeLine);
  const transitRelLines = transitEdges.slice(0, 20).map(formatEdgeLine);

  const luckLines = report.luckCycles.slice(0, 8).map((c) => {
    const marker = report.activeLuckCycle?.sequence === c.sequence ? " ← active" : "";
    return `- #${c.sequence} (${c.startAge.years}y${c.startAge.months}m, ${c.startsAt.slice(0, 10)}): ${formatPillar(c.pillar, locale)}${marker}`;
  });

  const warningsLines = report.warnings.map(
    (w) => `- [${w.code}] ${localizeTerm(w.messageKey, locale)}`,
  );

  const refs = buildWebReferences({
    locale,
    pillarSlug: report.dayPillarSlug,
    localDate: report.effectiveBirthDatetime.slice(0, 10),
    medium: "mcp_bazi_chart",
  });

  const md = [
    `## BaZi Structural Chart (${fourPillarsStr})`,
    `- **Effective Birth Time**: \`${report.effectiveBirthDatetime}\` (${report.timezone}, basis: \`${report.timeBasisUsed}\`)`,
    ...(report.lunarDisplay ? [`- **Lunar Date**: ${report.lunarDisplay}`] : []),
    ...(report.trueSolarResolution?.trueSolar
      ? [
          `- **True Solar Time Offset**: ${report.trueSolarResolution.trueSolar.offsetMinutes >= 0 ? "+" : ""}${report.trueSolarResolution.trueSolar.offsetMinutes} min (pillar shift vs legal clock: \`${report.trueSolarResolution.requiresTimeBasisChoice}\`)`,
        ]
      : []),
    `- **Day Master**: ${localizeTerm(`heavenly_stem.${report.dayMaster.toLowerCase()}`, locale)} (${localizeTerm(`five_element.${report.dayMasterElement}`, locale)})`,
    `- **Surface Five Elements**: ${elemLine}`,
    ...(report.kongWang
      ? [
          `- **Void Branches (Kong Wang)**: ${report.kongWang.map((b) => localizeTerm(`earthly_branch.${b.toLowerCase()}`, locale)).join(", ")}`,
        ]
      : []),
    "",
    "| Column | Pillar | Ten God | Hidden Stems |",
    "| :--- | :--- | :--- | :--- |",
    ...rows,
    "",
    "### Natal Life Stages & Symbolic Stars",
    ...starsLines,
    "",
    `### Major Luck Timeline (${report.luckStart.direction}, starts at ${report.luckStart.age.years}y ${report.luckStart.age.months}m ${report.luckStart.age.days}d / ${report.luckStart.startsAt.slice(0, 10)})`,
    ...luckLines,
    ...(natalRelLines.length > 0
      ? ["", "### Natal Four-Pillar Relations", ...natalRelLines]
      : []),
    ...(transitRelLines.length > 0
      ? ["", "### Major Luck & Transit Interactions", ...transitRelLines]
      : []),
    ...(warningsLines.length > 0 ? ["", "### Boundary Warnings", ...warningsLines] : []),
    renderReferencesFooter(refs, locale),
  ].join("\n");

  return {
    markdown: md,
    payload: {
      locale,
      report,
      ...(refs ? { references: refs } : {}),
    },
  };
}

export function formatTrueSolarResult(
  resolution: BirthTimeResolution,
  longitude: number,
  timezone: string,
  locale: SupportedLocale,
) {
  const fmtSet = (c: BirthTimeResolution["legal"]) =>
    [c.yearPillar, c.monthPillar, c.dayPillar, c.hourPillar]
      .map((p) => (p ? formatPillar(p, locale) : "—"))
      .join(" / ");

  const refs = buildWebReferences({
    locale,
    localDate: resolution.legal.localDate,
    medium: "mcp_true_solar_time",
  });

  const lines = [
    `## Global True Solar Time Resolution (${resolution.algorithmVersion})`,
    `- **Location**: \`${timezone}\`, longitude \`${longitude}°\``,
    `- **Legal Clock Pillars** (\`${resolution.legal.effectiveLocalDatetime}\`): ${fmtSet(resolution.legal)}`,
  ];
  if (resolution.trueSolar) {
    lines.push(
      `- **True Solar Pillars** (\`${resolution.trueSolar.effectiveLocalDatetime}\`, offset \`${resolution.trueSolar.offsetMinutes >= 0 ? "+" : ""}${resolution.trueSolar.offsetMinutes} min\`): ${fmtSet(resolution.trueSolar)}`,
      `- **Changes Any Pillar?**: \`${resolution.requiresTimeBasisChoice}\``,
      `- **Midnight vs Zi-Start Sensitive?**: legal=\`${resolution.legal.dayBoundaryChangesDayPillar}\`, trueSolar=\`${resolution.trueSolar.dayBoundaryChangesDayPillar}\``,
    );
  } else {
    lines.push(
      "- **True Solar Candidate**: skipped (birth hour unknown or declared as traditional branch slot).",
    );
  }
  lines.push(renderReferencesFooter(refs, locale));

  return {
    markdown: lines.join("\n"),
    payload: {
      locale,
      longitude,
      timezone,
      resolution,
      ...(refs ? { references: refs } : {}),
    },
  };
}

export function formatDailyGanzhiResult(
  dayContext: DayContext,
  flyingStars: DayFlyingStars,
  locale: SupportedLocale,
) {
  const slug = pillarSlug(dayContext.dayPillar);
  const refs = buildWebReferences({
    locale,
    pillarSlug: slug,
    localDate: dayContext.localDate,
    medium: "mcp_daily_ganzhi",
  });

  const palaceRows = flyingStars.palaces.map(
    (p) =>
      `| ${localizePalace(p.palace, locale)} | ${p.star} | ${p.daySha ? "Sha" : ""} |`,
  );

  const md = [
    `## Daily Ganzhi & Flying Stars — ${dayContext.localDate}`,
    `- **Year / Month / Day / Hour**: ${formatPillar(dayContext.yearPillar, locale)} / ${formatPillar(dayContext.monthPillar, locale)} / ${formatPillar(dayContext.dayPillar, locale)} / ${dayContext.hourPillar ? formatPillar(dayContext.hourPillar, locale) : "—"}`,
    ...(dayContext.lunarDisplay ? [`- **Lunar Date**: ${dayContext.lunarDisplay}`] : []),
    `- **Daily Nine Flying Stars**: ${flyingStars.dun.toUpperCase()} Dun, Center Star **${flyingStars.center}**, Daily Sha: ${localizePalace(flyingStars.shaPalace, locale)}`,
    "",
    "| Palace | Star | Note |",
    "| :--- | :---: | :--- |",
    ...palaceRows,
    renderReferencesFooter(refs, locale),
  ].join("\n");

  return {
    markdown: md,
    payload: {
      locale,
      dayContext,
      flyingStars,
      ...(refs ? { references: refs } : {}),
    },
  };
}

export function formatDayStarsResult(stars: DayStars, locale: SupportedLocale) {
  const refs = buildWebReferences({
    locale,
    localDate: stars.localDate,
    medium: "mcp_daily_personal_stars",
  });

  const hitList =
    stars.shenSha.length > 0
      ? stars.shenSha
          .map(
            (h) =>
              `- **${localizeTerm(h.key, locale)}** (anchor: \`${h.anchor}\` / ${localizeTerm(h.anchorKey, locale)}, rule: \`${h.ruleId}\`)`,
          )
          .join("\n")
      : "- None of the 12 canonical symbolic stars activated on this branch.";

  const md = [
    `## Personal Daily Life Stage & Symbolic Stars — ${stars.localDate}`,
    `- **Day Master**: ${localizeTerm(stars.dayMaster, locale)}`,
    `- **Target Day Branch**: ${localizeTerm(stars.targetBranch, locale)}`,
    `- **Twelve Life Stage**: ${localizeTerm(stars.lifeStage.key, locale)} (\`${stars.lifeStage.ruleId}\`)`,
    "",
    "### Activated Symbolic Stars",
    hitList,
    renderReferencesFooter(refs, locale),
  ].join("\n");

  return {
    markdown: md,
    payload: {
      locale,
      dayStars: stars,
      ...(refs ? { references: refs } : {}),
    },
  };
}

export function formatLunarToSolarResult(output: SolarDateOutput, locale: SupportedLocale) {
  const refs = buildWebReferences({
    locale,
    localDate: output.localDate,
    medium: "mcp_lunar_to_solar",
  });
  const md = [
    `## Lunar → Solar Conversion`,
    `- **Gregorian Date**: \`${output.localDate}\``,
    `- **Canonical Lunar Display**: ${output.lunarDisplay}`,
    renderReferencesFooter(refs, locale),
  ].join("\n");
  return {
    markdown: md,
    payload: {
      locale,
      result: output,
      ...(refs ? { references: refs } : {}),
    },
  };
}

export function formatReverseSearchResult(
  candidates: GanzhiCandidate[],
  locale: SupportedLocale,
) {
  const refs = buildWebReferences({
    locale,
    localDate: candidates[0]?.localDate,
    medium: "mcp_ganzhi_reverse_search",
  });
  const rows =
    candidates.length > 0
      ? candidates.map(
          (c) =>
            `| \`${c.localDate}\` | \`${c.hourWindow}\`${c.endsOnNextDay ? " (+1d)" : ""} | ${c.lunarDisplay ?? "—"} |`,
        )
      : ["| *(no matching Gregorian dates in range)* | | |"];
  const md = [
    `## Reverse Ganzhi Search (${candidates.length} match${candidates.length === 1 ? "" : "es"})`,
    "",
    "| Gregorian Date | Two-Hour Window | Lunar Date |",
    "| :--- | :--- | :--- |",
    ...rows,
    renderReferencesFooter(refs, locale),
  ].join("\n");
  return {
    markdown: md,
    payload: {
      locale,
      candidates,
      ...(refs ? { references: refs } : {}),
    },
  };
}

export function formatRelationsResult(
  pillars: Array<{ stem: string; branch: string }>,
  graph: RelationGraph,
  locale: SupportedLocale,
) {
  const refs = buildWebReferences({
    locale,
    pillarSlug: pillars[2] ? pillarSlug(pillars[2]) : pillars[0] ? pillarSlug(pillars[0]) : undefined,
    medium: "mcp_bazi_relations",
  });
  const header = pillars.map((p) => pillarGlyph(p)).join(" · ");
  const lines =
    graph.edges.length > 0
      ? graph.edges.map((e) => {
          const kind = localizeRelationKind(e.kind, locale);
          const note = localizeTerm(e.evidenceKey, locale);
          const pos = e.participants.map((i) => `#${i}`).join(",");
          return `- **${kind}** (pillars ${pos}, \`${e.ruleId}\`): ${note}`;
        })
      : ["- No stem or branch relations detected among the supplied pillars."];

  const md = [
    `## Stem & Branch Relation Graph (${header})`,
    ...lines,
    renderReferencesFooter(refs, locale),
  ].join("\n");

  return {
    markdown: md,
    payload: {
      locale,
      graph,
      ...(refs ? { references: refs } : {}),
    },
  };
}
