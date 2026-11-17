import type { Metadata } from "next";
import Link from "next/link";
import styles from "../checkout/checkout.module.css";
import { paidPlan } from "../checkout/plan";

export const metadata: Metadata = {
  title: "Pricing",
  description: "Start with one free hour per Flagg account, then get a prepaid Flagg Plus pass for your PC and phone.",
};

export default function PricingPage() {
  return (
    <div className="container narrow-page">
      <h1>Try Flagg free. Get Plus when you need it.</h1>
      <p className={styles.lede}>The same Flagg account carries your free balance and paid access across devices.</p>
      <section className={`panel ${styles.stack}`} aria-labelledby="free-hour-heading">
        <h2 id="free-hour-heading">1 hour free per account</h2>
        <p>Only time on an active optimized route counts. Route checks, disconnects and direct play leave your balance unchanged.</p>
        <p>Use a paid pass to continue optimizing after the hour. No automatic charge.</p>
      </section>
      <section className={`panel ${styles.stack}`} aria-labelledby="pass-heading" style={{ marginTop: 16 }}>
        <h2 id="pass-heading">{paidPlan.days}-day pass</h2>
        <p className={styles.price}><strong>{paidPlan.label}</strong> per pass</p>
        <ul className={styles.details}>
          <li>Choose a supported game in Flagg to optimize its route.</li>
          <li>Use the same Google account across devices to see your pass.</li>
          <li>Renew when you want another {paidPlan.days} days.</li>
        </ul>
        <div className={styles.actions}>
          <Link className="button button-primary" href="/checkout">Open checkout</Link>
        </div>
        <p>Checkout currently uses the eSewa and Khalti test environments. No real payment is taken.</p>
      </section>
    </div>
  );
}
