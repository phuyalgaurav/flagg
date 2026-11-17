import type { Metadata } from "next";
import Link from "next/link";
import { redirect } from "next/navigation";
import { createClient, getVerifiedUser } from "@/lib/supabase/server";
import { checkoutReturnPath } from "../orders-server";
import { providerNames, uuid, type Provider, type Verification } from "../plan";
import styles from "../checkout.module.css";

export const dynamic = "force-dynamic";

export const metadata: Metadata = {
  title: "Payment status",
  robots: { index: false, follow: false },
};

const statusCopy: Record<Verification["status"], { title: string; detail: string }> = {
  pending: {
    title: "Awaiting payment confirmation",
    detail: "If you completed payment in the wallet, check again to confirm the test pass.",
  },
  paid: {
    title: "Test payment confirmed",
    detail: "Your test pass is linked to your Flagg account.",
  },
  canceled: {
    title: "Test payment canceled",
    detail: "Start a new checkout if you would like to try again.",
  },
  expired: {
    title: "Checkout expired",
    detail: "Start a new checkout to open a fresh wallet session.",
  },
  refunded: {
    title: "Test payment refunded",
    detail: "Check your account page for the current state of your test pass.",
  },
};

type OrderSummary = {
  id: string;
  provider: Provider;
  amount_minor: number;
  currency: "NPR";
  status: Verification["status"];
};

type ReturnProps = {
  searchParams: Promise<{ order?: string | string[]; state?: string | string[] }>;
};

export default async function CheckoutReturnPage({ searchParams }: ReturnProps) {
  const { order: id, state } = await searchParams;
  if (typeof id !== "string" || !uuid.test(id)) redirect("/checkout");
  const client = await createClient();
  const user = await getVerifiedUser(client);
  if (!client || !user) redirect("/auth/sign-in?next=" + encodeURIComponent(checkoutReturnPath(id)));

  const { data: order, error } = await client
    .from("checkout_orders")
    .select("id,provider,amount_minor,currency,status")
    .eq("id", id)
    .eq("user_id", user.id)
    .maybeSingle<OrderSummary>();

  if (error || !order) {
    return (
      <div className="container narrow-page">
        <h1>Payment status unavailable</h1>
        <section className={`panel ${styles.stack}`}>
          <p>Open your account to check recent wallet payments.</p>
          <div className={styles.actions}>
            <Link className="button button-primary" href="/account">View account</Link>
          </div>
        </section>
      </div>
    );
  }

  const copy = statusCopy[order.status];
  const total = new Intl.NumberFormat("en-NP", {
    style: "currency",
    currency: order.currency,
    currencyDisplay: "code",
  }).format(order.amount_minor / 100);

  return (
    <div className="container narrow-page">
      <h1>{copy.title}</h1>
      <p className={styles.lede}>{copy.detail}</p>
      <section className={`panel ${styles.stack}`} aria-labelledby="order-heading">
        <h2 id="order-heading">Wallet order</h2>
        <dl className={styles.orderDetails}>
          <dt>Wallet</dt>
          <dd>{providerNames[order.provider]}</dd>
          <dt>Amount</dt>
          <dd>{total}</dd>
          <dt>Order ID</dt>
          <dd>{order.id}</dd>
        </dl>
        {state === "retry" && order.status === "pending" && (
          <p className={styles.notice} role="status">We couldn’t reach the provider. Try checking again in a moment.</p>
        )}
        <div className={styles.actions}>
          {order.status === "pending" && (
            <form method="post" action="/api/checkout/verify">
              <input type="hidden" name="order" value={order.id} />
              <button className="button button-primary" type="submit">Check payment</button>
            </form>
          )}
          <Link className={order.status === "paid" ? "button button-primary" : "button button-secondary"} href="/account">
            View account
          </Link>
          {order.status !== "paid" && (
            <Link className="button button-secondary" href="/checkout">Back to checkout</Link>
          )}
        </div>
      </section>
    </div>
  );
}
