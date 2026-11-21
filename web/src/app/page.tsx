import type { Metadata } from "next";
import Link from "next/link";
import { GameCard } from "@/components/game-card";
import { HeroArtwork } from "@/components/hero-artwork";
import { HeroLatency } from "@/components/hero-latency";
import { PlanComparison } from "@/components/plan-comparison";
import { RoutePreview } from "@/components/route-preview";
import { getGameCatalog } from "@/lib/game-catalog";
import { gameArt } from "@/lib/games";
import { checkoutCatalog } from "@/lib/server/catalog";
import { downloadFor } from "@/lib/server/releases";

export const metadata: Metadata = { alternates: { canonical: "/" } };

const openingGames = ["pubg-mobile", "valorant", "counter-strike-2", "pubg-battlegrounds", "free-fire", "mobile-legends"];
const sampleDirectRtt = [84, 76, 68, 89, 71, 78];
const sampleImprovement = [24, 22, 25, 21, 23, 20];

export default async function Home() {
  const [catalog, plans] = await Promise.all([getGameCatalog(), checkoutCatalog()]);
  const featured = catalog.filter(({ routingStatus }) => routingStatus === "profile_approved").slice(0, 4);
  const orderedGames = [
    ...openingGames.flatMap((slug) => catalog.filter((game) => game.slug === slug)),
    ...catalog.filter(({ slug }) => !openingGames.includes(slug)),
  ];
  const examples = orderedGames.map((game, index) => {
    const direct = sampleDirectRtt[index % sampleDirectRtt.length];
    return {
      slug: game.slug,
      title: game.title,
      artwork: gameArt(game),
      direct,
      relay: direct - sampleImprovement[index % sampleImprovement.length],
    };
  });
  const canDownload = (["windows", "android", "ios"] as const).some(downloadFor);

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
            <HeroLatency examples={examples} />
          </div>
        </div>
      </section>

      <section className="home-plans" id="plans" aria-labelledby="home-plans-heading">
        <div className="container">
          <div className="section-heading">
            <div>
              <h2 id="home-plans-heading">Flagg plans</h2>
              <p>Start free. Renew prepaid passes when you choose.</p>
            </div>
            <Link href="/pricing" className="text-link">Plans and app availability</Link>
          </div>
          <PlanComparison catalog={plans} headingLevel="h3" />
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
    </div>
  );
}
