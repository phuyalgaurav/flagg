"use server";

import { cookies } from "next/headers";
import { redirect } from "next/navigation";
import { getSessionCookieOptions, getSiteOrigin, getSupabaseConfig } from "@/lib/supabase/config";
import { authCallbackPath, authReturnCookie, safeReturnPath } from "@/lib/supabase/redirect";
import { createClient } from "@/lib/supabase/server";

export async function signInWithGoogle(form: FormData) {
  const next = safeReturnPath(form.get("next"));
  const failure = (reason: string) =>
    `/auth/sign-in?${new URLSearchParams({ next, error: reason })}`;
  const origin = getSiteOrigin();
  const config = getSupabaseConfig();
  const supabase = await createClient({ writableCookies: true });
  if (!origin || !config || !supabase) {
    redirect(failure("configuration"));
  }

  const { data, error } = await supabase.auth.signInWithOAuth({
    provider: "google",
    options: {
      redirectTo: new URL(authCallbackPath, origin).href,
      skipBrowserRedirect: true,
      queryParams: { prompt: "select_account" },
    },
  });

  if (error || !data.url) redirect(failure("oauth"));

  const providerUrl = new URL(data.url);
  if (
    providerUrl.origin !== config.url ||
    providerUrl.pathname !== "/auth/v1/authorize"
  ) {
    redirect(failure("oauth"));
  }
  const cookieStore = await cookies();
  cookieStore.set(authReturnCookie, next, {
    ...getSessionCookieOptions(),
    path: authCallbackPath,
    maxAge: 10 * 60,
  });
  redirect(providerUrl.href);
}

export async function signOut() {
  const supabase = await createClient({ writableCookies: true });
  if (supabase) {
    const { error } = await supabase.auth.signOut({ scope: "local" });
    if (error) redirect("/account?error=sign-out");
  }
  redirect("/auth/sign-in?signedOut=1");
}
