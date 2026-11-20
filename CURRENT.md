# Flagg current specifications v4.2

Engineering revision dated 20 November 2026. The [product contract](product/contract.json) supplies shared product values. The [consistency audit](docs/CONSISTENCY-AUDIT.md) records reconciled decisions and verification.

## Engineering documents

- [Full product engineering PDF](output/pdf/Flagg-Full-Product-Specification.pdf) and [master LaTeX source](flagg-specification/main.tex).
- [Combined six-document PDF](output/pdf/Flagg-Production-Technical-Specifications-v4.2.pdf) and [complete source and PDF bundle](output/Flagg-Technical-Specifications-v4.2-TeX-and-PDF.zip).
- [Windows](output/pdf/production-v4/01-Windows-Frontend.pdf), [React Native mobile](output/pdf/production-v4/02-React-Native-Mobile.pdf), [Backend and control plane](output/pdf/production-v4/03-Backend-Control-Plane.pdf), [Routing and VPS operations](output/pdf/production-v4/04-Routing-VPS-Operations.pdf), [Website](output/pdf/production-v4/05-Website.pdf), and [UI/UX](output/pdf/production-v4/06-UI-UX.pdf).
- [Source directory and rebuild workflow](flagg-specification/production-v4/README.md).

## Product and deployment

Windows uses Rust. Android and iOS share React Native with platform-specific native routing planned. Next.js is deployed on Vercel. Django on gvps owns Google sign-in, account and commerce, and match observation and review. Go owns route discovery, session admission, usage and relay leases. Each service uses its own PostgreSQL database. Bengaluru is a live relay and Singapore is a separate planned egress location. The game-server region is independent of the relay location.

A reviewed endpoint from one player's captures is shared with all eligible new sessions for the same routing profile. Relay queries Django for current reviewed endpoints, checks the approved network and port scope, and publishes bounded snapshots. Active sessions keep their admitted target set. The production observation log was empty when reviewed on 20 November. Native match collection and live match-derived routing remain release gates.

Website passes are NPR 149 for 7 days, NPR 299 for 30 days and NPR 999 for 180 days, with manual renewal. One lifetime allowance of 3600 seconds is shared across three registered devices with one optimized session at a time. Setup, measurement and direct play preserve the balance. Provider availability follows the active merchant configuration, including Fonepay QR through CellPay when enabled.

## Design references

The [UI/UX specification](output/pdf/production-v4/06-UI-UX.pdf) requires real publisher artwork or permitted screenshots for game depictions. It specifies the five-character homepage hero, provenance and rights, Figma delivery, responsive crops and acceptance. [Flagg Product Design](https://www.figma.com/design/uqmZd5X10EMsQRLyTsuTFC/Flagg-Product-Design?node-id=33-39) is the design reference.

The [brand kit](output/design/Flagg-Brand-Kit.zip), [clickable design-state prototype](design/preview/Flagg-Design-Preview.html), [visual review](output/pdf/Flagg-Expanded-UI-Review.pdf), and [editable product UI](output/design/Flagg-Expanded-Product-UI.zip) are the existing design artifacts. The earlier [v4.1 design and engineering bundle](output/Flagg-Current-v4.1.zip) and the [v3.1 master](archive/specification-v3.1/main.tex) are historical snapshots. Older market and financial studies are dated research.

## Rebuild

```sh
python3 flagg-specification/production-v4/build_specs.py
node scripts/check-consistency.mjs
```

Use Python 3, pdfLaTeX and Poppler. The design prototype has a separate [build workflow](design/README.md).
