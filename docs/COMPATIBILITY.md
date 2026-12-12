# Contract notes

The Cloudflare Worker preserves the established public tool contract:

- Exact MCP endpoint `/lunar`.
- Server identity `Lunar Calendar MCP` version `1.0.0`.
- The original ten BaZi and Zi Wei tools retain their metadata, schemas, error text and Markdown. Eleven new entries follow them in the [registry order](../README.md#tools). All 21 tools omit `outputSchema` and `structuredContent` and declare `execution.taskSupport` as `forbidden`.
- Successful calls omit `isError`; invalid inputs and domain failures return text tool errors.
- Other paths return the plain-text server information page.
- Stateless operation with no session ID or long-lived GET stream.

The Worker accepts protocol versions `2024-11-05`, `2025-03-26`, `2025-06-18`, and `2025-11-25`, advertises `2025-11-25` as the latest version, and supports `initialize`, `ping`, `tools/list`, and `tools/call`. Notifications and client responses return `202 Accepted`; MCP JSON-RPC batches are rejected.

`tests/reference_contract.rs` checks the registry and contains byte-level fingerprints of the original ten tools, representative Markdown and validation errors. `tests/multi_system_vectors.rs` exercises the new tools through the MCP dispatcher. Protocol unit tests cover lifecycle and JSON-RPC behavior. CI additionally compiles the Wasm target and performs a Wrangler dry run against the generated bundle.

## Deliberate corrections

Localized Zi Wei palace lookup uses typed palace identity instead of searching translated output with a Chinese label. Unsafe upstream calendar edges are rejected as normal tool errors: BaZi birth years are limited to `0002..=9988`, and the relevant domain adapter enforces Zi Wei and period-specific limits before invoking upstream APIs.

## Additional tools

Each new tool returns one Markdown text item ending in `边界:`. The calendar-only tools support years 0002–9998. Tools using solar longitude for the month general or an astronomical chart accept years 1900–2100. An explicit target year must be in 1900–2100. Inputs use 24-hour local civil time with minute precision.

| Tool | Input conventions |
| --- | --- |
| `qimen_chart` | `datetime` determines the term and the five-day group. Optional `yearStem` and `dayMasterStem` add lookup rows. |
| `daliuren_chart` | Omit both hour overrides for clock time, or supply one of `zhanShi` and `numberSum`. `birthYearGz` must be a valid sexagenary pair. Supply `gender` and `virtualAge` together for 行年. |
| `jinkoujue_chart` | Supply one of `difen` and `number`. The casting time remains the clock hour. Both plate tools determine the month general at UTC+8. Numbers cycle from 1 for 子 to 12 for 亥. |
| `meihua_divine` | `time` uses the lunar year's branch and the unsigned lunar month. `number` requires `num1` and `num2`. `num3` directly selects the moving line. Otherwise `includeHour` adds the supplied `hourBranch` or the hour from `datetime` when available. |
| `heluo_chart` | Automatic 三元 uses the year pillar at the instant of 立春, with the 180-year cycle anchored at 立春 in 1864. Age one starts in the civil birth year. Each yang line lasts nine years and each yin line lasts six. `targetYear` must fall in the two six-line sequences. |
| `liuyao_chart` | `coins` and `lines` accept six values from bottom to top. 6 and 9 change. `time` advances the lunar casting date with the day pillar at 23:00. The month pillar uses the actual input instant. Standalone Mei Hua retains the civil lunar date until midnight. All modes require `datetime`. |
| `astro_natal` | Coordinates are optional as a pair. Latitude is within ±66.5°, longitude within ±180° east-positive. The major aspect tolerance defaults to 6°. |
| `astro_transits` | Supply `year` or an inclusive `startDate` and `endDate` interval of at most five years. Use English body identifiers from the schema. Dense scans list the first 144 events with a count and a truncation notice. Eclipse candidates and slow-planet 1° entries and exits have separate tables. |
| `astro_firdaria_profection` | Explicit `isDayBirth` takes precedence over solar altitude. Without coordinates, the daylight approximation is 06:00 inclusive to 18:00 exclusive. The house for a target year uses age at that year's birthday. |
| `astro_relocation` | Omit `solarReturnYear` for the birth instant. With a year, solve near the anniversary and report the return in UTC. The default list contains 18 cities. A custom list accepts up to 30. |
| `vedic_dasha` | Major periods start with the birth mansion's lord. Provide `startYear` to expand subdivisions through `endYear` inclusive (default start + 5). The year difference is at most 20 or 3 with `includePratyantardasha`. Give an explicit short range for the third level. |

Western and Vedic tools use a fixed offset of −12 to +14 hours, default +8. Include any daylight-saving adjustment in the supplied offset. Firdaria and Vimshottari use 365.2425 days per year and show local handover dates. The instant of a handover belongs to the new period.

## Regression conventions

- Da Liu Ren follows [六壬大全 · 伏吟课](https://www.shidianguji.com/zh/book/SK1599/chapter/1k1lqkrn9qkne). A self-punishing first transmission switches from 干上 to 支上 or vice versa. If the next punishment repeats either transmission, the final transmission is opposite the middle one. This yields 辰 → 卯 → 子 for 乙卯 and 卯 → 子 → 午 for 丁卯, 己卯 and 辛卯.
- At 23:00 the day pillar advances. The two example times 2017-02-03 23:35 and 2026-12-12 23:30 produce 庚子 and 戊子 hours. Tests also exercise all six actual 甲 hours, including a center-palace placement.
- Zodiac labels show completed arcminutes. The numeric longitude column retains five decimal places. For the 2003-01-06 01:30 UTC+8 sample, Saturn is at 84.08591° (Gemini 24°05′). Its displayed offset from 23°47′ is 18′. The unrounded difference is 0.30258°, slightly beyond the supplied 0.30° tolerance. The independent DE440s check gives approximately 84.08594°.
- For that birth instant the supplied transit months mix exact crossings with nearby positions. The following dates use UTC+8. Tests distinguish the crossing, the stationary approach and the 1° threshold. A threshold crossing alone never counts as an exact aspect.

| Aspect | Exact crossings or stations | Other months in the supplied vectors |
| --- | --- | --- |
| Uranus trine Sun | 2023-01-16 and 2023-01-29 | Leaves 1° on 2023-03-13 |
| Neptune trine Venus | Station on 2023-07-01, about 0.52° away | Within 1° throughout June |
| Pluto conjunct Mercury | Station on 2023-10-11 | Within 1° in October |
| Neptune square Sun | 2031-05-30 and 2031-09-09 | Leaves 1° on 2031-10-16 |
| Uranus conjunct Saturn | 2031-07-02 and January 2032 | Enters 1° on 2031-12-21 |

The ephemeris unit tests include offline geocentric checkpoints derived from [JPL DE440s](https://naif.jpl.nasa.gov/pub/naif/generic_kernels/spk/planets/) at five epochs from 1900 to 2100. A numerical solver's residual measures convergence within the model. Absolute observational accuracy also depends on the series truncation and ΔT. Eclipse rows give syzygy times and latitude-based candidates. Local visibility requires additional geometry.
