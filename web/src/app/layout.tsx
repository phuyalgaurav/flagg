import type { Metadata } from "next";
import Image from "next/image";
import Link from "next/link";
import { ArrowUpRight } from "lucide-react";
import "./globals.css";

export const metadata: Metadata = {
  title: { default: "Flagg — Game Route Optimizer", template: "%s · Flagg" },
  description: "Check the connection for your favorite game. Manage Flagg access on your computer or phone.",
};

function Brand() {
  return (
    <Link href="/" className="wordmark" aria-label="Flagg home">
      <Image src="/brand/flagg-logo.svg" alt="" width={108} height={30} unoptimized />
    </Link>
  );
}

export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="en">
      <body>
        <a className="skip-link" href="#main">Skip to content</a>
        <header className="site-header">
          <div className="container site-header-inner">
            <Brand />
            <nav aria-label="Main navigation" className="site-nav">
              <Link href="/#games">Games</Link>
              <Link href="/pricing">Pricing</Link>
              <Link href="/account" className="button button-secondary nav-account">
                Account <ArrowUpRight size={15} aria-hidden="true" />
              </Link>
            </nav>
          </div>
        </header>
        <main id="main">{children}</main>
        <footer className="site-footer">
          <div className="container footer-inner">
            <Brand />
            <p>Game route optimization for Nepal.</p>
            <nav aria-label="Footer navigation">
              <Link href="/pricing">Pricing</Link>
              <Link href="/account">Account</Link>
              <Link href="/privacy">Privacy</Link>
            </nav>
          </div>
        </footer>
      </body>
    </html>
  );
}
