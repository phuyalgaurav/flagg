import type { Metadata } from "next";
import Link from "next/link";
import { ArrowRight } from "lucide-react";
import { RoutePreview } from "@/components/route-preview";
import { HeroArtwork } from "@/components/hero-artwork";
import { GameCard } from "@/components/game-card";
import { games } from "@/lib/games";

export const metadata: Metadata = { alternates: { canonical: "/" } };

const featuredGames = games.filter(({ slug }) => ["valorant", "pubg-mobile", "mobile-legends"].includes(slug));

const steps = [
  { title: "Choose a game", description: "Find your title and check which platforms have a routing profile." },
  { title: "Compare paths", description: "Flagg compares latency and packet loss across direct and available relay paths." },
  { title: "Play on the selected route", description: "Stay on the direct connection when it measures better." },
];

export default function Home() {
  return (
    <div className="home-page">
      <section className="container hero-grid" aria-labelledby="hero-heading">
        <div className="hero-copy">
          <h1 id="hero-heading">
            Pick your game.<br />
            <span>Find a lower-</span><wbr /><em>ping route.</em>
          </h1>
          <p className="hero-description">Flagg compares routes for supported games and uses a relay when it measures better.</p>
          <div className="actions">
            <Link href="/pricing" className="button button-primary">See plans &amp; downloads</Link>
            <a href="/platform/sign-in/" className="button button-secondary">Sign in with Google</a>
          </div>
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

      <section className="home-band" aria-labelledby="game-heading">
        <div className="container">
          <div className="section-heading">
            <h2 id="game-heading">Find your game</h2>
            <Link href="/games" className="text-link">Browse the library <ArrowRight size={16} aria-hidden="true" /></Link>
          </div>
          <div className="game-grid home-games">
            {featuredGames.map((game) => <GameCard key={game.slug} game={game} />)}
          </div>
        </div>
      </section>
    </div>
  );
}
