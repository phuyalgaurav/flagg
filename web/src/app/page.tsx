import type { Metadata } from "next";
import Link from "next/link";
import { GameCard } from "@/components/game-card";
import { HeroArtwork } from "@/components/hero-artwork";
import { RoutePreview } from "@/components/route-preview";
import { getGameCatalog } from "@/lib/game-catalog";
import contract from "@/lib/product-contract.json";
import { downloadFor } from "@/lib/server/releases";

export const metadata: Metadata = { alternates: { canonical: "/" } };

export default async function Home() {
  const catalog = await getGameCatalog();
  const featured = catalog.filter(({ routingStatus }) => routingStatus === "profile_approved").slice(0, 4);
  const canDownload = (["windows", "android", "ios"] as const).some(downloadFor);
  const freeHours = contract.freeSeconds / 3600;

  return (
    <div className="home-page">
      <section className="launch-hero" aria-labelledby="hero-heading">
        <HeroArtwork />
        <div className="container launch-hero-inner">
          <div className="launch-copy">
            <h1 id="hero-heading">
              <span>Pick your game.</span>
              <em>Check your route.</em>
            </h1>
            <p>Compare your normal connection with a regional relay. Flagg keeps the better measured path to the game.</p>
            <div className="actions">
              <Link href="/games" className="button button-primary">Explore games</Link>
              <Link href="/downloads" className="button button-hero">{canDownload ? "Get Flagg" : "App availability"}</Link>
            </div>
          </div>
        </div>
      </section>

      <section className="route-section" id="route-demo" aria-labelledby="route-heading">
        <div className="container route-section-inner">
          <div className="route-intro">
            <h2 id="route-heading">Compare direct and relay routes.</h2>
            <p>Flagg checks latency and packet loss on both paths. If your direct connection performs better, Flagg keeps it.</p>
          </div>
          <RoutePreview />
        </div>
      </section>

      {featured.length > 0 && (
        <section className="featured-section" aria-labelledby="game-heading">
          <div className="container">
            <div className="section-heading">
              <div>
                <h2 id="game-heading">Game library</h2>
                <p>Explore titles with approved relay profiles.</p>
              </div>
              <Link href="/games" className="text-link">See all games</Link>
            </div>
            <div className="game-grid home-games">
              {featured.map((game) => <GameCard key={game.slug} game={game} />)}
            </div>
          </div>
        </section>
      )}

      <section className="home-pass" aria-labelledby="pass-heading">
        <div className="container home-pass-inner">
          <div>
            <h2 id="pass-heading">Start with {freeHours === 1 ? "one free hour" : `${freeHours} free hours`}.</h2>
            <p>When you need more optimized play time, choose a prepaid pass.</p>
          </div>
          <Link href="/pricing" className="button button-primary">See plans</Link>
        </div>
      </section>
    </div>
  );
}
