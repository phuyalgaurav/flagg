import type { Metadata } from "next";
import Link from "next/link";
import { ArrowRight, Crosshair, Radio, Route } from "lucide-react";
import { RoutePreview } from "@/components/route-preview";

export const metadata: Metadata = { alternates: { canonical: "/" } };

const steps = [
  { Icon: Crosshair, title: "Pick your game", description: "Check the library for planned Windows and mobile support." },
  { Icon: Route, title: "Check the route", description: "Compare latency, jitter and packet loss." },
  { Icon: Radio, title: "Queue up", description: "Play on the best measured connection." },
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
          <p className="hero-description">Pick your game. Flagg is built to compare direct and relay connections and select the best measured path.</p>
          <div className="actions">
            <Link href="/pricing" className="button button-primary">
              <span className="hero-title-desktop">Find your route</span>
              <span className="hero-title-phone">See plans &amp; downloads</span>
              <ArrowRight size={17} aria-hidden="true" />
            </Link>
            <a href="/platform/sign-in/" className="button button-secondary">Sign in with Google</a>
          </div>
          <p className="hero-note">One free hour at launch · No card required</p>
        </div>
        <RoutePreview />
      </section>

      <section className="home-steps" aria-labelledby="steps-heading">
        <h2 id="steps-heading">Your game. One click closer.</h2>
        <div className="steps-grid">
          {steps.map(({ Icon, title, description }) => (
            <div className="home-step" key={title}>
              <Icon size={20} aria-hidden="true" />
              <h3>{title}</h3>
              <p>{description}</p>
            </div>
          ))}
        </div>
        <div className="home-links">
          <a href="/platform/account/" className="button button-secondary home-account">Account</a>
          <Link href="/games" className="button button-secondary">Browse the game library <ArrowRight size={17} aria-hidden="true" /></Link>
        </div>
      </section>
    </div>
  );
}
