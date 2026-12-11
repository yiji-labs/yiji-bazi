# Yiji BaZi (`yiji-bazi`)

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![crates.io](https://img.shields.io/crates/v/yiji-bazi-core.svg)](https://crates.io/crates/yiji-bazi-core)
[![npm](https://img.shields.io/npm/v/yiji-bazi-mcp.svg)](https://www.npmjs.com/package/yiji-bazi-mcp)
[![Rust](https://img.shields.io/badge/rust-1.87%2B-orange.svg)](crates/yiji-bazi-core)
[![MCP Server](https://img.shields.io/badge/MCP-7%20tools%20%7C%20WASM-1d3c8c.svg)](packages/bazi-mcp)
[![Glama MCP Server](https://glama.ai/mcp/servers/yiji-labs/yiji-bazi/badges/score.svg)](https://glama.ai/mcp/servers/yiji-labs/yiji-bazi)

**Deterministic Chinese Sexagenary (Ganzhi) Calendar & BaZi (Four Pillars) Engine — in Rust, WebAssembly, CLI, and MCP Server.**

Built and extracted from **[Yiji Journal](https://yijijournal.com/?utm_source=github&utm_medium=readme_top&utm_campaign=yiji-bazi)** (EN / 繁體中文 / 日本語 / 한국어) & **[易己](https://www.jiazidiary.com/?utm_source=github&utm_medium=readme_top&utm_campaign=yiji-bazi)** (简体中文).

[简体中文文档](./README.zh-CN.md) · [Interactive True Solar Time Chart & Blueprint →](https://yijijournal.com/en/blueprint?utm_source=github&utm_medium=readme_hero&utm_campaign=yiji-bazi) · [繁體中文個人藍圖 →](https://yijijournal.com/zh-hant/blueprint?utm_source=github&utm_medium=readme_hero&utm_campaign=yiji-bazi)

---

## Why Another BaZi Engine?

LLMs hallucinate Sexagenary pillars, solar-term transitions, and historical Daylight Saving Time constantly. Most existing open-source calculators are JavaScript/Python wrappers that either hardcode China's `120°E` meridian, double-subtract DST during 1986–1991 China summer time, or emit false-positive Three-Harmony triples when branches repeat.

`yiji-bazi` solves the calculation layer once in pure Rust — and ships the exact same verified kernel to **Rust (`crates.io`)**, **Node.js/TypeScript via WebAssembly**, **native CLI**, and **MCP (`npx -y yiji-bazi-mcp`)**.

### Engineering Guarantees

- **Global True Solar Time v2 (`-180°..180°`, any IANA time zone)**: Strips active DST *exactly once* (verified against 14 independent global Python `zoneinfo` vectors across Beijing, Urumqi, Tokyo, Seoul, Singapore, Berlin DST jumps, New York, Los Angeles, Sydney, Auckland, and pre-1900 Shanghai LMT), applies longitudinal offset + Equation of Time, and never shifts declared two-hour branch slots (`HourPrecision::Branch`).
- **Exhaustively Verified Relation Graph**: Detects stem combines/clashes/contended combines and branch six-combines, clashes, harms, breaks, punishments, self-punishments, three harmonies, three meetings, three punishments, half-combines/meetings (with missing branch metadata), and hidden combines. Three-Harmony / Three-Meeting detection is exhaustively verified against all $12^4 = 20,736$ four-branch combinations with zero false positives and zero false negatives.
- **Reverse Ganzhi Search**: Give four pillars (`戊辰 / 己未 / 辛未 / 甲午`) and find every matching Gregorian date and cross-midnight Zi-hour window across centuries — re-verified through the forward engine.
- **Clock-Free & Locale-Neutral**: Never reads the system clock. Every concept is emitted as a stable ASCII key (`ten_god.bi_jian`, `life_stage.lin_guan`, `shen_sha.tian_yi_gui_ren`), bundled with a curated 5-locale public glossary (`zh-Hans`, `zh-Hant`, `en`, `ja`, `ko`).
- **Strictly Structural**: Computes coordinates, cycles, and relations — never outputs fatalistic fortune-telling verdicts.

---

## Quick Start: MCP Server (Claude Desktop, Cursor, Windsurf, Antigravity)

Zero Rust toolchain required. The npm package ships a precompiled WebAssembly core so it starts instantly across macOS, Linux, and Windows.

Add to your MCP client configuration (`claude_desktop_config.json`, `.cursor/mcp.json`, or compatible host):

```json
{
  "mcpServers": {
    "yiji-bazi": {
      "command": "npx",
      "args": ["-y", "yiji-bazi-mcp"]
    }
  }
}
```

### Exposed MCP Tools (7), Prompts (1), and Resources (5)

| Capability | Name | What it computes |
| :--- | :--- | :--- |
| Tool | `bazi_chart` | Full deterministic BaZi chart: True Solar Time v2 comparison, Four Pillars, Ten Gods, hidden stems, surface Five Elements, 120-year Major Luck timeline, 10-year transits, relation graph, Twelve Life Stages, 12 canonical Symbolic Stars, and Void Branches |
| Tool | `true_solar_time` | Compares legal wall-clock pillars vs True Solar Time pillars for any IANA time zone & longitude |
| Tool | `daily_ganzhi` | Daily Sexagenary pillars, Chinese lunar date, solar-term warnings, daily Nine Flying Stars (日家紫白九宫), and Three-Harmony Sha |
| Tool | `daily_personal_stars` | Evaluates how a target date activates Twelve Life Stages & 12 Symbolic Stars relative to a natal chart |
| Tool | `lunar_to_solar` | Chinese lunisolar date (with strict leap-month validation) → Gregorian date |
| Tool | `ganzhi_to_solar_dates` | Reverse-search Gregorian dates & two-hour windows from Four Pillars |
| Tool | `bazi_relations` | Complete stem & branch relation graph for any sequence of pillars |
| Prompt | `analyze_bazi_structure` | Guides the LLM to cite exact computed facts without hallucinating pillars or fatalistic verdicts |
| Resource | `yiji://glossary/{locale}` | Curated public terminology table for `zh-Hans`, `zh-Hant`, `en`, `ja`, `ko` |

> **Clean outbound links**: Tool results include optional canonical reference URLs to Yiji's free 60-pillar encyclopedia (`/jiazi/{slug}`) and daily almanac (`/day/{date}`). Prefer strictly offline output with zero URLs? Set `YIJI_DISABLE_LINKS=1`.

### Inspect & Try Online on Glama

You can inspect `yiji-bazi` on the **[Glama MCP Server Directory](https://glama.ai/mcp/servers/yiji-labs/yiji-bazi)** before installing:

- Browse all 7 tools, input schemas, and quality score
- Test the server directly in your browser with [Glama MCP Inspector](https://glama.ai/mcp/inspector)

[![yiji-bazi MCP server](https://glama.ai/mcp/servers/yiji-labs/yiji-bazi/badge.svg)](https://glama.ai/mcp/servers/yiji-labs/yiji-bazi)

---

## Quick Start: TypeScript / JavaScript SDK (WASM)

```ts
import { calculateBaziChart, searchGanzhiDates } from "yiji-bazi-mcp";

const chart = calculateBaziChart({
  birth: {
    localDatetime: "1995-08-15T07:30:00",
    ianaTimezone: "Asia/Shanghai",
    hourKnown: true,
    dayBoundary: "midnight",
  },
  sex: "female",
  longitude: 104.0668, // Chengdu
  timeBasis: "trueSolar",
});

console.log(chart.dayMaster, chart.surfaceElements, chart.luckCycles.slice(0, 3));

const matches = searchGanzhiDates({
  year: "戊辰",
  month: "己未",
  day: "辛未",
  hour: "甲午",
  minYear: 1950,
  maxYear: 2020,
});
```

---

## Quick Start: Rust Crate & Native CLI

```toml
[dependencies]
yiji-bazi-core = "0.1"
```

```bash
# Cast a full chart with global True Solar Time v2
cargo run -p yiji-bazi-core -- chart \
  --datetime 1995-08-15T07:30:00 \
  --sex female \
  --lon 104.0668 \
  --tz Asia/Shanghai

# Reverse-search Four Pillars back to Gregorian dates
cargo run -p yiji-bazi-core -- reverse \
  --year 戊辰 --month 己未 --day 辛未 --hour 甲午 \
  --min 1950 --max 2020

# Daily Ganzhi + Nine Flying Stars
cargo run -p yiji-bazi-core -- day --date 2026-10-08
```

---

## Open Engine vs. Yiji Journal Web

`yiji-bazi` gives you **100% deterministic coordinates and structural tables** — intentionally stopping before interpretation. If you want an interactive True Solar Time instrument or a structured, deeply synthesized reading built on this exact Rust kernel:

| Layer | `yiji-bazi` (Open Source) | Yiji Journal Web |
| :--- | :---: | :---: |
| Global True Solar Time v2 & DST/LMT accuracy | Included | Included (interactive globe & meridian dial) |
| Four Pillars, Ten Gods, 120-year Major Luck, Relation Graph | Included (JSON / CLI / MCP) | Included (visual Five-Element radar & timeline) |
| 60 Sexagenary Pillar Encyclopedia & Daily Almanac | Structural keys & slugs | Full illustrated cultural guides ([/jiazi](https://yijijournal.com/en/jiazi?utm_source=github&utm_medium=readme_table&utm_campaign=yiji-bazi) · [/day](https://yijijournal.com/en/day?utm_source=github&utm_medium=readme_table&utm_campaign=yiji-bazi)) |
| 7-Volume Structured Personal Blueprint | — | **[Global ($29.90)](https://yijijournal.com/en/blueprint?utm_source=github&utm_medium=readme_table&utm_campaign=yiji-bazi)** · **[繁體中文](https://yijijournal.com/zh-hant/blueprint?utm_source=github&utm_medium=readme_table&utm_campaign=yiji-bazi)** · **[简体中文 (¥49.9)](https://www.jiazidiary.com/blueprint?utm_source=github&utm_medium=readme_table&utm_campaign=yiji-bazi)** |
| Encrypted Private Ganzhi Daily Journal (iOS) | — | [Yiji iOS App](https://yijijournal.com/?utm_source=github&utm_medium=readme_table&utm_campaign=yiji-bazi) |

---

## Workspace Layout & Development

```text
crates/
  yiji-bazi-core/    Pure Rust deterministic calculation kernel + `yiji-bazi` CLI
  yiji-bazi-wasm/    Thin wasm-bindgen bridge compiling yiji-bazi-core to WebAssembly
packages/
  bazi-mcp/          yiji-bazi-mcp — TypeScript SDK, 5-locale public glossary & MCP stdio server
```

```bash
# Run full Rust fmt, clippy, WASM build, and Rust + MCP integration tests
pnpm check
```

## License

Dual-licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.
