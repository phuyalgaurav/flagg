"use client";

import Image from "next/image";
import { useState } from "react";

const artwork = [
  { title: "Free Fire", character: "Kelly", portrait: "kelly" },
  { title: "League of Legends", character: "Ahri", portrait: "ahri" },
  { title: "VALORANT", character: "Jett", portrait: "jett" },
  { title: "PUBG MOBILE", character: "Classic battlegrounds fighter", portrait: "pubg" },
  { title: "Mobile Legends", character: "Miya", portrait: "miya" },
] as const;

const examples = [
  { title: "VALORANT", platform: "Windows", direct: 84, relay: 58, via: "Singapore" },
  { title: "PUBG MOBILE", platform: "Mobile", direct: 116, relay: 91, via: "India" },
  { title: "Counter-Strike 2", platform: "Windows", direct: 43, relay: 55, via: "India" },
] as const;

export function RoutePreview() {
  const [selected, setSelected] = useState(0);
  const game = examples[selected];
  const directWins = game.direct <= game.relay;
  const scale = Math.max(game.direct, game.relay);

  return (
    <section className="route-preview" aria-label="Interactive route preview">
      <header className="preview-head">
        <span>Flagg / {game.platform}</span>
        <span className="data-label">Sample route demo</span>
      </header>

      <figure className="hero-lineup" aria-label="Official game artwork">
        {artwork.map(({ title, character, portrait }) => (
          <div className={"lineup-panel lineup-" + portrait} key={portrait}>
            <Image src={"/art/hero/" + portrait + ".webp"} alt={character + " from " + title} fill unoptimized />
          </div>
        ))}
      </figure>

      <div className="preview-controls" role="group" aria-label="Choose a game to preview">
        {examples.map((option, index) => (
          <button key={option.title} type="button" aria-pressed={index === selected} onClick={() => setSelected(index)}>
            {option.title}
          </button>
        ))}
      </div>

      <div className="preview-results" aria-live="polite" aria-atomic="true">
        <div className="preview-metrics">
          <div className={directWins ? "metric metric-selected" : "metric"}>
            <span>Direct</span>
            <strong>{game.direct} <small>ms</small></strong>
            <div className="metric-track" aria-hidden="true"><span style={{ width: game.direct / scale * 100 + "%" }} /></div>
          </div>
          <div className={directWins ? "metric" : "metric metric-selected"}>
            <span>Via Flagg <span className="metric-location">· {game.via}</span></span>
            <strong>{game.relay} <small>ms</small></strong>
            <div className="metric-track" aria-hidden="true"><span style={{ width: game.relay / scale * 100 + "%" }} /></div>
          </div>
        </div>
        <p className="preview-foot">Illustrative measurements. Your connection may vary.</p>
        <p className="preview-selection">{directWins ? "Direct route selected" : "Flagg route selected"} <span>·</span> {Math.abs(game.direct - game.relay)} ms lower</p>
      </div>
    </section>
  );
}
