import type { Metadata } from "next";
import Link from "next/link";
import { redirect } from "next/navigation";
import { signInWithGoogle } from "../actions";
import { getSiteOrigin, getSupabaseConfig } from "@/lib/supabase/config";
import { safeReturnPath } from "@/lib/supabase/redirect";
import { getVerifiedUser } from "@/lib/supabase/server";
import styles from "./sign-in.module.css";

export const metadata: Metadata = {
  title: "Sign in",
  robots: { index: false, follow: false },
};

const authErrors: Record<string, string> = {
  configuration: "Sign-in is temporarily unavailable. Please try again later.",
  oauth: "We couldn’t open Google sign-in. Please try again.",
  callback:
    "Google sign-in didn’t finish. Start again from this browser to continue.",
};

type SignInPageProps = {
  searchParams: Promise<{
    next?: string | string[];
    error?: string | string[];
    signedOut?: string | string[];
  }>;
};

function GoogleMark() {
  return (
    <svg viewBox="0 0 48 48" width="18" height="18" aria-hidden="true">
      <path
        fill="#4285F4"
        d="M43.61 24.46c0-1.36-.12-2.66-.35-3.92H24v7.43h11a9.4 9.4 0 0 1-4.08 6.16v5.1h6.61c3.86-3.55 6.08-8.76 6.08-14.77Z"
      />
      <path
        fill="#34A853"
        d="M24 44c5.51 0 10.13-1.83 13.51-4.77l-6.61-5.1c-1.83 1.22-4.16 1.96-6.9 1.96-5.32 0-9.83-3.6-11.44-8.45H5.74v5.28A20 20 0 0 0 24 44Z"
      />
      <path
        fill="#FBBC05"
        d="M12.56 27.64a12 12 0 0 1 0-7.28v-5.28H5.74a20 20 0 0 0 0 17.84l6.82-5.28Z"
      />
      <path
        fill="#EA4335"
        d="M24 11.91c2.99 0 5.67 1.03 7.79 3.06l5.87-5.87C34.11 5.8 29.49 4 24 4A20 20 0 0 0 5.74 15.08l6.82 5.28c1.61-4.85 6.12-8.45 11.44-8.45Z"
      />
    </svg>
  );
}

export default async function SignInPage({ searchParams }: SignInPageProps) {
  const parameters = await searchParams;
  const next = safeReturnPath(parameters.next);
  const isConfigured = Boolean(getSiteOrigin() && getSupabaseConfig());
  if (isConfigured && !parameters.error && (await getVerifiedUser())) {
    redirect(next);
  }

  const error =
    typeof parameters.error === "string" &&
    Object.hasOwn(authErrors, parameters.error)
      ? authErrors[parameters.error]
      : undefined;

  return (
    <div className={styles.shell}>
      <section className={`panel ${styles.card}`} aria-labelledby="sign-in-heading">
        <span className="eyebrow">Flagg account</span>
        <h1 id="sign-in-heading">Sign in to Flagg</h1>
        <p>Use the same Google account on your PC and phone to see your purchases.</p>

        {error && (
          <p className={styles.notice} role="alert">
            {error}
          </p>
        )}
        {parameters.signedOut === "1" && (
          <p className={styles.notice} role="status">
            You’re signed out on this browser.
          </p>
        )}

        {isConfigured ? (
          <form action={signInWithGoogle}>
            <input name="next" type="hidden" value={next} />
            <button className={styles.googleButton} type="submit">
              <GoogleMark />
              Continue with Google
            </button>
          </form>
        ) : (
          <p className={styles.notice} role="status">
            Google sign-in will be available once this site’s Supabase project is connected.
          </p>
        )}

        <Link className={styles.backLink} href="/pricing">
          View plans
        </Link>
      </section>
    </div>
  );
}
