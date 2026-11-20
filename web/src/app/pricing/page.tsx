import type { Metadata } from "next";
import Link from "next/link";
import styles from "../checkout/checkout.module.css";
import { paidPlans } from "../checkout/plan";

export const metadata: Metadata = {
  title: "Pricing",
  description: "Start with one free hour per Flagg account, then choose a prepaid pass for your PC and phone.",
};

export default function PricingPage() {
  return (
    <div className="container narrow-page">
      <h1>Try Flagg free. Choose a pass when you need it.</h1>
      <p className={styles.lede}>The same Flagg account carries your free balance and paid access across devices.</p>
      <section className={`panel ${styles.stack}`} aria-labelledby="free-hour-heading">
        <h2 id="free-hour-heading">1 hour free per account</h2>
        <p>Only time on an active optimized route counts. Route checks, disconnects and direct play leave your balance unchanged.</p>
        <p>Use a paid pass to continue optimizing after the hour. No automatic charge.</p>
      </section>
      {paidPlans.map((paidPlan) => <section key={paidPlan.id} className={`panel ${styles.stack}`} aria-labelledby={`pass-${paidPlan.id}`} style={{ marginTop: 16 }}>
        <h2 id={`pass-${paidPlan.id}`}>{paidPlan.days}-day pass</h2>
        <p className={styles.price}><strong>{paidPlan.label}</strong> per pass</p>
        <ul className={styles.details}>
          <li>Choose a supported game in Flagg to optimize its route.</li>
          <li>Use the same Google account across devices to see your pass.</li>
          <li>Renew when you want another {paidPlan.days} days.</li>
        </ul>
        <div className={styles.actions}>
          <Link className="button button-primary" href={`/checkout?plan=${paidPlan.id}`}>Choose {paidPlan.days} days</Link>
        </div>
        <p>Checkout currently uses the eSewa and Khalti test environments. No real payment is taken.</p>
      </section>)}
    </div>
  );
}
