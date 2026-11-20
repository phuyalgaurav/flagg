import type { Metadata } from "next";
import Link from "next/link";
import { redirect } from "next/navigation";
import { makeEsewaCheckout } from "@/lib/payments/esewa";
import { getSiteOrigin } from "@/lib/supabase/config";
import { getVerifiedUser } from "@/lib/supabase/server";
import { checkoutProviderReturnPath, checkoutReturnPath, getOwnedOrder } from "../../orders-server";
import { formatAmount, uuid } from "../../plan";
import styles from "../../checkout.module.css";

export const dynamic = "force-dynamic";

export const metadata: Metadata = {
  title: "Pay with eSewa",
  robots: { index: false, follow: false },
};

export default async function EsewaHandoffPage({ params }: { params: Promise<{ order: string }> }) {
  const { order: id } = await params;
  const site = getSiteOrigin();
  if (!site || !uuid.test(id)) redirect("/checkout?state=retry");
  const user = await getVerifiedUser();
  if (!user) redirect("/auth/sign-in?next=%2Fcheckout");

  let checkout;
  let summary: { amount: number; days: number } | undefined;
  try {
    const order = await getOwnedOrder(id, user.id);
    if (order?.provider === "esewa" && order.provider_reference === id && order.status === "pending") {
      summary = { amount: order.amount_minor, days: order.duration_seconds / 86400 };
      checkout = makeEsewaCheckout({
        orderId: id,
        amountMinor: order.amount_minor,
        successUrl: new URL(checkoutProviderReturnPath("esewa", id), site).href,
        failureUrl: new URL(checkoutReturnPath(id), site).href,
      });
    }
  } catch {
    redirect("/checkout?state=retry");
  }
  if (!checkout || !summary) redirect(checkoutReturnPath(id));

  return (
    <div className="container narrow-page">
      <h1>Pay with eSewa</h1>
      <p className={styles.lede}>Complete the test payment on eSewa’s hosted checkout.</p>
      <section className={`panel ${styles.stack}`} aria-labelledby="esewa-heading">
        <h2 id="esewa-heading">{summary.days}-day pass</h2>
        <p className={styles.price}><strong>{formatAmount(summary.amount)}</strong> in the eSewa sandbox</p>
        <form className={styles.actions} method="post" action={checkout.action}>
          {Object.entries(checkout.fields).map(([name, value]) => (
            <input key={name} type="hidden" name={name} value={value} />
          ))}
          <button type="submit" className="button button-primary">Open eSewa</button>
          <Link className="button button-secondary" href="/pricing">Choose another pass</Link>
        </form>
      </section>
    </div>
  );
}
