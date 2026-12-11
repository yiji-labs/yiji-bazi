import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { InMemoryTransport } from "@modelcontextprotocol/sdk/inMemory.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { createBaziMcpServer } from "../src/server.js";

describe("@yiji/bazi-mcp protocol integration", () => {
  it("lists all 7 tools, 1 prompt, and 5 locale glossary resources via InMemoryTransport", async () => {
    const server = createBaziMcpServer();
    const client = new Client({ name: "yiji-test-client", version: "0.1.0" });
    const [clientTransport, serverTransport] = InMemoryTransport.createLinkedPair();

    await Promise.all([server.connect(serverTransport), client.connect(clientTransport)]);

    try {
      const { tools } = await client.listTools();
      const names = tools.map((t) => t.name).sort();
      expect(names).toEqual([
        "bazi_chart",
        "bazi_relations",
        "daily_ganzhi",
        "daily_personal_stars",
        "ganzhi_to_solar_dates",
        "lunar_to_solar",
        "true_solar_time",
      ]);

      const { prompts } = await client.listPrompts();
      expect(prompts.map((p) => p.name)).toContain("analyze_bazi_structure");

      const { resources } = await client.listResources();
      expect(resources.map((r) => r.uri)).toContain("yiji://glossary/en");
      expect(resources.map((r) => r.uri)).toContain("yiji://glossary/zh-Hans");

      const chartRes = await client.callTool({
        name: "bazi_chart",
        arguments: {
          localDatetime: "1995-08-15T07:30:00",
          sex: "female",
          ianaTimezone: "Asia/Shanghai",
          longitude: 104.0668,
          locale: "zh-Hans",
        },
      });
      const texts = (chartRes.content as Array<{ type: string; text: string }>).map((c) => c.text);
      expect(texts[0]).toContain("www.jiazidiary.com");
      expect(texts[0]).toContain("utm_source=mcp");
      const jsonPayload = JSON.parse(texts[1]);
      expect(jsonPayload.report.timeBasisUsed).toBe("trueSolar");
      expect(jsonPayload.references.personalBlueprint).toContain("www.jiazidiary.com/blueprint");

      const enChartRes = await client.callTool({
        name: "bazi_chart",
        arguments: {
          localDatetime: "1995-08-15T07:30:00",
          sex: "female",
          ianaTimezone: "America/New_York",
          longitude: -74.006,
          locale: "zh-Hant",
        },
      });
      const enTexts = (enChartRes.content as Array<{ type: string; text: string }>).map(
        (c) => c.text,
      );
      expect(enTexts[0]).toContain("yijijournal.com/zh-hant");

      const reverseRes = await client.callTool({
        name: "ganzhi_to_solar_dates",
        arguments: {
          yearPillar: "戊辰",
          monthPillar: "己未",
          dayPillar: "辛未",
          hourPillar: "甲午",
          minYear: 1950,
          maxYear: 2020,
          locale: "en",
        },
      });
      const revJson = JSON.parse(
        (reverseRes.content as Array<{ type: string; text: string }>)[1].text,
      );
      expect(revJson.candidates.some((c: { localDate: string }) => c.localDate === "1988-07-15")).toBe(
        true,
      );

      const glossaryRes = await client.readResource({ uri: "yiji://glossary/en" });
      const firstContent = glossaryRes.contents[0];
      expect("text" in firstContent && firstContent.text).toContain("ten_god.bi_jian");
    } finally {
      await client.close();
      await server.close();
    }
  });

  it("runs cleanly over real stdio child process and respects YIJI_DISABLE_LINKS=1", async () => {
    const cliPath = resolve(process.cwd(), "dist/cli.js");
    const transport = new StdioClientTransport({
      command: process.execPath,
      args: [cliPath],
      env: { ...process.env, YIJI_DISABLE_LINKS: "1" },
    });
    const client = new Client({ name: "yiji-stdio-test", version: "0.1.0" });
    await client.connect(transport);
    try {
      const res = await client.callTool({
        name: "daily_ganzhi",
        arguments: { localDate: "2026-10-08", locale: "en" },
      });
      const texts = (res.content as Array<{ type: string; text: string }>).map((c) => c.text);
      expect(texts[0]).toContain("2026-10-08");
      expect(texts[0]).not.toContain("yijijournal.com");
      const parsed = JSON.parse(texts[1]);
      expect(parsed.flyingStars.center).toBe(3);
      expect(parsed.references).toBeUndefined();
    } finally {
      await client.close();
    }
  });
});
