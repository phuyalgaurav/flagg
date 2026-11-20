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

Open http://127.0.0.1:3000. Pricing reads Django's catalog and shows checkout buttons when sandbox wallets are configured. The account area offers order recovery and printable receipts for verified payments, including payments later refunded.

## CI and delivery

GitHub Actions checks the website build, Django migrations and PostgreSQL-backed tests. After main passes, GitHub advances `deploy/backend`. The VPS reads that branch with a repository-scoped read-only deploy key. The deployment timer stages the revision, makes a database backup before changing the schema, migrates, restarts Django, and checks readiness. It restores the previous application if the new one fails readiness. Database migrations need to remain compatible with the previous application during rollout.

To enable Vercel delivery, set GitHub repository variables `VERCEL_PROJECT_ID` and `VERCEL_ORG_ID` and the Actions secret `VERCEL_TOKEN`. The project is linked to the `web/` directory for CLI deployment. Set `FLAGG_SITE_ORIGIN`, `FLAGG_BACKEND_ORIGIN`, and the server-only `FLAGG_BACKEND_EDGE_TOKEN` in Vercel production settings. Use the same site origin in Django and Caddy and the same secret in Vercel and Caddy. The CI production job deploys the checked main revision.

The GVPS files in `deploy/gvps/` target Ubuntu 24.04. Django, PostgreSQL and the Caddy gateway share a 2 GiB systemd slice, and Django and PostgreSQL use local listeners. Caddy presents HTTPS on the Azure DNS name. The public readiness route is `/platform/readyz`. Account and checkout traffic passes through the authenticated website proxy. The systemd deploy log is available with `journalctl -u flagg-deploy`.

Google OAuth needs a client with `<FLAGG_SITE_ORIGIN>/platform/oauth/google/login/callback/` registered as a redirect URI. Wallet checkout uses sandbox credentials. Configure those settings in `/etc/flagg/backend.env` on the backend host.
