import type { Metadata } from "next";
import Link from "next/link";
import { ArrowUpRight, Flag } from "lucide-react";
import "./globals.css";

export const metadata: Metadata = {
  title: { default: "Flagg — Game Route Optimizer", template: "%s · Flagg" },
  description: "Check the connection for your favorite game. Manage Flagg access on your computer or phone.",
};

export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="en">
      <body>
        <a className="skip-link" href="#main">Skip to content</a>
        <header className="site-header">
          <div className="container site-header-inner">
            <Link href="/" className="wordmark" aria-label="Flagg home">
              <span className="wordmark-icon"><Flag size={19} fill="currentColor" strokeWidth={1.75} aria-hidden="true" /></span>
              FLAGG
            </Link>
            <nav aria-label="Main navigation" className="site-nav">
              <Link href="/#games">Games</Link>
              <Link href="/pricing">Pricing</Link>
              <a href="/platform/account/" className="button button-secondary nav-account">
                Account <ArrowUpRight size={15} aria-hidden="true" />
              </a>
            </nav>
          </div>
        </header>
        <main id="main">{children}</main>
        <footer className="site-footer">
          <div className="container footer-inner">
            <Link href="/" className="wordmark" aria-label="Flagg home">FLAGG</Link>
            <p>Game route optimization for Nepal.</p>
            <nav aria-label="Footer navigation">
              <Link href="/pricing">Pricing</Link>
              <a href="/platform/account/">Account</a>
              <Link href="/privacy">Privacy</Link>
            </nav>
          </div>
        </footer>
      </body>
    </html>
  );
}
