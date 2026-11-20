import type { Metadata } from "next";
import Image from "next/image";
import Link from "next/link";
import { Crosshair, Globe, Radio, Route } from "lucide-react";
import { GameCard } from "@/components/game-card";
import { RoutePreview } from "@/components/route-preview";
import { games } from "@/lib/games";
import contract from "@/lib/product-contract.json";

export const metadata: Metadata = { alternates: { canonical: "/" } };

const featured = games.filter((game) => ["valorant", "pubg-mobile", "mobile-legends"].includes(game.slug));

export default function Home() {
  return (
    <>
      <section className="hero">
        <Image className="hero-art" src="/art/route-night.webp" alt="" fill preload sizes="100vw" />
        <div className="container hero-grid">
          <div className="hero-copy">
            <p className="eyebrow hero-kicker"><Radio size={16} aria-hidden="true" /> Game routing preview</p>
            <h1>Game routing<br />built for <em>Nepal.</em></h1>
            <p>See how Flagg will compare direct and regional relay paths for the games you play.</p>
            <div className="actions">
              <Link href="/games" className="button button-primary">Explore games</Link>
              <Link href="/downloads" className="button button-secondary">Get Flagg</Link>
            </div>
            <p className="hero-platforms">Windows · Android · iOS</p>
          </div>
          <RoutePreview />
        </div>
      </section>

      <section className="section container" aria-labelledby="games-heading">
        <div className="section-heading">
          <div>
            <h2 id="games-heading">Find your game.</h2>
            <p>Explore the game profiles planned for desktop and mobile.</p>
          </div>
          <Link href="/games" className="button button-secondary">See all games</Link>
        </div>
        <div className="game-grid">
          {featured.map((game) => <GameCard game={game} key={game.slug} />)}
        </div>
      </section>

      <section className="section network-section" aria-labelledby="network-heading">
        <div className="container network-grid">
          <div className="network-copy">
            <h2 id="network-heading">How Flagg compares routes</h2>
            <ul className="feature-lines">
              <li><Crosshair size={21} aria-hidden="true" /><div><h3>Pick a game and server region</h3><p>Each comparison uses the same game destination.</p></div></li>
              <li><Route size={21} aria-hidden="true" /><div><h3>Compare direct and relay paths</h3><p>Flagg tests the direct connection and a regional relay with the same method.</p></div></li>
              <li><Radio size={21} aria-hidden="true" /><div><h3>Use the better path</h3><p>When direct is faster, your normal connection stays in use.</p></div></li>
            </ul>
          </div>
          <div className="panel region-panel">
            <Globe size={29} aria-hidden="true" />
            <h3>Planned relay locations</h3>
            <div className="region-list">
              {contract.regions.map((region) => (
                <div key={region.id}><span>{region.label}</span></div>
              ))}
            </div>
            <p>Relay location and game-server region are separate choices.</p>
          </div>
        </div>
      </section>

      <section className="container section" aria-labelledby="home-pass-heading">
        <div className="pass-banner">
          <div>
            <h2 id="home-pass-heading">Prepaid passes</h2>
            <p>Compare 7-, 30-, and 180-day passes. Renew when you need more time.</p>
          </div>
          <Link href="/pricing" className="button button-primary">Compare passes</Link>
        </div>
      </section>
    </>
  );
}
