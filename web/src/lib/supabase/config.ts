function parseHttpOrigin(value: string | undefined): URL | null {
  if (!value) return null;

  try {
    const url = new URL(value);
    const isLoopback = ["localhost", "127.0.0.1", "[::1]"].includes(url.hostname);
    const isAllowedProtocol =
      url.protocol === "https:" || (isLoopback && url.protocol === "http:");

    if (
      !isAllowedProtocol ||
      url.username ||
      url.password ||
      url.pathname !== "/" ||
      url.search ||
      url.hash
    ) {
      return null;
    }

    return url;
  } catch {
    return null;
  }
}

export function getSiteOrigin(): URL | null {
  return parseHttpOrigin(process.env.NEXT_PUBLIC_SITE_URL);
}

function isAnonKey(key: string): boolean {
  try {
    const [header, payload, signature, extra] = key.split(".");
    if (!header || !payload || !signature || extra !== undefined) return false;

    const claims: unknown = JSON.parse(
      atob(payload.replace(/-/g, "+").replace(/_/g, "/")),
    );
    return (
      typeof claims === "object" &&
      claims !== null &&
      "role" in claims &&
      claims.role === "anon"
    );
  } catch {
    return false;
  }
}

export function getSupabaseConfig() {
  const url = parseHttpOrigin(process.env.NEXT_PUBLIC_SUPABASE_URL);
  const key =
    process.env.NEXT_PUBLIC_SUPABASE_PUBLISHABLE_KEY ||
    process.env.NEXT_PUBLIC_SUPABASE_ANON_KEY;
  if (!url || !key || (!key.startsWith("sb_publishable_") && !isAnonKey(key))) {
    return null;
  }

  return { url: url.origin, key };
}

export function getSessionCookieOptions() {
  return {
    path: "/",
    sameSite: "lax" as const,
    httpOnly: true,
    secure: getSiteOrigin()?.protocol === "https:",
  };
}
