# Third-party notices

The project uses compatibility data from the MIT-licensed projects below and numerical data for its Rust ephemeris.

## Astronomical data and methods

- The selected VSOP87D terms in `src/domain/shared/ephemeris/vsop.rs` are from P. Bretagnon and G. Francou, *Planetary theories in rectangular and spherical variables. VSOP87 solutions*, Astronomy & Astrophysics 202 (1988), 309–315. The [archived numerical series](https://github.com/ctdk/vsop87) provide longitude, latitude and radius in the ecliptic of date. The file header records the truncation rule.
- The lunar latitude series follows Jean Meeus, *Astronomical Algorithms*, second edition, table 47.B. Pluto uses the periodic approximation in [Paul Schlyter, Computing planetary positions, section 14](https://stjarnhimlen.se/comp/ppcomp.html#14).
- Reference positions used by tests were computed from the [JPL DE440s planetary ephemeris](https://naif.jpl.nasa.gov/pub/naif/generic_kernels/spk/planets/), Park et al. (2021). The Worker ships no JPL kernel.

## taibu-core 3.4.0

Source archive: <https://registry.npmjs.org/taibu-core/-/taibu-core-3.4.0.tgz>

Locked SHA-512 integrity: `sha512-4gg1rlIGxaeLXKMIM9TD2vG/WP8gbJP6VR7l49a2NTQe7G7iTOlR6lM2jymtJRryynQ7DT971ZofjcsHbmztog==`

The table-driven BaZi shensha compatibility data in `src/domain/bazi/shensha.rs` is derived from `taibu-core/data/shensha`.

MIT License

Copyright (c) 2026 hhszzzz

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

## iztro 2.5.8

Source archive: <https://registry.npmjs.org/iztro/-/iztro-2.5.8.tgz>

Locked SHA-512 integrity: `sha512-kgyyvxdSEvgJxi6zvHpvzGbXZLGXCdhTHYK2Pe/sRdBIQ7RfCArvupmg2ChUMQCSQGomW7XCI0gWwUuKJwPENg==`

The six-language Zi Wei Dou Shu compatibility tables and upstream star-order metadata in `src/domain/ziwei` are derived from `iztro`.

MIT License

Copyright (c) 2023 All Contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
