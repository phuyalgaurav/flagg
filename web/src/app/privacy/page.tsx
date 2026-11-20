import type { Metadata } from "next";

export const metadata: Metadata = {
  title: "Privacy",
  description: "How Flagg uses Google sign-in, browser sessions, and wallet order information.",
  alternates: { canonical: "/privacy" },
};

export default function PrivacyPage() {
  return (
    <article className="container reading-page">
      <header className="page-heading">
        <h1>Privacy</h1>
        <p>How the Flagg website handles your account and orders.</p>
      </header>
      <div className="panel policy-copy">
        <section>
          <h2>Google sign-in</h2>
          <p>Flagg uses your verified email address and basic Google profile to create and identify your Flagg account. A session cookie keeps you signed in on this browser.</p>
        </section>
        <section>
          <h2>Checkout</h2>
          <p>Flagg records your order, amount, currency, and verification result. CellPay methods require a phone number, which Flagg sends to CellPay for checkout. Enter card and wallet credentials on the provider’s payment page.</p>
        </section>
        <section>
          <h2>Your account</h2>
          <p>Visit your account to see your pass access and order history or sign out.</p>
          <a href="/platform/account/" className="button button-secondary">Your account</a>
        </section>
      </div>
    </article>
  );
}
