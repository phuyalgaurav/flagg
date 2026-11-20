import type { Metadata } from "next";

export const metadata: Metadata = { title: "Privacy" };

export default function PrivacyPage() {
  return (
    <article className="container narrow-page">
      <p className="eyebrow">Flagg account</p>
      <h1>Privacy</h1>
      <div className="panel policy-copy">
        <h2>Google sign-in</h2>
        <p>Flagg uses your verified email address and basic Google profile to create and identify your Flagg account. A session cookie keeps you signed in on this browser.</p>
        <h2>Checkout</h2>
        <p>The test checkout opens a payment provider’s hosted page. Flagg records the verified result, amount, currency and purchase reference. Card details stay with the provider.</p>
        <h2>Your account</h2>
        <p>Visit your account to see your access and purchase history or sign out of the website.</p>
        <a href="/platform/account/" className="button button-secondary">Account</a>
      </div>
    </article>
  );
}
