# Contract notes

The Cloudflare Worker exposes this public contract. The project was renamed from `rs-mcp-lunar`; the endpoint was `/lunar` and the server identity `Lunar Calendar MCP` before the rename, so existing clients must update their URL.

- Exact MCP endpoint `/natal`.
- Server identity `Natal Chart MCP` version `1.0.0`.
- The original ten BaZi and Zi Wei tools retain their metadata, schemas and error text. Their Markdown is unchanged except for the corrections listed below, which affect `bazi_structure`, `bazi_timeline`, `bazi_period_detail`, `ziwei_scope_detail` and `ziwei_topic_context`. Among the other earlier tools, `astro_natal` gained two optional inputs, more output sections and new description text. `heluo_chart` and `vedic_dasha` changed description text only. All astronomical outputs moved slightly with the precision changes noted below. Nine further entries follow them in the [registry order](../README.md#tools). All 19 tools omit `outputSchema` and `structuredContent` and declare `execution.taskSupport` as `forbidden`.
- Successful calls omit `isError`; invalid inputs and domain failures return text tool errors.
- Other paths return the plain-text server information page.
- Stateless operation with no session ID or long-lived GET stream.

The Worker accepts protocol versions `2024-11-05`, `2025-03-26`, `2025-06-18`, and `2025-11-25`, advertises `2025-11-25` as the latest version, and supports `initialize`, `ping`, `tools/list`, and `tools/call`. Notifications and client responses return `202 Accepted`; MCP JSON-RPC batches are rejected.

`tests/reference_contract.rs` checks the registry and contains byte-level fingerprints of the original ten tools, representative Markdown and validation errors. Re-pin a fingerprint only for an intended output change. `tests/multi_system_vectors.rs` exercises the new tools through the MCP dispatcher. Protocol unit tests cover lifecycle and JSON-RPC behavior. CI additionally compiles the Wasm target and performs a Wrangler dry run against the generated bundle.

## Deliberate corrections

- BaZi period shensha judge 魁罡, 阴差阳错 and 十恶大败 on the period pillar itself. The reference copied the natal day pillar's result into every period row.
- BaZi relations, including `bazi_structure`, include the four stem clashes 甲庚, 乙辛, 丙壬 and 丁癸. Period rows also report 自刑 when a period branch repeats a natal 辰, 午, 酉 or 亥.
- `ziwei_scope_detail` adds a table of where the layer's four transformations land, by natal palace and by layer palace.
- In `ziwei_topic_context`, the yearly star column now reads the yearly palace, matching the yearly palace and transformation columns in the same row.

Localized Zi Wei palace lookup uses typed palace identity instead of searching translated output with a Chinese label. Unsafe upstream calendar edges are rejected as normal tool errors: BaZi birth years are limited to `0002..=9988`, and the relevant domain adapter enforces Zi Wei and period-specific limits before invoking upstream APIs.

## Additional tools

Each new tool returns one Markdown text item ending in `边界:`. The calendar-only tools support years 0002–9998. Tools using an astronomical chart accept years 1900–2100. An explicit target year must be in 1900–2100. Inputs use 24-hour local civil time with minute precision.

| Tool | Input conventions |
| --- | --- |
| `heluo_chart` | Automatic 三元 uses the year pillar at the instant of 立春, with the 180-year cycle anchored at 立春 in 1864. Age one starts in the civil birth year. Each yang line lasts nine years and each yin line lasts six. `targetYear` must fall in the two six-line sequences. |
| `bazhai_mingua` | The birth year changes at 立春. `targetYear` adds the annual nine-palace chart and the twelve monthly center stars, starting at the 寅 month. |
| `astro_natal` | Coordinates are optional as a pair. Latitude is within ±66.5°, longitude within ±180° east-positive. The major aspect tolerance defaults to 6°. `houseSystem` is `whole_sign` or `placidus`; Placidus requires coordinates. `includeMinorAspects` adds 30°, 45°, 135° and 150° at 2°. The node opposition and axis-to-axis pairs are omitted. |
| `astro_transits` | Supply `year` or an inclusive `startDate` and `endDate` interval of at most five years. Use English body identifiers from the schema. Dense scans list the first 144 events with a count and a truncation notice. Eclipse candidates and slow-planet 1° entries and exits have separate tables. |
| `astro_progressions` | `targetDate` must not precede the local birth date. The snapshot uses the later of local noon on that date and the birth instant. Exact aspects are listed for the civil year of `targetDate`, in the half-open interval from the later of local 1 January and birth to the next local 1 January, with dates truncated to the local day. Crossings are found on five-day samples, split at the stations of each progressed planet, and refined by bisection, so a fast directed ASC at high latitude or a double crossing around a station is not skipped. Retrograde motion in the natal, Vedic and progressed tables uses a two-hour central difference. Exact aspects run from progressed Sun through Pluto and solar-arc points to natal Sun through Pluto and, with coordinates, ASC and MC. A progressed Jupiter through Pluto is not compared with its own natal degree. The solar-arc Sun equals the progressed Sun and is listed only as progressed. When the arc reaches 60°, 90°, 120° or 180°, every directed point except the ASC aspects its own origin at once; that is listed as a single arc row. |
| `astro_firdaria_profection` | Explicit `isDayBirth` takes precedence over solar altitude. Without coordinates, the daylight approximation is 06:00 inclusive to 18:00 exclusive. The house for a target year uses age at that year's birthday. |
| `astro_relocation` | Omit `solarReturnYear` for the birth instant. With a year, solve near the anniversary and report the return in UTC. The default list contains 18 cities. A custom list accepts up to 30. |
| `vedic_natal` | The Lagna, houses and the house table require coordinates. Retrograde motion is judged on sidereal longitudes. Rahu and Ketu are the mean nodes and carry no dignity. The atmakaraka is the highest degree in sign among the seven planets. |
| `vedic_dasha` | Major periods start with the birth mansion's lord. Provide `startYear` to expand subdivisions through `endYear` inclusive (default start + 5). The year difference is at most 20 or 3 with `includePratyantardasha`. Give an explicit short range for the third level. |

Against Swiss Ephemeris 2.10 (Moshier) over 40 random charts in 1901–2099, the largest differences were below 0.0015° for the Sun through Pluto, 0.00003° for the mean node and 0.0006° for the sidereal ascendant. The Moon agrees within 0.0006° before 2025. Later dates diverge by up to about 0.01° by 2090 because the two libraries extrapolate ΔT differently, which is a real uncertainty in the Earth's future rotation. The Lahiri ayanamsa agrees within 0.2″.

Western and Vedic tools use a fixed offset of −12 to +14 hours, default +8. Include any daylight-saving adjustment in the supplied offset. Firdaria and Vimshottari use 365.2425 days per year and show local handover dates. The instant of a handover belongs to the new period.

## Regression conventions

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
