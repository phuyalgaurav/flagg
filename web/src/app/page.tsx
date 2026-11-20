import type { Metadata } from "next";
import Link from "next/link";
import { ArrowRight, Crosshair, Radio, Route } from "lucide-react";
import { RoutePreview } from "@/components/route-preview";
import { GameCard } from "@/components/game-card";
import { games } from "@/lib/games";

export const metadata: Metadata = { alternates: { canonical: "/" } };

const featuredGames = games.filter(({ slug }) => ["valorant", "pubg-mobile", "mobile-legends"].includes(slug));

const steps = [
  { Icon: Crosshair, title: "Pick your game", description: "Find your title and check the devices in its routing profile." },
  { Icon: Route, title: "Check the route", description: "Compare latency on the direct path and an available regional relay." },
  { Icon: Radio, title: "Play on the faster path", description: "The direct connection stays in use when it measures faster." },
];

export default function Home() {
  return (
    <div className="container home-page">
      <section className="hero-grid" aria-labelledby="hero-heading">
        <div className="hero-copy">
          <p className="eyebrow">Built for your next match</p>
          <h1 id="hero-heading">
            <span className="hero-title-desktop">Less waiting.<br /><em>More play.</em></span>
            <span className="hero-title-phone">Pick your game.<br /><em>Find a lower-ping route.</em></span>
          </h1>
          <p className="hero-description">Game routing for players in Nepal. Try the route demo, then find your game and check its planned platform support.</p>
          <div className="actions">
            <Link href="/games" className="button button-primary">Browse games <ArrowRight size={17} aria-hidden="true" /></Link>
            <Link href="/pricing" className="button button-secondary">Plans &amp; downloads</Link>
          </div>
          <p className="hero-note">Windows · Android · iOS</p>
        </div>
        <RoutePreview />
      </section>

      <section className="home-band" aria-labelledby="game-heading">
        <div className="section-heading">
          <div>
            <h2 id="game-heading">Find your game.</h2>
            <p>See which platforms are planned for each title.</p>
          </div>
          <Link href="/games" className="text-link">View all games <ArrowRight size={16} aria-hidden="true" /></Link>
        </div>
        <div className="game-grid home-games">
          {featuredGames.map((game) => <GameCard key={game.slug} game={game} />)}
        </div>
      </section>

      <section className="home-band" aria-labelledby="steps-heading">
        <div className="section-heading"><h2 id="steps-heading">How Flagg picks a route</h2></div>
        <div className="steps-grid">
          {steps.map(({ Icon, title, description }) => (
            <div className="home-step" key={title}>
              <Icon size={22} aria-hidden="true" />
              <div><h3>{title}</h3><p>{description}</p></div>
            </div>
          ))}
        </div>
      </section>
    </div>
  );
}
