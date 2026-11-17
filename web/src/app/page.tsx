import Link from "next/link";
import { ArrowDown, ArrowRight, Gamepad2, Monitor, Route, Smartphone, Wallet } from "lucide-react";
import { RoutePreview } from "@/components/route-preview";

const platforms = [
  { title: "Desktop games", games: "Valorant · Counter-Strike 2 · Dota 2", view: "PC", icon: Monitor },
  { title: "Mobile games", games: "PUBG MOBILE · Mobile Legends", view: "Android & iOS", icon: Smartphone },
];

export default function Home() {
  return (
    <>
      <section className="hero">
        <div className="container hero-grid">
          <div className="hero-copy">
            <div className="eyebrow hero-kicker"><span /> Made for players in Nepal</div>
            <h1>Pick your game.<br /><em>Find a better route.</em></h1>
            <p>Flagg compares routes for your game. Start with one hour of optimized routing free per account.</p>
            <div className="hero-actions">
              <Link href="/pricing" className="button button-primary">See plans <ArrowRight size={17} aria-hidden="true" /></Link>
              <Link href="#games" className="button button-secondary">Explore games <ArrowDown size={15} aria-hidden="true" /></Link>
            </div>
          </div>
          <RoutePreview />
        </div>
      </section>
      <section id="games" className="section container">
        <div className="section-heading">
          <div><p className="eyebrow">Game library</p><h2>Find what you play.</h2></div>
          <p>Featured titles from the Flagg design. Support depends on your platform and game version.</p>
        </div>
        <div className="platform-grid">
          {platforms.map(({ title, games, view, icon: Icon }) => (
            <article key={title} className="platform-card panel">
              <span className="platform-icon"><Icon size={23} aria-hidden="true" /></span>
              <div><p className="eyebrow">{view}</p><h3>{title}</h3><p>{games}</p></div>
            </article>
          ))}
        </div>
      </section>
      <section className="section section-steps">
        <div className="container">
          <h2>How Flagg works</h2>
          <div className="steps-grid">
            <article><Gamepad2 aria-hidden="true" /><h3>Pick a game</h3><p>Open Flagg on the device you play on and choose your game.</p></article>
            <article><Route aria-hidden="true" /><h3>Check the route</h3><p>Flagg compares available routes and shows the result before you play.</p></article>
            <article><Wallet aria-hidden="true" /><h3>Buy on either device</h3><p>Use your Google account to buy from your computer or phone browser and find your access under Account.</p></article>
          </div>
        </div>
      </section>
    </>
  );
}
