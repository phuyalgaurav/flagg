import type { Metadata } from "next";
import Link from "next/link";

export const metadata: Metadata = { title: "Privacy" };

export default function PrivacyPage() {
  return (
    <article className="container narrow-page">
      <p className="eyebrow">Flagg account</p>
      <h1>Privacy</h1>
      <div className="panel policy-copy">
        <h2>Google sign-in</h2>
        <p>Flagg uses Supabase Auth to sign you in with Google. Your account uses the identity returned by Google and an account identifier in Supabase.</p>
        <h2>Checkout</h2>
        <p>The test checkout opens a payment provider’s hosted page. Flagg records the verified result, amount, currency and purchase reference. Card details stay with the provider.</p>
        <h2>Your account</h2>
        <p>Visit your account to see your access and purchase history or sign out of the website.</p>
        <Link href="/account" className="button button-secondary">Account</Link>
      </div>
    </article>
  );
}
