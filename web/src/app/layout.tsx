import type { Metadata } from "next";
import Link from "next/link";
import { Brand } from "@/components/brand";
import { SiteNavigation } from "@/components/site-navigation";
import { navigation, publicOrigin } from "@/lib/site";
import "./globals.css";

const socialImage = { url: "/brand/flagg-social.png", width: 1200, height: 630, alt: "Flagg" };

export const metadata: Metadata = {
  metadataBase: new URL(publicOrigin),
  title: { default: "Flagg · Game Connection Optimizer", template: "%s · Flagg" },
  description: "Give your next match a better connection. Flagg finds faster paths to supported games and gives you one free hour of optimized play.",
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
            <SiteNavigation />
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
              <a href="/platform/account/orders/">Orders</a>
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
