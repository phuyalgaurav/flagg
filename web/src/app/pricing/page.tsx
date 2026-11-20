import type { Metadata } from "next";
import Link from "next/link";
import { ReleaseList } from "@/components/release-list";
import { checkoutCatalog } from "@/lib/server/catalog";
import contract from "@/lib/product-contract.json";

export const metadata: Metadata = {
  title: "Plans & downloads",
  description: "Compare prepaid Flagg passes and check release availability for Windows, Android, and iOS.",
  alternates: { canonical: "/pricing" },
};

const passNotes: Record<string, string> = {
  weekly: "For the weekend grind.",
  monthly: "Your everyday queue.",
  "half-year": "For the long game.",
};
const amountFormat = new Intl.NumberFormat("en-NP");
const freeHours = contract.freeSeconds / 3600;

export default async function PricingPage() {
  const { plans, wallets, paymentMode } = await checkoutCatalog();
  const checkoutEnabled = wallets.length > 0 && paymentMode !== "disabled";
  const paymentHeading = checkoutEnabled
    ? paymentMode === "sandbox" ? "Test checkout" : "Payment options"
    : "Online checkout is currently unavailable";
  const paymentDetails = checkoutEnabled
    ? wallets.map(({ label }) => label).join(" · ") + (paymentMode === "sandbox" ? " · Test credentials required" : "")
    : "Existing orders and receipts are in your account.";

  return (
    <div className="container interior-page">
      <header className="page-heading">
        <h1>A pass for every kind of player.</h1>
        <p>Start with {freeHours === 1 ? "one free hour" : freeHours + " free hours"} at launch. Pick a prepaid pass when you’re ready.</p>
        <p className="plan-account">One account · PC + phone</p>
      </header>

      <div className="pricing-grid">
        {plans.map((plan) => {
          const featured = plan.id === "monthly";
          const buttonStyle = "button " + (featured ? "button-primary" : "button-secondary");
          return (
            <section className={featured ? "panel price-card price-featured" : "panel price-card"} key={plan.id} aria-labelledby={"pass-" + plan.id}>
              <h2 id={"pass-" + plan.id}>{plan.name}</h2>
              <p className="price-amount"><span>{plan.currency}</span><strong>{amountFormat.format(plan.amountMinor / 100)}</strong></p>
              <p>{plan.days} days · One-time payment</p>
              <p className="price-note">{passNotes[plan.id] ?? "Manual renewal."}</p>
              {checkoutEnabled ? (
                <a className={buttonStyle} href={"/platform/checkout/?plan=" + plan.id}>Choose {plan.days} days</a>
              ) : (
                <button className="button button-secondary" type="button" disabled>Checkout unavailable</button>
              )}
            </section>
          );
        })}
      </div>

      <section className="release-section" id="downloads" aria-labelledby="downloads-heading">
        <h2 id="downloads-heading">Get your setup ready.</h2>
        <ReleaseList />
      </section>

      <section className="checkout-note" aria-labelledby="wallet-heading">
        <div>
          <h2 id="wallet-heading">{paymentHeading}</h2>
          <p>{paymentDetails}</p>
        </div>
        <a href="/platform/account/" className="button button-secondary">Your account</a>
      </section>
      <p className="pricing-help"><Link href="/support#billing">Pass and payment questions</Link></p>
    </div>
  );
}
