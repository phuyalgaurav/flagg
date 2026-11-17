import { createServerClient } from "@supabase/ssr";
import { type NextRequest, NextResponse } from "next/server";
import { getSessionCookieOptions, getSupabaseConfig } from "@/lib/supabase/config";

export async function proxy(request: NextRequest) {
  let response = NextResponse.next({ request });
  const config = getSupabaseConfig();
  if (config) {
    const supabase = createServerClient(config.url, config.key, {
      cookieOptions: getSessionCookieOptions(),
      cookies: {
        getAll: () => request.cookies.getAll(),
        setAll(cookiesToSet, headers) {
          for (const { name, value } of cookiesToSet) {
            request.cookies.set(name, value);
          }
          const nextResponse = NextResponse.next({ request });
          for (const cookie of response.cookies.getAll()) {
            nextResponse.cookies.set(cookie);
          }
          for (const { name, value, options } of cookiesToSet) {
            nextResponse.cookies.set(name, value, options);
          }
          for (const [key, value] of Object.entries(headers ?? {})) {
            nextResponse.headers.set(key, value);
          }
          response = nextResponse;
        },
      },
    });

    // Refresh before rendering or probing a protected route. Ownership remains
    // enforced inside the route and at the database.
    await supabase.auth.getClaims();
  }
  response.headers.set("Cache-Control", "private, no-store");
  return response;
}

export const config = {
  matcher: ["/account/:path*", "/checkout/:path*", "/auth/sign-in"],
};
