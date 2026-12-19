import type { Metadata } from "next";
import Link from "next/link";
import { PlanComparison } from "@/components/plan-comparison";
import { ReleaseList } from "@/components/release-list";
import { checkoutCatalog } from "@/lib/server/catalog";

export const metadata: Metadata = {
  title: "Passes",
  description: "Start with a free hour of optimized play. Get more time with a prepaid Flagg pass that never auto-renews.",
  alternates: { canonical: "/pricing" },
};

export default async function PricingPage() {
  const catalog = await checkoutCatalog();

  return (
    <div className="container interior-page pricing-page">
      <header className="page-heading">
        <h1>Flagg passes.</h1>
        <p>Give Flagg a free hour on your own connection, then pick a pass when you want more time.</p>
      </header>

      <PlanComparison catalog={catalog} />

      <section className="release-section" id="downloads" aria-labelledby="downloads-heading">
        <h2 id="downloads-heading">App availability</h2>
        <ReleaseList />
      </section>

      <Link className="pricing-help text-link" href="/support#billing">Pass and payment questions</Link>
    </div>
  );
}
