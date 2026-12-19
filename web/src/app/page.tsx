import type { Metadata } from "next";
import Link from "next/link";
import { ArrowRight, Gamepad2, Timer, Zap } from "lucide-react";
import { GameCard } from "@/components/game-card";
import { HeroArtwork } from "@/components/hero-artwork";
import { getGameCatalog } from "@/lib/game-catalog";
import { gameArt } from "@/lib/games";
import { downloadFor } from "@/lib/server/releases";

export const metadata: Metadata = { alternates: { canonical: "/" } };

const playerBenefits = [
  { Icon: Gamepad2, title: "Queue where you play", description: "Pick your game and the server region you already use." },
  { Icon: Zap, title: "Let Flagg check the connection", description: "Before you queue, Flagg looks for a faster path and shows you what it measured." },
  { Icon: Timer, title: "See what your hour got you", description: "Your activity shows which games connected through Flagg and how long each session ran." },
];

export default async function Home() {
  const catalog = await getGameCatalog();
  const approved = catalog.filter(({ routingStatus }) => routingStatus === "profile_approved");
  const featured = (approved.length ? approved : catalog.filter(gameArt)).slice(0, 4);
  const canDownload = (["windows", "android", "ios"] as const).some(downloadFor);

  return (
    <div className="home-page">
      <section className="launch-hero" aria-labelledby="hero-heading">
        <HeroArtwork />
        <div className="container launch-hero-inner">
          <div className="launch-copy">
            <h1 id="hero-heading"><span>Stay in</span><em>the fight.</em></h1>
            <p>Flagg looks for a faster way to your game server, so you can spend more time in the match. <strong>Your first hour of optimized play is free.</strong></p>
            <div className="actions">
              <Link href="/downloads" className="button button-primary">{canDownload ? "Get Flagg free" : "See app availability"}</Link>
              <Link href="/games" className="text-link hero-game-link">Find your game <ArrowRight size={16} aria-hidden="true" /></Link>
            </div>
          </div>
        </div>
      </section>

      {featured.length > 0 && (
        <section className="featured-section" aria-labelledby="game-heading">
          <div className="container">
            <div className="section-heading">
              <div>
                <h2 id="game-heading">Find your game.</h2>
                <p>Choose a title to see where you can use Flagg.</p>
              </div>
              <Link href="/games" className="text-link">See all games</Link>
            </div>
            <div className="game-grid home-games">
              {featured.map((game) => <GameCard key={game.slug} game={game} />)}
            </div>
          </div>
        </section>
      )}

      <section className="route-section" id="route-demo" aria-labelledby="route-heading">
        <div className="container route-section-inner">
          <div className="route-intro">
            <h2 id="route-heading">Save your free hour for play.</h2>
            <p>Get set up and check your connection without using any of your free minutes.</p>
          </div>
          <ul className="player-benefits">
            {playerBenefits.map(({ Icon, title, description }) => (
              <li key={title}>
                <Icon size={21} aria-hidden="true" />
                <div><h3>{title}</h3><p>{description}</p></div>
              </li>
            ))}
          </ul>
        </div>
      </section>

      <section className="home-plans" id="plans" aria-labelledby="home-plans-heading">
        <div className="container home-plans-inner">
          <div>
            <h2 id="home-plans-heading">Keep playing with Flagg.</h2>
            <p>Want more after your free hour? Get a 7-, 30-, or 180-day pass. Pay once and renew when you choose.</p>
          </div>
          <Link href="/pricing" className="button button-primary">See prepaid passes</Link>
        </div>
      </section>
    </div>
  );
}
