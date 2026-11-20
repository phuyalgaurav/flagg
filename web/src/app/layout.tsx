import type { Metadata } from "next";
import Link from "next/link";
import { Menu } from "lucide-react";
import { Brand } from "@/components/brand";
import { navigation, publicOrigin } from "@/lib/site";
import "./globals.css";

const socialImage = { url: "/brand/flagg-social.png", width: 1200, height: 630, alt: "Flagg" };

export const metadata: Metadata = {
  metadataBase: new URL(publicOrigin),
  title: { default: "Flagg · Game Routing for Nepal", template: "%s · Flagg" },
  description: "Explore Flagg’s game routing preview, planned Windows and mobile releases, and prepaid passes for players in Nepal.",
  openGraph: {
    type: "website",
    siteName: "Flagg",
    images: [socialImage],
  },
  twitter: { card: "summary_large_image", images: [socialImage] },
};

export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="en">
      <head><link rel="stylesheet" href="/flagg-tokens.css" /></head>
      <body>
        <a className="skip-link" href="#main">Skip to content</a>
        <header className="site-header">
          <div className="container site-header-inner">
            <Brand />
            <nav aria-label="Main navigation" className="site-nav">
              <Link href="/" className="button button-secondary">Home</Link>
              <Link href="/games" className="button button-secondary">Games</Link>
              <Link href="/pricing" className="button button-secondary">Plans &amp; downloads</Link>
            </nav>
            <div className="header-actions">
              <a href="/platform/sign-in/" className="button button-secondary header-signin">Google sign-in</a>
              <details className="mobile-menu">
                <summary aria-label="Menu"><Menu size={23} aria-hidden="true" /></summary>
                <nav className="mobile-links" aria-label="Main navigation">
                  <Link href="/">Home</Link>
                  <Link href="/games">Games</Link>
                  <Link href="/pricing">Plans &amp; downloads</Link>
                  <Link href="/support">Support</Link>
                </nav>
              </details>
            </div>
          </div>
        </header>
        <main id="main">{children}</main>
        <footer className="site-footer">
          <div className="container footer-inner">
            <div className="footer-brand"><Brand /><p>Windows / Android / iOS</p></div>
            <nav aria-label="Explore Flagg">
              {navigation.map(({ href, label }) => <Link key={href} href={href}>{label}</Link>)}
            </nav>
            <nav aria-label="Account and privacy">
              <a href="/platform/account/">Account</a>
              <a href="/platform/account/receipts/">Receipts</a>
              <Link href="/privacy">Privacy</Link>
            </nav>
            <p className="publisher-credit">Game artwork belongs to its respective publishers. Flagg is independent.</p>
          </div>
        </footer>
      </body>
    </html>
  );
}
