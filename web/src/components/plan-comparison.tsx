import Link from "next/link";
import type { checkoutCatalog } from "@/lib/server/catalog";
import contract from "@/lib/product-contract.json";
import { downloadFor } from "@/lib/server/releases";

const amountFormat = new Intl.NumberFormat("en-NP");
const freeHours = contract.freeSeconds / 3600;

export function PlanComparison({ catalog }: { catalog: Awaited<ReturnType<typeof checkoutCatalog>> }) {
  const { plans, wallets, paymentMode, promoAvailable } = catalog;
  const canPay = paymentMode !== "disabled" && wallets.length > 0;
  const canRedeemPromo = paymentMode !== "disabled" && promoAvailable;
  const canCheckout = canPay || canRedeemPromo;
  const monthlyPlan = plans.find((plan) => plan.id === "monthly");
  const appAvailable = (["windows", "android", "ios"] as const).some(downloadFor);

  return (
    <>
      <section className="free-offer" aria-labelledby="free-offer-title">
        <div>
          <h2 id="free-offer-title">{freeHours === 1 ? "One hour on us." : `${freeHours} free hours.`}</h2>
          <p>Try optimized play on your own setup. Connection checks leave your free time intact.</p>
        </div>
        <Link href="/downloads" className="button button-primary">{appAvailable ? "Get Flagg free" : "See app availability"}</Link>
      </section>

      <section aria-labelledby="paid-passes-title" className="paid-passes">
        <div className="section-heading">
          <div>
            <h2 id="paid-passes-title">More time for your queue.</h2>
            <p>Each pass is a one-time purchase with no automatic renewal.</p>
          </div>
        </div>
        <p className="plan-payment-status" id="plan-payment-status">
          {paymentMode === "sandbox" && canCheckout ? "Test checkout only. No money is charged."
            : canPay ? `Pay with ${wallets.map(({ label }) => label).join(" or ")}.`
            : canRedeemPromo ? "Have a promo code? Choose a pass to apply it."
            : "Online checkout is unavailable right now. You can still find existing orders in your account."}
        </p>

        <ul className="plan-list">
          {plans.map((plan) => {
            const monthlyCost = monthlyPlan
              && plan.currency === monthlyPlan.currency
              && plan.days > monthlyPlan.days
              && plan.days % monthlyPlan.days === 0
              ? monthlyPlan.amountMinor * (plan.days / monthlyPlan.days)
              : 0;
            const savings = monthlyCost > plan.amountMinor
              ? Math.floor(100 * (monthlyCost - plan.amountMinor) / monthlyCost)
              : 0;
            const label = paymentMode === "sandbox" ? "Try test checkout"
              : canPay ? "Choose pass" : "Apply promo code";

            return (
              <li className="plan-card" key={plan.id}>
                <h3>{plan.name}</h3>
                <p className="plan-cost"><span>{plan.currency}</span><strong>{amountFormat.format(plan.amountMinor / 100)}</strong></p>
                <p>{plan.days} days of access</p>
                {savings > 0 && <p className="plan-savings">Save {savings}% vs. monthly</p>}
                {canCheckout && (
                  <a
                    className="button button-secondary"
                    href={"/platform/checkout/?plan=" + plan.id}
                    aria-label={`${label} for the ${plan.name.toLowerCase()}`}
                    aria-describedby="plan-payment-status"
                  >
                    {label}
                  </a>
                )}
              </li>
            );
          })}
        </ul>
      </section>

      <p className="pricing-information">One account for up to {contract.maxDevices} registered devices. Play with Flagg on one device at a time.</p>
    </>
  );
}
