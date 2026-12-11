import { describe, expect, it } from "vitest";
import {
  buildRelations,
  calculateBaziChart,
  calculateDayContext,
  calculateDayFlyingStars,
  calculateDayStars,
  convertLunarToSolar,
  getEngineVersion,
  getGlossary,
  parsePillar,
  resolveTrueSolarTime,
  searchGanzhiDates,
  SUPPORTED_LOCALES,
} from "../src/index.js";

describe("@yiji/bazi-mcp WASM engine", () => {
  it("reports workspace semver version", () => {
    expect(getEngineVersion()).toMatch(/^\d+\.\d+\.\d+/);
  });

  it("casts a complete BaZi chart with global True Solar Time v2", () => {
    const report = calculateBaziChart({
      birth: {
        localDatetime: "1990-01-01T00:30:00",
        ianaTimezone: "Asia/Shanghai",
        hourKnown: true,
        dayBoundary: "midnight",
      },
      sex: "male",
      longitude: 87.6168, // Urumqi
      timeBasis: "trueSolar",
      at: {
        localDatetime: "2026-12-11T12:00:00",
        ianaTimezone: "Asia/Shanghai",
        hourKnown: true,
        dayBoundary: "midnight",
      },
    });

    expect(report.timeBasisUsed).toBe("trueSolar");
    expect(report.effectiveBirthDatetime.startsWith("1989-12-31")).toBe(true);
    expect(report.trueSolarResolution?.requiresTimeBasisChoice).toBe(true);
    expect(report.columns).toHaveLength(8);
    expect(report.luckCycles).toHaveLength(12);
    expect(report.transitYears).toHaveLength(10);
    expect(report.natalStars).toHaveLength(4);
    expect(report.kongWang).toHaveLength(2);
  });

  it("strips historical DST exactly once in True Solar Time v2", () => {
    const berlin = resolveTrueSolarTime(
      {
        localDatetime: "1990-06-15T20:30:00",
        ianaTimezone: "Europe/Berlin",
        hourKnown: true,
        dayBoundary: "midnight",
      },
      13.405,
    );
    expect(berlin.algorithmVersion).toBe("true-solar-v2");
    expect(berlin.trueSolar?.hourPillar?.branch).toBe("Xu");
  });

  it("computes daily Ganzhi context and Nine Flying Stars", () => {
    const ctx = calculateDayContext({
      localDatetime: "2026-08-10T12:00:00",
      ianaTimezone: "Asia/Shanghai",
      hourKnown: true,
      dayBoundary: "midnight",
    });
    expect(ctx.yearPillar).toEqual({ stem: "Bing", branch: "Wu" });
    expect(ctx.monthPillar).toEqual({ stem: "Bing", branch: "Shen" });
    expect(ctx.dayPillar).toEqual({ stem: "Bing", branch: "Chen" });

    const stars = calculateDayFlyingStars("2026-10-08");
    expect(stars.dun).toBe("yin");
    expect(stars.center).toBe(3);
    expect(stars.shaPalace).toBe("dui");
  });

  it("computes personal daily stars and lunar-to-solar conversion", () => {
    const daily = calculateDayStars(
      {
        localDatetime: "1993-02-20T22:00:00",
        ianaTimezone: "Asia/Shanghai",
        hourKnown: true,
        dayBoundary: "midnight",
      },
      {
        localDatetime: "2026-09-01T12:00:00",
        ianaTimezone: "Asia/Shanghai",
        hourKnown: true,
        dayBoundary: "midnight",
      },
    );
    expect(daily.lifeStage.key.startsWith("life_stage.")).toBe(true);

    const leap = convertLunarToSolar({ year: 2023, month: 2, day: 1, isLeapMonth: true });
    expect(leap.localDate).toBe("2023-03-22");
  });

  it("reverse-searches Four Pillars back to Gregorian dates and builds relation graphs", () => {
    const res = searchGanzhiDates({
      year: "戊辰",
      month: "己未",
      day: "辛未",
      hour: "甲午",
      minYear: 1950,
      maxYear: 2020,
    });
    expect(res.candidates.some((c) => c.localDate === "1988-07-15")).toBe(true);

    const parsed = parsePillar("甲子");
    expect(parsed.slug).toBe("jia-zi");

    const graph = buildRelations(["甲子", "丙午", "庚寅", "壬亥"]);
    expect(graph.edges.some((e) => e.kind === "clash")).toBe(true);
    expect(graph.edges.some((e) => e.kind === "stem-clash")).toBe(true);
  });

  it("keeps public 5-locale glossary strictly within public calendar & pillar namespaces", () => {
    const allowedPublicPrefixes = [
      "heavenly_stem.",
      "earthly_branch.",
      "five_element.",
      "ten_god.",
      "life_stage.",
      "shen_sha.",
      "solar_term.",
      "evidence.",
      "warning.hour_unknown.",
      "warning.solar_term_boundary.",
    ];
    for (const locale of SUPPORTED_LOCALES) {
      const terms = getGlossary(locale);
      const keys = Object.keys(terms);
      expect(keys.length).toBeGreaterThanOrEqual(80);
      for (const key of keys) {
        expect(
          allowedPublicPrefixes.some((prefix) => key.startsWith(prefix)),
          `unexpected non-public key ${key} in ${locale}`,
        ).toBe(true);
      }
    }
  });
});
