# 易己干支内核与 MCP Server (`yiji-bazi`)

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#开源协议)
[![Rust](https://img.shields.io/badge/rust-1.85%2B-orange.svg)](crates/yiji-bazi-core)
[![MCP Server](https://img.shields.io/badge/MCP-7%20个工具%20%7C%20WASM-1d3c8c.svg)](packages/bazi-mcp)

**用纯 Rust 编写的确定性中国干支历法与四柱排盘内核 —— 同步提供 Rust Crate、WebAssembly、原生 CLI 与零依赖 MCP Server。**

开源自 **[易己官网（简体中文）](https://www.jiazidiary.com/?utm_source=github&utm_medium=readme_zh_top&utm_campaign=yiji-bazi)** 与 **[Yiji Journal（繁體中文 / 海外多语）](https://yijijournal.com/zh-hant?utm_source=github&utm_medium=readme_zh_top&utm_campaign=yiji-bazi)** 的底层确定性排盘引擎。

[English README](./README.md) · [在线真太阳时排盘与个人蓝图 →](https://www.jiazidiary.com/blueprint?utm_source=github&utm_medium=readme_zh_hero&utm_campaign=yiji-bazi) · [今日干支历 →](https://www.jiazidiary.com/day?utm_source=github&utm_medium=readme_zh_hero&utm_campaign=yiji-bazi)

---

## 为什么开源这套内核？

直接让大模型手算干支四柱、节气交节和夏令时几乎必然出错；而市面上不少开源排盘脚本要么写死东经 `120°`、要么在 1986–1991 中国夏令时里重复扣减一小时、要么遇到重复地支时误报假三合局。

`yiji-bazi` 把**天文历法与结构计算层**彻底沉淀为一个零系统时钟、可穷举验证的 Rust 内核，并编译为 WebAssembly 封装进 `@yiji/bazi-mcp`，让 Rust 开发者、Node/前端开发者和 Claude / Cursor / Antigravity 用户共用同一份精确计算底座。

### 核心能力与工程保障

- **全球任意时区真太阳时 v2**：支持 `-180°..180°` 任意经度与任意 IANA 时区，统一处理均时差（EoT）、经度差、单次夏令时剥离（涵盖中国 1986–1991 夏令时、欧美夏令时与 1900 年前历史地方平太阳时 LMT），并严格保护传统时辰格（`HourPrecision::Branch`）不被误偏移；通过 14 组独立 Python `zoneinfo` 全球黄金向量校验。
- **全量干支结构关系图**：覆盖天干五合/相冲/争合，地支六合/六冲/六害/相破/相刑/自刑/三合局/三会方/三刑/半合半会（附缺失地支）/暗合。三合与三会判据已在全部 $12^4 = 20,736$ 种地支组合上穷举对拍，**0 假阳性、0 假阴性**。
- **四柱反查公历时刻**：输入年月日时四柱（支持汉字如 `戊辰` 或拼音 slug），在数百年窗口内反推精确公历日期与跨午夜子时窗口，并经正算引擎逐条回验。
- **完整排盘与历法算子**：天文十二节精确交节、十神与藏干、120 年 12 步精确起运大运、10 年流年、长生十二宫、12 项经典神煞与旬空、农历（含严格闰月校验）转公历、日家紫白九宫飞星与三合日煞。
- **只算结构，不作宿命断言**：内核完全语言无关、输出可追溯 `ruleId` 与中性术语键，内置简/繁/英/日/韩五语公开术语表。

---

## 一行接入 MCP Server（Claude Desktop / Cursor / Antigravity）

无需本地安装 Rust。`@yiji/bazi-mcp` 内嵌预编译 WebAssembly 内核，跨 macOS / Linux / Windows 秒级启动：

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

### 提供的 7 个 MCP 工具、1 个 Prompt 与 5 语术语资源

| 类型 | 名称 | 功能说明 |
| :--- | :--- | :--- |
| Tool | `bazi_chart` | 一键排盘：真太阳时对比、四柱十神藏干、五行分布、120 年大运与 10 年流年、刑冲合害图谱、长生十二宫、12 神煞与旬空 |
| Tool | `true_solar_time` | 全球真太阳时 v2 校验：对比法定钟面四柱与真太阳时四柱，标明偏移分钟与是否跨柱/跨日 |
| Tool | `daily_ganzhi` | 查询任意公历日的干支历、农历、节气边界提示、日家紫白九宫飞星与三合日煞 |
| Tool | `daily_personal_stars` | 计算目标日期地支相对本命盘激活的长生十二宫与神煞 |
| Tool | `lunar_to_solar` | 农历年月日（严格校验闰月合法性）转公历 |
| Tool | `ganzhi_to_solar_dates` | 四柱反查 200 年内匹配公历日期与两小时时辰窗口 |
| Tool | `bazi_relations` | 对任意一组干支柱计算完整天干地支关系图 |
| Prompt | `analyze_bazi_structure` | 引导大模型严格引用确定性排盘结构，以理性、非宿命口吻展开自我观察解读 |
| Resource | `yiji://glossary/{locale}` | 公开五语干支术语对照表（`zh-Hans` / `zh-Hant` / `en` / `ja` / `ko`） |

> **克制的溯源链接**：工具结果末尾默认附带对应日柱的免费百科与干支历链接，方便进一步查阅；若需要纯离线零链接输出，设置环境变量 `YIJI_DISABLE_LINKS=1` 即可完全关闭。

---

## 原生 Rust CLI 与 TypeScript SDK

```bash
# Rust 原生 CLI：成都真太阳时完整排盘
cargo run -p yiji-bazi-core -- chart \
  --datetime 1995-08-15T07:30:00 \
  --sex female \
  --lon 104.0668 \
  --tz Asia/Shanghai

# 四柱反查公历日期
cargo run -p yiji-bazi-core -- reverse \
  --year 戊辰 --month 己未 --day 辛未 --hour 甲午 \
  --min 1950 --max 2020
```

```ts
import { calculateBaziChart, resolveTrueSolarTime } from "@yiji/bazi-mcp";

const chart = calculateBaziChart({
  birth: {
    localDatetime: "1995-08-15T07:30:00",
    ianaTimezone: "Asia/Shanghai",
    hourKnown: true,
    dayBoundary: "midnight",
  },
  sex: "female",
  longitude: 104.0668,
});
```

---

## 开源内核 vs. 易己 Web 端

开源项目刻意止步于**确定性的天文坐标与结构数据**。如果你想免配置在线体验真太阳时仪器排盘、查阅六十甲子深度博物考据，或基于同一套 Rust 内核生成系统性的七卷自我观察个人蓝图：

| 能力 | `yiji-bazi` 开源版 | 易己 Web 端 |
| :--- | :---: | :---: |
| 全球真太阳时 v2 与夏令时/LMT 校正 | 开源提供 | 在线交互式城市经度联动排盘 |
| 四柱十神、120 年大运、刑冲合害关系图 | JSON / CLI / MCP | 可视化五行雷达与交互时间尺 |
| 六十甲子百科与每日干支历 | 结构键与索引 | 全套图文考据与词条库（[六十甲子](https://www.jiazidiary.com/jiazi?utm_source=github&utm_medium=readme_zh_table&utm_campaign=yiji-bazi) · [今日干支](https://www.jiazidiary.com/day?utm_source=github&utm_medium=readme_zh_table&utm_campaign=yiji-bazi)） |
| 七卷结构化个人蓝图 | — | **[大陆简体版](https://www.jiazidiary.com/blueprint?utm_source=github&utm_medium=readme_zh_table&utm_campaign=yiji-bazi)** · **[海外繁中版](https://yijijournal.com/zh-hant/blueprint?utm_source=github&utm_medium=readme_zh_table&utm_campaign=yiji-bazi)** |
| 按干支编年的端到端加密长期私人日记（iOS） | — | [易己 iOS App](https://www.jiazidiary.com/?utm_source=github&utm_medium=readme_zh_table&utm_campaign=yiji-bazi) |

---

## 开源协议

本项目采用 **[MIT](LICENSE-MIT) / [Apache-2.0](LICENSE-APACHE)** 双重许可，可任选其一使用。
