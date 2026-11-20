import type { Metadata } from "next";
import Link from "next/link";
import { redirect } from "next/navigation";
import { signOut } from "@/app/auth/actions";
import { createClient, getVerifiedUser } from "@/lib/supabase/server";
import styles from "./account.module.css";

export const metadata: Metadata = {
  title: "Your account",
  robots: { index: false, follow: false },
};

const localDate = new Intl.DateTimeFormat("en-NP", {
  dateStyle: "medium",
  timeStyle: "short",
  timeZone: "Asia/Kathmandu",
});

function PurchaseDate({ value }: { value: string }) {
  const date = new Date(value);
  return <time dateTime={date.toISOString()}>{localDate.format(date)} NPT</time>;
}

function formatTestPayment(amountMinor: number, currency: string) {
  return new Intl.NumberFormat("en-NP", {
    style: "currency",
    currency: currency.toUpperCase(),
    currencyDisplay: "code",
  }).format(amountMinor / 100);
}

const orderStatus: Record<string, string> = {
  pending: "Verifying payment",
  paid: "Verified",
  refunded: "Refunded",
  canceled: "Canceled",
  expired: "Expired",
};

const providerNames: Record<string, string> = {
  esewa: "eSewa ePay",
  khalti: "Khalti",
  fonepay: "Fonepay",
};

type AccountPageProps = {
  searchParams: Promise<{ error?: string | string[] }>;
};

export default async function AccountPage({ searchParams }: AccountPageProps) {
  const supabase = await createClient();
  const user = await getVerifiedUser(supabase);
  if (!supabase || !user) redirect("/auth/sign-in?next=%2Faccount");

  const [parameters, pass, purchases] = await Promise.all([
    searchParams,
    supabase
      .from("flag_pass")
      .select("access_until")
      .eq("user_id", user.id)
      .maybeSingle(),
    supabase
      .from("checkout_orders")
      .select("id, provider, currency, amount_minor, duration_seconds, status, created_at, settled_at, revoked_at")
      .eq("user_id", user.id)
      .order("created_at", { ascending: false })
      .limit(20),
  ]);
  const accessUntil = pass.error ? null : pass.data?.access_until;
  const isActive = accessUntil ? Date.parse(accessUntil) > Date.now() : false;

  return (
    <div className={`container ${styles.account}`}>
      <header className={styles.heading}>
        <div>
          <span className="eyebrow">Your Flagg account</span>
          <h1>Account</h1>
          {user.email && <p>{user.email}</p>}
        </div>
        <form action={signOut}>
          <button type="submit" className="button button-secondary">
            Sign out
          </button>
        </form>
      </header>

      {parameters.error === "sign-out" && (
        <p className={styles.notice} role="alert">
          Sign out didn’t finish. Please try again.
        </p>
      )}

      <section className={`panel ${styles.panel}`} aria-labelledby="pass-heading">
        <span className="eyebrow">Payments sandbox</span>
        <h2 id="pass-heading">Test pass</h2>
        {pass.error ? (
          <p>We couldn’t load your test pass. Reload this page to try again.</p>
        ) : isActive && accessUntil ? (
          <p>
            Active until <PurchaseDate value={accessUntil} />.
          </p>
        ) : accessUntil ? (
          <p>
            Expired on <PurchaseDate value={accessUntil} />.
          </p>
        ) : (
          <p>You don’t have a test pass yet.</p>
        )}
        <Link className="button button-primary" href="/pricing">
          View plans
        </Link>
      </section>

      <section className={`panel ${styles.panel}`} aria-labelledby="purchases-heading">
        <h2 id="purchases-heading">Wallet checkout history</h2>
        {purchases.error ? (
          <p>We couldn’t load your purchase history. Reload this page to try again.</p>
        ) : purchases.data.length === 0 ? (
          <p>eSewa and Khalti sandbox purchases will appear here.</p>
        ) : (
          <ul className={styles.purchases}>
            {purchases.data.map((purchase) => (
              <li key={purchase.id}>
                <div>
                  <strong>
                    {purchase.duration_seconds / 86400}-day pass · {providerNames[purchase.provider] ?? "Wallet"} sandbox
                  </strong>
                  <PurchaseDate value={purchase.settled_at ?? purchase.created_at} />
                </div>
                <div>
                  <strong>{formatTestPayment(purchase.amount_minor, purchase.currency)}</strong>
                  <span>
                    {purchase.revoked_at && purchase.status === "paid"
                      ? "Revoked"
                      : (orderStatus[purchase.status] ?? "Status unavailable")}
                  </span>
                </div>
              </li>
            ))}
          </ul>
        )}
      </section>
    </div>
  );
}
