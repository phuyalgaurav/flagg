import { type NextRequest, NextResponse } from "next/server";
import { getSessionCookieOptions, getSiteOrigin } from "@/lib/supabase/config";
import { authCallbackPath, authReturnCookie, safeReturnPath } from "@/lib/supabase/redirect";
import { createClient } from "@/lib/supabase/server";

function redirectPrivate(url: URL) {
  const response = NextResponse.redirect(url, 303);
  response.headers.set("Cache-Control", "private, no-store");
  response.cookies.set(authReturnCookie, "", {
    ...getSessionCookieOptions(),
    path: authCallbackPath,
    maxAge: 0,
    expires: new Date(0),
  });
  return response;
}

export async function GET(request: NextRequest) {
  const origin = getSiteOrigin();
  if (!origin) {
    return new NextResponse("Account sign-in is currently unavailable.", {
      status: 503,
      headers: { "Cache-Control": "private, no-store" },
    });
  }

  const parameters = request.nextUrl.searchParams;
  const next = safeReturnPath(request.cookies.get(authReturnCookie)?.value);
  const failure = new URL("/auth/sign-in", origin);
  failure.searchParams.set("next", next);
  failure.searchParams.set("error", "callback");

  const code = parameters.get("code");
  if (parameters.has("error") || !code || code.length > 1024) {
    return redirectPrivate(failure);
  }

  const supabase = await createClient({ writableCookies: true });
  if (!supabase) return redirectPrivate(failure);

  const { data, error } = await supabase.auth.exchangeCodeForSession(code);
  if (error || !data.session || !data.user || data.user.is_anonymous) {
    return redirectPrivate(failure);
  }

  return redirectPrivate(new URL(next, origin));
}
