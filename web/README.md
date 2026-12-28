# Flagg project archive

This single-page Next.js site explains why Flagg ended and distributes the MIT-licensed routing source. It has no backend or environment requirements.

With Node 24 and pnpm 10, run `pnpm install --frozen-lockfile` and `pnpm dev`. Open http://127.0.0.1:3000. For production checks run `pnpm build` followed by `pnpm typecheck`.

From the repository root, rebuild the source download with `python3 scripts/package-routing.py`. Extract `web/public/flagg-routing.zip` into a temporary directory and run `go test ./...` inside the extracted flagg-routing folder before release.
