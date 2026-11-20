import type { Metadata } from "next";
import Link from "next/link";
import { Check, Clock, Wallet } from "lucide-react";
import contract from "@/lib/product-contract.json";
import { checkoutCatalog } from "@/lib/server/catalog";

export const metadata: Metadata = {
  title: "Pricing",
  description: "Compare prepaid Flagg passes priced in Nepalese rupees.",
  alternates: { canonical: "/pricing" },
};

const freeMinutes = Math.floor(contract.freeSeconds / 60);

export default async function PricingPage() {
  const { plans, wallets } = await checkoutCatalog();
  const checkoutEnabled = wallets.length > 0;
  return (
    <div className="container interior-page">
      <header className="page-heading">
        <h1>Flagg passes</h1>
        <p>Choose the amount of access you need. Each pass is a one-time purchase.</p>
      </header>

      <section className="free-panel" aria-labelledby="free-heading">
        <div className="free-icon"><Clock size={26} aria-hidden="true" /></div>
        <div>
          <h2 id="free-heading">{freeMinutes} free minutes</h2>
          <p>The planned free allowance is shared across your account and applies during an active optimized session.</p>
        </div>
      </section>

      <div className="pricing-grid">
        {plans.map((plan) => (
          <section className={plan.id === "monthly" ? "panel price-card price-featured" : "panel price-card"} key={plan.id} aria-labelledby={"pass-" + plan.id}>
            <p className="price-duration">{plan.days} days</p>
            <h2 id={"pass-" + plan.id}>{plan.name}</h2>
            <p className="price-amount"><span>{plan.currency}</span> <strong>{new Intl.NumberFormat("en-NP").format(plan.amountMinor / 100)}</strong></p>
            <ul>
              <li><Check size={17} aria-hidden="true" /> {plan.days} days of access</li>
              <li><Check size={17} aria-hidden="true" /> Renew manually</li>
            </ul>
            {checkoutEnabled && <a className="button button-primary" href={"/platform/checkout/?plan=" + plan.id}>{"Try " + plan.days + "-day checkout"}</a>}
          </section>
        ))}
      </div>

      <div className="checkout-note">
        <Wallet size={23} aria-hidden="true" />
        <div>
          <h2>{checkoutEnabled ? "Sandbox checkout" : "Wallet checkout is currently closed"}</h2>
          <p>{checkoutEnabled ? "Use a test account with " + wallets.map(({ label }) => label).join(" or ") + "." : "Your account and any existing receipts are available."}</p>
        </div>
        <a href="/platform/account/" className="button button-secondary">Your account</a>
      </div>
      <p className="pricing-help"><Link href="/support#billing">Pass and payment questions</Link></p>
    </div>
  );
}
