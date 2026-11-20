import type { Metadata } from "next";
import Link from "next/link";
import { ArrowRight } from "lucide-react";
import { RoutePreview } from "@/components/route-preview";
import { HeroArtwork } from "@/components/hero-artwork";
import { GameCard } from "@/components/game-card";
import { getGameCatalog } from "@/lib/game-catalog";
import { downloadFor } from "@/lib/server/releases";

export const metadata: Metadata = { alternates: { canonical: "/" } };

const steps = [
  { title: "Choose a game", description: "Find your title and check which platforms have a routing profile." },
  { title: "Compare paths", description: "Flagg compares latency and packet loss across direct and available relay paths." },
  { title: "Play on the selected route", description: "Stay on the direct connection when it measures better." },
];

export default async function Home() {
  const catalog = await getGameCatalog();
  const featuredGames = catalog.filter(({ routingStatus }) => routingStatus === "profile_approved").slice(0, 4);
  const canDownload = (["windows", "android", "ios"] as const).some(downloadFor);
  return (
    <div className="home-page">
      <section className="container hero-grid" aria-labelledby="hero-heading">
        <div className="hero-copy">
          <h1 id="hero-heading">
            Pick your game.
            <em>Find a lower-ping route.</em>
          </h1>
          <p className="hero-description">Compare your normal connection with a regional relay. Keep the faster path to your game.</p>
          <div className="actions">
            <Link href="/games" className="button button-primary">Browse games <ArrowRight size={17} aria-hidden="true" /></Link>
            <Link href="/downloads" className="button button-secondary">{canDownload ? "Get Flagg" : "Check app availability"}</Link>
          </div>
          {!canDownload && <p className="hero-release">Windows, Android and iOS apps are in development.</p>}
        </div>
        <RoutePreview><HeroArtwork /></RoutePreview>
      </section>

      <section className="home-band" aria-labelledby="steps-heading">
        <div className="container">
          <div className="section-heading"><h2 id="steps-heading">How it works</h2></div>
          <div className="steps-grid">
            {steps.map(({ title, description }) => (
              <div className="home-step" key={title}>
                <h3>{title}</h3>
                <p>{description}</p>
              </div>
            ))}
          </div>
        </div>
      </section>

      {featuredGames.length > 0 && <section className="home-band" aria-labelledby="game-heading">
        <div className="container">
          <div className="section-heading">
            <h2 id="game-heading">Approved relay profiles</h2>
            <Link href="/games" className="text-link">Browse the library <ArrowRight size={16} aria-hidden="true" /></Link>
          </div>
          <div className="game-grid home-games">
            {featuredGames.map((game) => <GameCard key={game.slug} game={game} />)}
          </div>
        </div>
      </section>}
    </div>
  );
}
