import type { Metadata } from "next";
import Link from "next/link";
import { PlanComparison } from "@/components/plan-comparison";
import { ReleaseList } from "@/components/release-list";
import { checkoutCatalog } from "@/lib/server/catalog";

export const metadata: Metadata = {
  title: "Plans",
  description: "Compare Flagg’s free allowance and prepaid passes. Check release availability for Windows, Android, and iOS.",
  alternates: { canonical: "/pricing" },
};

export default async function PricingPage() {
  const catalog = await checkoutCatalog();

  return (
    <div className="container interior-page pricing-page">
      <header className="page-heading">
        <h1>Flagg plans</h1>
        <p>Start with the free allowance. Prepaid passes renew when you choose.</p>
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
