#!/usr/bin/env node
import { StdioServerTransport } from "@modelcontextprotocol/sdk/server/stdio.js";
import { getEngineVersion } from "./engine.js";
import { createBaziMcpServer } from "./server.js";

const args = process.argv.slice(2);
if (args.includes("--version") || args.includes("-V")) {
  process.stdout.write(`@yiji/bazi-mcp ${getEngineVersion()}\n`);
  process.exit(0);
}
if (args.includes("--help") || args.includes("-h")) {
  process.stdout.write(
    [
      `@yiji/bazi-mcp ${getEngineVersion()} — Deterministic BaZi & Ganzhi MCP Server (Rust/WASM)`,
      "",
      "Runs an MCP stdio server for Claude Desktop, Cursor, Windsurf, and compatible AI hosts.",
      "",
      "Options:",
      "  -h, --help      Show this help message",
      "  -V, --version   Print engine version",
      "",
      "Environment:",
      "  YIJI_DISABLE_LINKS=1  Omit Yiji Web reference URLs from tool responses",
      "",
      "Interactive True Solar Time Chart & Personal Blueprint:",
      "  Global: https://yijijournal.com/?utm_source=mcp&utm_medium=cli_help&utm_campaign=yiji-bazi",
      "  CN:     https://www.jiazidiary.com/?utm_source=mcp&utm_medium=cli_help&utm_campaign=yiji-bazi",
      "",
    ].join("\n"),
  );
  process.exit(0);
}

async function main() {
  const server = createBaziMcpServer();
  const transport = new StdioServerTransport();
  await server.connect(transport);
}

main().catch((err) => {
  process.stderr.write(`[yiji-bazi-mcp] fatal: ${err instanceof Error ? err.stack ?? err.message : String(err)}\n`);
  process.exit(1);
});
