import type { Metadata } from "next";
import styles from "../checkout/checkout.module.css";
import { checkoutCatalog } from "@/lib/server/catalog";

export const metadata: Metadata = {
  title: "Pricing",
  description: "See the planned Flagg passes and explore the wallet checkout sandbox.",
};

export default async function PricingPage() {
  const { plans, wallets } = await checkoutCatalog();
  return (
    <div className="container narrow-page">
      <h1>Flagg passes</h1>
      <p className={styles.lede}>{wallets.length ? `Sandbox checkout available with ${wallets.map(wallet => wallet.label).join(" and ")}.` : "Wallet checkout is currently unavailable."}</p>
      <section className={`panel ${styles.stack}`} aria-labelledby="free-hour-heading">
        <h2 id="free-hour-heading">Planned free hour</h2>
        <p>Each account will receive one hour of optimized routing. The allowance applies only while an optimized route is active.</p>
        <p>A prepaid pass extends access after the free hour.</p>
      </section>
      {plans.map((paidPlan) => <section key={paidPlan.id} className={`panel ${styles.stack}`} aria-labelledby={`pass-${paidPlan.id}`} style={{ marginTop: 16 }}>
        <h2 id={`pass-${paidPlan.id}`}>{paidPlan.name}</h2>
        <p className={styles.price}><strong>{paidPlan.label}</strong> per pass</p>
        <ul className={styles.details}>
          <li>Renew when you want another {paidPlan.days} days.</li>
        </ul>
        {wallets.length > 0 && <div className={styles.actions}>
          <a className="button button-primary" href={`/platform/checkout/?plan=${paidPlan.id}`}>Try {paidPlan.days}-day checkout</a>
        </div>}
      </section>)}
    </div>
  );
}
