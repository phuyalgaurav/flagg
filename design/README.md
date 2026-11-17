# Flagg UI design · Night Shift

Open `preview/Flagg-Design-Preview.html` in a browser for the offline prototype. The prototype opens on the iOS first-launch flow. Select Android or Windows to review their first launch, returning sign-in, purchase or access recovery branches. The game cards change selection. The Appearance screens include Night Shift, Midnight, Ember, Arcade, and custom-color examples. Start a route check to see its permission, measuring and ready screens. The design also includes direct connection, interrupted sessions, history, settings, native purchase restoration and the website purchase flow. All ping readings, checkout amounts and orders in the prototype are examples.

## Open editable screens in Figma Design

1. Extract `Flagg-Figma-Design-Kit.zip` if using the download. Sign into the Figma desktop app and open a blank **Figma Design** file.
2. In **Plugins → Development → Import plugin from manifest**, choose `figma-plugin/manifest.json`.
3. Run **Flagg Design Kit**. It creates a linked Start Here index, six numbered design pages, named flow sections, editable frames, native styles, and reusable components. Select a page and use **Present** to start its flow.

The plugin runs locally with network access disabled. Import into a blank file. Rerunning resumes the generated Flagg pages and reconnects the prototype frames. If Figma requires a development plugin ID issued to your account, use **Plugins → Development → New plugin** to generate a manifest and copy its `id` into the included manifest. See [Figma's official import instructions](https://help.figma.com/hc/en-us/articles/38457121114263-Create-a-Figma-Design-plugin-with-the-Figma-MCP-server-and-agentic-tools).

Individual SVG artboards are in `preview/artboards/` and can also be dragged into Figma. Use the plugin to preserve native text and prototype links. The package is prepared for Figma Design. The editable canvas is [Flagg — Product Design](https://www.figma.com/design/uqmZd5X10EMsQRLyTsuTFC/Flagg-%E2%80%94-Product-Design?node-id=0-1).

## Rebuild

`node build.mjs` rebuilds the offline prototype, SVG artboards and the bundled Figma plugin from `src/`.


## Free hour and access

Each account has one 60-minute allowance. Only active optimized routing consumes it. Direct play, setup and route checks preserve the balance. A paid pass takes priority. The free-hour flows cover the picker, permission, route measurement, connected state, paused balance, five-minute warning and exhausted paywall. Canceling checkout after exhaustion returns to that same paywall.

The native `Flagg-Product-Design.fig` export contains the updated design. Figma Desktop reported a cloud sync problem during export. The downloadable file is a saved native copy. Server-enforced metering and relay cutoff are defined in specification v3.1.
