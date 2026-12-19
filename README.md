# Flagg

**Stay in the fight.** Flagg looks for faster paths to supported game servers. Players get their first hour of optimized play free and can pick a prepaid pass when they want more time. The [product positioning](docs/product/POSITIONING.md) connects the offer to what the apps can measure and prove.

Flagg's website, Django control plane, routing services, Windows and mobile clients, and product specifications live in this repository.

| Directory | Component |
| --- | --- |
| [web](web/README.md) | Next.js marketing site and authenticated gateway |
| [backend](backend/README.md) | Django accounts, checkout, administration, and player reports |
| [routing](routing/README.md) | Go routing control plane and relay services |
| [apps/desktop](apps/desktop/README.md) | Rust Windows client |
| [apps/mobile](apps/mobile/README.md) | React Native Android and iOS client |
| [docs](docs/CURRENT.md) | Engineering specs, product contract, design, downloads, and archives |
| [deploy](deploy/gvps/) | GVPS deployment and operations |
| [scripts](scripts/) | Shared consistency checks and artifact tooling |

The website forwards account and checkout requests to Django through the public website origin. Each component keeps its own toolchain and lockfile.

## Development

Run Django from `backend/` with Python 3.12 or 3.13 and uv.

```sh
uv sync --locked
cp .env.example .env
uv run --locked --env-file .env python manage.py migrate
uv run --locked --env-file .env python manage.py createsuperuser
uv run --locked --env-file .env python manage.py runserver 127.0.0.1:8000
```

Run Next.js from `web/` with Node 24 and pnpm.

```sh
pnpm install --frozen-lockfile
pnpm dev
```

Open http://127.0.0.1:3000. Pricing reads Django's catalog and shows checkout buttons when providers are configured for the active environment. The account area offers order recovery and printable receipts for verified payments, including payments later refunded.

## CI and delivery

[Flagg CI](.github/workflows/ci.yml) runs on allowlisted paths pushed to `main` in `phuyalgaurav/flagg`. It tests each affected component with read-only GitHub permissions and ephemeral runners. Changes to the shared contract also check Django, the website, and the generated snapshots. Other branches, tags, pull requests, manual dispatches, and unrelated paths have no CI trigger. The original [application deployment files](deploy/gvps/) and [routing deployment files](routing/deploy/) are retained for operators.

Vercel builds `web/` from `deploy/backend`, and GVPS stages Django from the same branch. The repository owner advances that branch explicitly, using a reviewed commit already on `main` after its relevant checks pass. Compare the proposed release to the current release and advance the branch only for website or backend changes. Vercel build settings and the web configuration restrict Git builds to the production release branch.

The Django service accepts Vercel's team-scoped OIDC token from the named production project. Set `FLAGG_VERCEL_TEAM_SLUG` and `FLAGG_VERCEL_PROJECT_NAME` in Django's service environment. Use the production site hostname in Caddy and `FLAGG_SITE_ORIGIN` in Django. Deployments must keep migrations compatible with the previous application during rollout.

The GVPS files in `deploy/gvps/` target Ubuntu 24.04. Django, PostgreSQL and the Caddy gateway share a 2 GiB systemd slice, and Django and PostgreSQL use local listeners. Caddy presents HTTPS on the Azure DNS name. The public readiness route is `/platform/readyz`. Account and checkout traffic passes through the authenticated website proxy. The systemd deploy log is available with `journalctl -u flagg-deploy`.

The `flagg-database-backup.timer` creates daily PostgreSQL archives for the platform and routing controller under `/var/backups/flagg/daily`. Each dated directory contains the pair of dumps and a checksum file. The service validates the archive structure before publishing the directory and retains about two weeks on the VPS. Verify checksums and restore first into separate, empty PostgreSQL databases before performing a recovery. Preserve the routing sequence, signing key, and relay journals across recovery. Maintain a separately protected off-host copy for recovery from loss of the VPS.

Google OAuth needs a client with `<FLAGG_SITE_ORIGIN>/platform/oauth/google/login/callback/` registered as a redirect URI. Payment provider credentials and the checkout environment are configured in `/etc/flagg/backend.env` on the backend host. See the [payment provider settings](backend/README.md#payment-providers).
