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
    <div className="container interior-page">
      <header className="page-heading">
        <h1>A pass for every kind of player.</h1>
        <p>Start with {freeHours === 1 ? "one free hour" : freeHours + " free hours"} at launch. Use the same account across Windows, Android and iOS. Renew when you need more time.</p>
      </header>

      <section className="checkout-note" aria-labelledby="wallet-heading">
        <div>
          <h2 id="wallet-heading">{paymentHeading}</h2>
          <p>{paymentDetails}</p>
        </div>
        <a href="/platform/account/" className="button button-secondary">My account</a>
      </section>

      <div className="pricing-grid">
        {plans.map((plan) => {
          const featured = plan.id === "monthly";
          const buttonStyle = "button " + (featured ? "button-primary" : "button-secondary");
          return (
            <section className={featured ? "panel price-card price-featured" : "panel price-card"} key={plan.id} aria-labelledby={"pass-" + plan.id}>
              <h2 id={"pass-" + plan.id}>{plan.name}</h2>
              <p className="price-amount"><span>{plan.currency}</span><strong>{amountFormat.format(plan.amountMinor / 100)}</strong></p>
              <p>{plan.days} days · One-time payment</p>
              {canCheckout ? (
                <a className={buttonStyle} href={"/platform/checkout/?plan=" + plan.id}>{checkoutEnabled ? "Choose " + plan.days + " days" : "Apply promo code"}</a>
              ) : null}
            </section>
          );
        })}
      </div>

      <section className="release-section" id="downloads" aria-labelledby="downloads-heading">
        <h2 id="downloads-heading">Get your setup ready.</h2>
        <ReleaseList />
      </section>

      <p className="pricing-help"><Link href="/support#billing">Pass and payment questions</Link></p>
    </div>
  );
}
