# Flagg platform

The Next.js website and Django application backend share this repository. Django owns Google sign-in, browser sessions, wallet orders, and pass access. The website forwards account and checkout requests to Django through the public website origin.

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

GitHub Actions checks the website build, Django migrations and PostgreSQL-backed tests. After main passes, GitHub advances `deploy/backend`, the shared production release branch. The VPS reads that branch with a repository-scoped read-only deploy key. The deployment timer stages the revision, makes a database backup before changing the schema, migrates, restarts Django, and checks readiness. It restores the previous application if the new one fails readiness. Database migrations need to remain compatible with the previous application during rollout.

Vercel tracks `deploy/backend` for production and builds the GitHub-connected Next.js app from `web/`. Configure `FLAGG_BACKEND_ORIGIN` for the HTTPS gateway and leave Vercel system variables enabled. The backend validates Vercel's team-scoped OIDC token and accepts only the named production project. Set `FLAGG_VERCEL_TEAM_SLUG` and `FLAGG_VERCEL_PROJECT_NAME` in Django's service environment. Use the production site hostname in Caddy and `FLAGG_SITE_ORIGIN` in Django.

The GVPS files in `deploy/gvps/` target Ubuntu 24.04. Django, PostgreSQL and the Caddy gateway share a 2 GiB systemd slice, and Django and PostgreSQL use local listeners. Caddy presents HTTPS on the Azure DNS name. The public readiness route is `/platform/readyz`. Account and checkout traffic passes through the authenticated website proxy. The systemd deploy log is available with `journalctl -u flagg-deploy`.

The `flagg-database-backup.timer` creates daily PostgreSQL archives for the platform and routing controller under `/var/backups/flagg/daily`. Each dated directory contains the pair of dumps and a checksum file. The service validates the archive structure before publishing the directory and retains about two weeks on the VPS. Verify checksums and restore first into separate, empty PostgreSQL databases before performing a recovery. Preserve the routing sequence, signing key, and relay journals across recovery. Maintain a separately protected off-host copy for recovery from loss of the VPS.

Google OAuth needs a client with `<FLAGG_SITE_ORIGIN>/platform/oauth/google/login/callback/` registered as a redirect URI. Payment provider credentials and the checkout environment are configured in `/etc/flagg/backend.env` on the backend host. See the [payment provider settings](backend/README.md#payment-providers).
