# mcp-server-natal

This Rust MCP server provides 19 calendar, chart and ephemeris tools across six domains. Every tool works from birth data: natal charts and the periods, progressions and transits projected from them. It runs as a WebAssembly Cloudflare Worker with a stateless Streamable HTTP endpoint at `/natal`. Tools return Markdown tables of calculations and their assumptions.

## Tools

| Domain | Tools |
| --- | --- |
| BaZi | `bazi_chart`, `bazi_structure`, `bazi_timeline`, `bazi_period_detail`, `bazi_shensha` |
| Zi Wei Dou Shu | `ziwei_chart`, `ziwei_palace_detail`, `ziwei_horoscope_overview`, `ziwei_scope_detail`, `ziwei_topic_context` |
| He Luo Li Shu | `heluo_chart` |
| Eight Mansions and flying stars | `bazhai_mingua` |
| Western astrology | `astro_natal`, `astro_transits`, `astro_progressions`, `astro_firdaria_profection`, `astro_relocation` |
| Vedic astrology | `vedic_natal`, `vedic_dasha` |

Use `tools/list` for input schemas. The first ten entries retain their original order, names and schemas. The other tools use local civil time in `YYYY-MM-DD HH:MM` format. The Western and Vedic tools accept a fixed `tzOffsetHours` (default +8). Supply both latitude and east-positive longitude to calculate angles, houses and the Vedic ascendant.

For example, this MCP request scans a calendar year with the default outer planets, mean north node and eclipse search.

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "tools/call",
  "params": {
    "name": "astro_transits",
    "arguments": { "birthDatetime": "2003-01-06 01:30", "year": 2031 }
  }
}
```

`tyme4rs` and `iztro` supply calendar calculations. The Rust ephemeris uses compiled numerical series. Input validation uses `jsonschema`. See [input limits and accuracy notes](docs/COMPATIBILITY.md) for the conventions used by each tool.

## Local development

Install Rust 1.89+, Node.js 22+, the Wasm target, and the pinned Worker builder:

```sh
rustup target add wasm32-unknown-unknown
cargo install worker-build --version 0.8.5 --locked
npm ci
npm run dev
```

The local MCP URL is `http://127.0.0.1:8787/natal`. `npm run dev` builds `build/index.js` and `build/index_bg.wasm` before starting Wrangler.

## Deployment

Pushes to `Cloudflare-Worker` run `.github/workflows/deploy.yml`. GitHub Actions compiles the complete Worker bundle first, then Wrangler uploads that prebuilt bundle without invoking any Cloudflare-side custom build.

Configure these GitHub Actions secrets in the `production` environment:

- `CLOUDFLARE_API_TOKEN`: scoped to deploy Workers.
- `CLOUDFLARE_ACCOUNT_ID`: the target Cloudflare account ID.

Manual deployment uses the same prebuilt-artifact boundary:

```sh
npm run build
npm run deploy:dry-run
npm run deploy
```

Browser clients that send an `Origin` header must be listed in the `MCP_ALLOWED_ORIGINS` Worker variable. See the [deployment guide](docs/CLOUDFLARE_WORKER_DEPLOYMENT.md) for setup and production notes.

## Verify

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo clippy --target wasm32-unknown-unknown --lib --locked -- -D warnings
cargo test --all-targets --locked
npm run build
npm run deploy:dry-run
```

See [architecture](docs/ARCHITECTURE.md), [contract notes](docs/COMPATIBILITY.md), [security notes](SECURITY.md), and [third-party notices](THIRD_PARTY_NOTICES.md).
