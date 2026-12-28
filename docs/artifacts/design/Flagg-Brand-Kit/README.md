# Flagg brand kit

The forward-leaning F and short trailing stroke suggest a faster path. The custom wordmark is outlined, so using it requires zero font installation.

- **Vector** includes editable SVG, vector PDF and EPS for the lockup, badge and wordmark. Each is provided for dark and light surfaces, in solid white and in solid black.
- **Raster** includes transparent PNG and WebP plus background-matched JPEG exports of each vector variant.
- **Icons** includes browser and Windows ICO, macOS ICNS, an opaque 1024 px store icon, an Apple touch icon, maskable 192 and 512 px PNGs, and separate Android adaptive layers.
- **Social** includes a 1200 × 630 card in SVG, PNG, WebP and JPEG.

Use the lockup for page and document headers. Use the badge when only a small square is available. Keep an empty area around the artwork at least one-quarter of the badge width. Use the badge at 16 px or larger and the full lockup at 24 px high or larger. The brand colors are Flagg Lime `#D8FB55`, Graphite `#101113` and Silver `#EEF0F3`.

## Source

The master artwork lives in `docs/design/src/brand.js`. Run `pnpm install --frozen-lockfile` and `pnpm build` in `docs/design` to rebuild. The export uses Resvg, Pillow, ReportLab and macOS iconutil for the ICNS file.
