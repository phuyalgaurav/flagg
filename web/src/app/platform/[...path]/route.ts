import { backend, platformHeaders } from "@/lib/server/platform";

const requestHeaders = ["cookie", "content-type", "origin", "referer", "accept", "accept-language", "x-csrftoken"];
const responseHeaders = [
  "allow", "cache-control", "content-type", "cross-origin-opener-policy", "location",
  "referrer-policy", "strict-transport-security", "vary", "x-content-type-options", "x-frame-options",
];
const bodyLimit = 16 * 1024;

async function formBody(request: Request) {
  const reader = request.body?.getReader();
  if (!reader) return undefined;
  const buffer = new Uint8Array(bodyLimit);
  let offset = 0;
  try {
    for (;;) {
      const { value, done } = await reader.read();
      if (done) return buffer.slice(0, offset);
      if (offset + value.length > bodyLimit) throw new RangeError("Form is too large.");
      buffer.set(value, offset);
      offset += value.length;
    }
  } finally {
    await reader.cancel().catch(() => undefined);
  }
}

async function forward(request: Request) {
  const incoming = new URL(request.url);
  const destination = new URL(backend);
  destination.pathname = incoming.pathname;
  destination.search = incoming.search;
  try {
    const headers = await platformHeaders();
    for (const name of requestHeaders) {
      const value = request.headers.get(name);
      if (value !== null) headers.set(name, value);
    }
    if (request.method === "GET" && incoming.pathname === "/platform/api/v1/auth/desktop/access/") {
      const authorization = request.headers.get("authorization");
      if (authorization && /^Bearer frt1_[A-Za-z0-9_-]{43}$/.test(authorization)) {
        headers.set("authorization", authorization);
      }
    }
    const response = await fetch(destination, {
      method: request.method,
      headers,
      body: request.method === "POST" ? await formBody(request) : undefined,
      cache: "no-store",
      redirect: "manual",
      signal: AbortSignal.timeout(12_000),
    });
    const result = new Headers({ "cache-control": "no-store" });
    for (const name of responseHeaders) {
      const value = response.headers.get(name);
      if (value !== null) result.set(name, value);
    }
    for (const cookie of response.headers.getSetCookie()) result.append("set-cookie", cookie);
    return new Response(response.body, { status: response.status, headers: result });
  } catch (error) {
    if (error instanceof RangeError) return new Response("Form is too large.", { status: 413 });
    return new Response("The Flagg account service is unavailable.", { status: 503 });
  }
}

export const GET = forward;
export const POST = forward;
