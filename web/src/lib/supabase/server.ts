import { createServerClient } from "@supabase/ssr";
import { cookies } from "next/headers";
import { getSessionCookieOptions, getSupabaseConfig } from "./config";

export async function createClient({ writableCookies = false } = {}) {
  const config = getSupabaseConfig();
  if (!config) return null;

  const cookieStore = await cookies();

  return createServerClient(config.url, config.key, {
    cookieOptions: getSessionCookieOptions(),
    cookies: {
      getAll: () => cookieStore.getAll(),
      setAll(cookiesToSet) {
        try {
          for (const { name, value, options } of cookiesToSet) {
            cookieStore.set(name, value, options);
          }
        } catch (error) {
          // Server Components are read-only. Proxy persists refreshed cookies.
          if (writableCookies) throw error;
        }
      },
    },
  });
}

type ServerClient = Awaited<ReturnType<typeof createClient>>;

export async function getVerifiedUser(client?: ServerClient) {
  const supabase = client === undefined ? await createClient() : client;
  if (!supabase) return null;

  const { data, error } = await supabase.auth.getUser();
  return error || !data.user || data.user.is_anonymous ? null : data.user;
}
