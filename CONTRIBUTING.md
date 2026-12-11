# Contributing to `yiji-bazi`

Thank you for your interest in improving `yiji-bazi`!

## Prerequisites

- Rust 1.85+ with the `wasm32-unknown-unknown` target (`rustup target add wasm32-unknown-unknown`)
- `wasm-bindgen` CLI matching `crates/yiji-bazi-wasm/Cargo.toml`
- Node.js 20+ and `pnpm`

## Verification Checklist

Run the full quality gate before opening a pull request:

```bash
pnpm check
```

This runs:
1. `cargo fmt --all -- --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. Release WebAssembly build (`yiji-bazi-wasm` → `packages/bazi-mcp/wasm`)
4. TypeScript build (`@yiji/bazi-mcp`)
5. Full Rust unit & integration test suite (including the exhaustive $12^4$ triple check and 14 global True Solar Time vectors)
6. Full TypeScript WASM & MCP stdio protocol integration tests

## Scope Boundaries

`yiji-bazi` is strictly a **deterministic calendar and structural BaZi calculation engine**:
- Contributions improving astronomical precision, historical timezone edge cases, documentation, or localization keys are welcome.
- Predictive fortune-telling verdicts, auspicious/inauspicious labels, or non-deterministic heuristics are intentionally out of scope.

## License

All contributions are dual-licensed under `MIT OR Apache-2.0`.
