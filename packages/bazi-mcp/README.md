# `@yiji/bazi-mcp`

**Deterministic BaZi (Four Pillars) & Chinese Sexagenary Calendar SDK + MCP Server powered by Rust/WebAssembly.**

Zero native compilation, zero Rust toolchain required at runtime, zero system-clock dependency — verified across global True Solar Time v2 (any IANA timezone + historical DST & LMT) and exhaustive relation-graph checks.

Extracted from **[Yiji Journal](https://yijijournal.com/?utm_source=npm&utm_medium=readme&utm_campaign=yiji-bazi-mcp)** (`yijijournal.com` / `www.jiazidiary.com`).

## MCP Quick Setup

### Claude Desktop / Cursor / Windsurf / Antigravity

```json
{
  "mcpServers": {
    "yiji-bazi": {
      "command": "npx",
      "args": ["-y", "@yiji/bazi-mcp"]
    }
  }
}
```

Set `"env": { "YIJI_DISABLE_LINKS": "1" }` if you prefer strictly offline responses with no reference URLs.

## Tools Included

1. **`bazi_chart`** — Full BaZi structural chart (optional global True Solar Time v2, Four Pillars, Ten Gods, hidden stems, surface Five Elements, 120-year Major Luck timeline, 10-year transits, stem/branch relation graph, Twelve Life Stages, 12 canonical Symbolic Stars, Void Branches).
2. **`true_solar_time`** — Compares legal civil clock vs True Solar Time v2 pillars for any IANA timezone & longitude (`-180..180`).
3. **`daily_ganzhi`** — Daily Sexagenary pillars, lunar date, solar-term boundary warnings, daily Nine Flying Stars (日家紫白九宫), and Three-Harmony Sha.
4. **`daily_personal_stars`** — Target date's Twelve Life Stage and canonical Symbolic Stars relative to a natal chart.
5. **`lunar_to_solar`** — Chinese lunar date (with strict leap-month validation) → Gregorian date.
6. **`ganzhi_to_solar_dates`** — Reverse-search Gregorian dates & two-hour windows from Four Pillars.
7. **`bazi_relations`** — Stem & branch structural relation graph across arbitrary pillars.

Plus prompt `analyze_bazi_structure` and 5-locale glossary resource `yiji://glossary/{locale}` (`zh-Hans`, `zh-Hant`, `en`, `ja`, `ko`).

## Programmatic TypeScript Usage

```ts
import {
  calculateBaziChart,
  resolveTrueSolarTime,
  calculateDayFlyingStars,
  searchGanzhiDates,
} from "@yiji/bazi-mcp";

const chart = calculateBaziChart({
  birth: {
    localDatetime: "1990-06-15T12:30:00",
    ianaTimezone: "Asia/Shanghai",
    hourKnown: true,
    dayBoundary: "midnight",
  },
  sex: "male",
  longitude: 116.4074,
});
```

## Online Interactive Chart & Personal Blueprint

Want an interactive True Solar Time visualizer, illustrated 60-pillar guides, or a 7-volume structured Personal Blueprint built on the same Rust core?

- **Global (EN / 繁體中文 / 日本語 / 한국어)**: [yijijournal.com/en/blueprint](https://yijijournal.com/en/blueprint?utm_source=npm&utm_medium=readme&utm_campaign=yiji-bazi-mcp)
- **China Mainland (简体中文)**: [www.jiazidiary.com/blueprint](https://www.jiazidiary.com/blueprint?utm_source=npm&utm_medium=readme&utm_campaign=yiji-bazi-mcp)

## License

Dual-licensed under `MIT OR Apache-2.0`.
