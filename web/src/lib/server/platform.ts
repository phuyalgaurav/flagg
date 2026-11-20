import "server-only";

function readOrigin(value: string): URL {
  const url = new URL(value);
  if (!["https:", "http:"].includes(url.protocol) || url.href !== url.origin + "/") {
    throw new Error("Configure the Flagg site and backend with an HTTP(S) origin.");
  }
  return url;
}

export const backend = readOrigin(process.env.FLAGG_BACKEND_ORIGIN ?? "http://127.0.0.1:8000");
const vercelHost = process.env.VERCEL_PROJECT_PRODUCTION_URL;
export const site = readOrigin(process.env.FLAGG_SITE_ORIGIN ?? (vercelHost ? "https://" + vercelHost : "http://127.0.0.1:3000"));

export function platformHeaders() {
  const headers = new Headers({
    "x-forwarded-host": site.host,
    "x-forwarded-proto": site.protocol.slice(0, -1),
  });
  const token = process.env.FLAGG_BACKEND_EDGE_TOKEN;
  if (token) headers.set("x-flagg-edge-token", token);
  return headers;
}
