# Flagg technical specifications v4.2

The seven specifications define how to deliver the player experience behind **Stay in the fight**. Each starts with the player outcome and retains the engineering and release criteria needed to support it.

Rebuilt on 29 November 2026 for the live free-hour website release and the existing Windows design handoff. See the [changelog](../../CHANGELOG.md) for the production commit and verification. The shared product values remain in the v4.1 product contract. The [current index](../../CURRENT.md) links the source, compiled PDFs and bundle. The [Windows Figma package](../../design/windows/README.md) provides the screen and interaction references.

| Document | Coverage |
| --- | --- |
| [Windows Frontend](01-Windows-Frontend.tex) | Rust foundation, native service and driver target, identity, game scope, measurement, and release acceptance |
| [React Native Mobile](02-React-Native-Mobile.tex) | Shared app, Android package scope, iOS destination scope, permissions, purchasing, and device acceptance |
| [Backend and Control Plane](03-Backend-Control-Plane.tex) | Django and Go ownership, PostgreSQL, wallet verification, device credentials, admission, free time, and shared match endpoint API |
| [Routing and VPS Operations](04-Routing-VPS-Operations.tex) | Current relay inventory, signed profiles, destination refresh, WireGuard, nftables, route selection, monitoring, and recovery |
| [Website Engineering](05-Website.tex) | Vercel and Next.js, Google login, authoritative checkout and account status, design integration and verification |
| [UI and UX](06-UI-UX.tex) | Figma handoff, mandatory real game images, named character hero composition, asset provenance, accessibility, and state design |
| [Player Analytics](07-Player-Analytics.tex) | Signed-in Home, session reports, paired probe metrics, aggregation, APIs, privacy and release acceptance |

## Rebuild

Run from the project root with Python 3, pdfLaTeX and Poppler's pdfunite.

```sh
python3 docs/specifications/production-v4/build_specs.py
```

The generator writes standalone LaTeX sources, the unified master, seven standalone PDFs, a combined copy and a source-and-PDF ZIP. Sections for backend, routing, website, UI/UX and analytics are authored under `sections/`. Windows and mobile are authored in the generator. The unified source uses those same bodies. The deployment evidence in the documents is dated.
