# Architecture

The project has one runtime target: a Rust/WebAssembly Cloudflare Worker.

```text
Cloudflare Worker request
          │
          ▼
workers-rs fetch adapter (HTTP, Origin, CORS, bounded body, SSE)
          │
          ▼
stateless MCP/JSON-RPC dispatcher
          │
          ▼
contract + JSON Schema validation
          │
          ▼
domain dispatcher
          ├── bazi, ziwei
          ├── heluo, bazhai
          └── astro, vedic
          │
          ▼
       Markdown
```

## Responsibilities

- `src/lib.rs` exports the Worker fetch entry point.
- `src/transport/cloudflare.rs` implements the exact `/natal` route, bounded request bodies, Origin validation, CORS, and Streamable HTTP responses.
- `src/mcp/protocol.rs` owns stateless MCP/JSON-RPC dispatch and tool execution results.
- `src/contract.rs` owns server identity, route, tool order, descriptions and schema selection. `src/contract/multi.rs` builds the nine appended Draft 7 schemas.
- `src/validation.rs` validates public arguments and preserves field order in errors, including paths into arrays of objects. Each domain checks dependent fields before computation.
- `src/domain` owns calendar adaptation and Markdown rendering.

The Worker fetch adapter is the sole transport and deployment target.

## Calculation layers

- `domain/shared/datetime.rs` validates the civil fields and parent month before constructing a `SolarTime`. It keeps local time, UTC Julian days and the fixed offset separate. `ganzhi.rs` uses zero-based cycle indices and the repository's 23:00 day turnover.
- `domain/shared/hexagram.rs` stores the bottom line in bit zero and holds the 64 hexagram names. He Luo uses the birth chart and successive line changes to derive year and month charts.
- `domain/shared/ephemeris.rs` converts UT to TT for orbit evaluation and keeps sidereal rotation on UT. It combines the existing Rust solar, lunar and ΔT series with truncated lunar latitude and planetary series. An epoch shares the Earth vector and nutation across bodies. Pluto is evaluated from a Chebyshev fit to DE440 in the J2000 ecliptic and precessed to the ecliptic of date. The mean nodes and the planets are both referred to the true equinox. The angles use apparent sidereal time and the true obliquity. The Lahiri ayanamsa includes nutation, so sidereal longitudes are apparent tropical longitudes minus the ayanamsa. The observer coordinates enter only the local angle, horizon and house calculations.
- `domain/astro/transits.rs` samples each requested planet daily with a guard day at each edge. It splits trajectories at stationary points, unwraps angular differences and refines crossings within monotone arcs. A separate Newton solver finds syzygies and solar returns. Eclipse candidates use absolute lunar latitude limits of 1.55° at new moon and 1.05° at full moon.
- `domain/bazhai.rs` takes the 立春 year from the year pillar. The male life number is the year star and the female number is fifteen minus it; the center borrows 坤 for men and 艮 for women. The eight wandering-star directions come from flipping trigram lines in the 大游年 order rather than a copied table. Annual stars fly forward along the Luo Shu path from the center.
- `domain/astro/natal.rs` adds traditional essential dignities with modern rulers for the outer planets, element and mode counts, the lunar phase, the Part of Fortune and applying or separating aspects. An aspect applies when its residual shrinks under the relative speed from a two-hour central difference; residuals below 0.0005° are exact. `Angles::placidus` trisects each cusp's own semi-arc by fixed-point iteration.
- `domain/astro/progressions.rs` maps one day after birth to one year of life. Solar arc is the progressed Sun minus the natal Sun and moves every natal point; the directed MC moves along the ecliptic and the ASC is recomputed from its right ascension. One snapshot function serves the summary, the target-day aspects and the event search, so all three use the same directed angles. Exact dates come from five-day samples split at the stations of each progressed planet, so every window is monotone: a sign change without a ±180° wrap is refined by bisection on fresh snapshots, and zero residuals count only at the left end of the half-open year.
- `domain/vedic/natal.rs` subtracts the Lahiri ayanamsa from the tropical positions and uses whole-sign houses from the sidereal ascendant. The Navamsa counts 3°20' parts continuously from Aries. Dignities follow BPHS; the Moon and Mercury are exalted only before their moolatrikona degrees.
- `domain/vedic/mod.rs` derives the first period start from the fraction already elapsed in the birth mansion. Each subdivision uses its full parent period before filtering for overlap. Both date-based period systems use 365.2425 days per year.
- `domain/shared/markdown.rs` contains the original BaZi table and cell formatting. Each new report ends with a scope note. Calculations use request inputs and compiled tables only, with no system clock, filesystem, network lookup or native ephemeris binding.

## Build and deployment boundary

`worker-build` runs in GitHub Actions and produces `build/index.js`, `build/index_bg.wasm`, and their support modules. `wrangler.jsonc` points directly at `build/index.js` and deliberately has no custom `build.command`. Consequently, `wrangler deploy` only bundles and uploads the already-built artifact; Cloudflare does not install Rust or compile the project.

The deployment workflow runs build and deploy as consecutive steps in one job so the exact generated files are what Wrangler uploads.

## Dependencies

- `tyme4rs 1.5.0`: BaZi and sexagenary-calendar arithmetic.
- `iztro 0.9.0`: Zi Wei natal and horoscope facts.
- `jsonschema 0.48.0`: input validation.
- `worker` and `worker-macros 0.8.5`: Cloudflare Worker bindings and fetch entry point.
- `worker-build 0.8.5`: deployable Worker bundle generation in CI.
- Wrangler 4.112.0: local runtime and deployment.
