import type { Metadata } from "next";
import Link from "next/link";
import { redirect } from "next/navigation";
import { randomUUID } from "node:crypto";
import { getSupabaseConfig, getSiteOrigin } from "@/lib/supabase/config";
import { getVerifiedUser } from "@/lib/supabase/server";
import { checkoutAvailability } from "./orders-server";
import { getPaidPlan, providerNames, type Provider } from "./plan";
import styles from "./checkout.module.css";

export const dynamic = "force-dynamic";

export const metadata: Metadata = {
  title: "Checkout",
  robots: { index: false, follow: false },
};

const errors: Record<string, string> = {
  retry: "We couldn’t open the payment page. Try again or choose a different wallet.",
  limit: "There have been too many recent checkout attempts. Please try again in a few minutes.",
  unavailable: "That wallet is temporarily unavailable. Try another option if one is available.",
};

type CheckoutProps = {
  searchParams: Promise<{ state?: string | string[]; plan?: string | string[] }>;
};

export default async function CheckoutPage({ searchParams }: CheckoutProps) {
  const { state, plan } = await searchParams;
  const paidPlan = getPaidPlan(plan ?? "monthly");
  if (!paidPlan) redirect("/pricing");
  const returnPath = `/checkout?plan=${paidPlan.id}`;
  const user = await getVerifiedUser();
  const availability = checkoutAvailability();
  const providers = Object.keys(providerNames) as Provider[];
  const firstAvailable = providers.find((provider) => availability[provider]);
  const loginConfigured = Boolean(getSiteOrigin() && getSupabaseConfig());

  return (
    <div className="container narrow-page">
      <h1>Checkout</h1>
      <p className={styles.lede}>Pay from your PC or phone with a Nepalese digital wallet.</p>
      <section className={`panel ${styles.stack}`} aria-labelledby="summary-heading">
        <h2 id="summary-heading">{paidPlan.name}</h2>
        <p className={styles.price}><strong>{paidPlan.label}</strong> for {paidPlan.days} days · one-time payment</p>
        <p>Sandbox checkout. Use test wallet credentials.</p>
        {typeof state === "string" && Object.hasOwn(errors, state) && (
          <p className={styles.notice} role="alert">{errors[state]}</p>
        )}
        {!user ? (
          <>
            <p>Sign in with Google to link the pass to your Flagg account.</p>
            {loginConfigured ? (
              <div className={styles.actions}>
                <Link className="button button-primary" href={`/auth/sign-in?next=${encodeURIComponent(returnPath)}`}>
                  Sign in with Google
                </Link>
              </div>
            ) : (
              <p className={styles.notice} role="status">Checkout becomes available once Google sign-in is connected.</p>
            )}
          </>
        ) : (
          <form className={styles.stack} method="post" action="/api/checkout/start">
            <input type="hidden" name="plan" value={paidPlan.id} />
            <input type="hidden" name="attempt" value={randomUUID()} />
            <fieldset className={styles.wallets}>
              <legend>Choose a wallet</legend>
              {providers.map((provider) => (
                <label key={provider} className={styles.wallet}>
                  <input
                    type="radio"
                    name="provider"
                    value={provider}
                    defaultChecked={provider === firstAvailable}
                    disabled={!availability[provider]}
                    required={availability[provider]}
                  />
                  {providerNames[provider]}
                  {!availability[provider] && (
                    <small>{provider === "fonepay" ? "Merchant setup required" : "Unavailable"}</small>
                  )}
                </label>
              ))}
            </fieldset>
            {firstAvailable ? (
              <div className={styles.actions}>
                <button className="button button-primary" type="submit">Continue to wallet</button>
              </div>
            ) : (
              <p className={styles.notice} role="status">Wallet testing is temporarily unavailable.</p>
            )}
          </form>
        )}
      </section>
    </div>
  );
}
