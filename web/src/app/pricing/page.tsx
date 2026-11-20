import type { Metadata } from "next";
import Link from "next/link";
import { ReleaseList } from "@/components/release-list";
import { checkoutCatalog } from "@/lib/server/catalog";
import contract from "@/lib/product-contract.json";

export const metadata: Metadata = {
  title: "Plans",
  description: "Compare Flagg’s free allowance and prepaid passes. Check release availability for Windows, Android, and iOS.",
  alternates: { canonical: "/pricing" },
};

const amountFormat = new Intl.NumberFormat("en-NP");
const freeHours = contract.freeSeconds / 3600;

export default async function PricingPage() {
  const { plans, wallets, paymentMode, promoAvailable } = await checkoutCatalog();
  const checkoutEnabled = wallets.length > 0 && paymentMode !== "disabled";
  const canCheckout = checkoutEnabled || promoAvailable;
  const paymentHeading = checkoutEnabled
    ? paymentMode === "sandbox" ? "Test checkout" : "Payment options"
    : promoAvailable ? "Have a promo code?" : "Online checkout is currently unavailable";
  const paymentDetails = checkoutEnabled
    ? wallets.map(({ label }) => label).join(" · ") + (paymentMode === "sandbox" ? " · Test credentials required" : "")
    : promoAvailable ? "Choose a pass to apply your code." : "Existing orders and receipts are in your account.";

  return (
    <div className="container interior-page pricing-page">
      <header className="page-heading">
        <h1>Flagg plans</h1>
        <p>Start with {freeHours === 1 ? "one lifetime hour" : freeHours + " lifetime hours"} of optimized play. Prepaid passes renew when you choose.</p>
      </header>

      <section aria-label="Free tier and prepaid passes" className="plan-list">
        <div className="plan-row">
          <div><h2>Free tier</h2><p>Lifetime optimized play allowance</p></div>
          <div className="plan-cost"><span>NPR</span><strong>0</strong></div>
          <a className="button button-secondary" href="/platform/account/">My account</a>
        </div>
        {plans.map((plan) => (
          <section className="plan-row" key={plan.id} aria-labelledby={"pass-" + plan.id}>
            <div><h2 id={"pass-" + plan.id}>{plan.name}</h2><p>{plan.days} days · One-time payment</p></div>
            <div className="plan-cost"><span>{plan.currency}</span><strong>{amountFormat.format(plan.amountMinor / 100)}</strong></div>
            {canCheckout && (
              <a className="button button-primary" href={"/platform/checkout/?plan=" + plan.id} aria-label={checkoutEnabled ? "Choose " + plan.name : "Apply promo code for " + plan.name}>
                {checkoutEnabled ? "Choose pass" : "Apply promo code"}
              </a>
            )}
          </section>
        ))}
      </section>

      <div className="pricing-information">
        <section aria-labelledby="limits-heading">
          <h2 id="limits-heading">Account limits</h2>
          <p>{contract.maxDevices} registered devices · {contract.maxOptimizedSessions} optimized session at a time</p>
        </section>
        <section aria-labelledby="wallet-heading">
          <h2 id="wallet-heading">{paymentHeading}</h2>
          <p>{paymentDetails}</p>
        </section>
      </div>

      <section className="release-section" id="downloads" aria-labelledby="downloads-heading">
        <h2 id="downloads-heading">App availability</h2>
        <ReleaseList />
      </section>

      <Link className="pricing-help text-link" href="/support#billing">Pass and payment questions</Link>
    </div>
  );
}
