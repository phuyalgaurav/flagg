"use client";

import { Menu } from "lucide-react";
import Link from "next/link";
import { usePathname } from "next/navigation";
import { useRef } from "react";
import { Brand } from "@/components/brand";
import { navigation } from "@/lib/site";

const links = [{ label: "Home", href: "/" }, ...navigation];

export function SiteNavigation() {
  const pathname = usePathname();
  const menu = useRef<HTMLDetailsElement>(null);

  function closeMenu() {
    if (menu.current) menu.current.open = false;
  }

  function isCurrent(href: string) {
    return pathname === href || (href !== "/" && pathname.startsWith(href + "/"));
  }

  return (
    <>
      <div onClick={closeMenu}>
        <Brand />
      </div>
      <nav aria-label="Main navigation" className="site-nav">
        {links.map(({ href, label }) => (
          <Link key={href} href={href} aria-current={isCurrent(href) ? "page" : undefined}>{label}</Link>
        ))}
      </nav>
      <div className="header-actions">
        <a href="/platform/account/" className="button button-secondary header-signin">My account</a>
        <details ref={menu} className="mobile-menu" onKeyDown={(event) => {
          if (event.key === "Escape") {
            closeMenu();
            menu.current?.querySelector("summary")?.focus();
          }
        }}>
          <summary aria-label="Menu"><Menu size={21} aria-hidden="true" /></summary>
          <nav className="mobile-links" aria-label="Mobile navigation">
            {links.map(({ href, label }) => (
              <Link key={href} href={href} onClick={closeMenu} aria-current={isCurrent(href) ? "page" : undefined}>{label}</Link>
            ))}
          </nav>
        </details>
      </div>
    </>
  );
}
