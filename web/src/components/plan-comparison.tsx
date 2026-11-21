import type { checkoutCatalog } from "@/lib/server/catalog";
import contract from "@/lib/product-contract.json";

const amountFormat = new Intl.NumberFormat("en-NP");
const freeHours = contract.freeSeconds / 3600;

export function PlanComparison({
  catalog,
  headingLevel = "h2",
}: {
  catalog: Awaited<ReturnType<typeof checkoutCatalog>>;
  headingLevel?: "h2" | "h3";
}) {
  const { plans, wallets, paymentMode, promoAvailable } = catalog;
  const checkoutEnabled = wallets.length > 0 && paymentMode !== "disabled";
  const paymentHeading = checkoutEnabled
    ? paymentMode === "sandbox" ? "Test checkout" : "Payment options"
    : promoAvailable ? "Have a promo code?" : "Online checkout is currently unavailable";
  const paymentDetails = checkoutEnabled
    ? wallets.map(({ label }) => label).join(" · ") + (paymentMode === "sandbox" ? " · Test credentials required" : "")
    : promoAvailable ? "Choose a pass to apply your code." : "Existing orders and receipts are in your account.";
  const promoOnly = !checkoutEnabled && promoAvailable;
  const sandboxCheckout = checkoutEnabled && paymentMode === "sandbox";
  const buttonLabel = promoOnly ? "Apply promo code" : sandboxCheckout ? "Test checkout" : "Buy pass";
  const Heading = headingLevel;

  return (
    <>
      <div className="plan-payment-status" id="plan-payment-status">
        <Heading>{paymentHeading}</Heading>
        <p>{paymentDetails}</p>
      </div>

      <section aria-label="Free tier and prepaid passes" className="plan-list">
        <div className="plan-row">
          <div>
            <Heading>Free tier</Heading>
            <p>{freeHours === 1 ? "1 lifetime hour" : freeHours + " lifetime hours"} of optimized play</p>
          </div>
          <div className="plan-cost"><span>NPR</span><strong>0</strong></div>
          <a className="button button-secondary" href="/platform/account/">My account</a>
        </div>
        {plans.map((plan) => (
          <div className="plan-row" key={plan.id}>
            <div>
              <Heading>{plan.name}</Heading>
              <p>{plan.days} days · One-time payment</p>
            </div>
            <div className="plan-cost">
              <span>{plan.currency}</span><strong>{amountFormat.format(plan.amountMinor / 100)}</strong>
            </div>
            <a
              className="button button-primary"
              href={"/platform/checkout/?plan=" + plan.id}
              aria-label={promoOnly ? "Apply promo code for " + plan.name : sandboxCheckout ? "Test checkout for " + plan.name : "Buy " + plan.name}
              aria-describedby="plan-payment-status"
            >
              {buttonLabel}
            </a>
          </div>
        ))}
      </section>

      <div className="pricing-information">
        <Heading>Account limits</Heading>
        <p>{contract.maxDevices} registered devices · {contract.maxOptimizedSessions} optimized session at a time</p>
      </div>
    </>
  );
}
