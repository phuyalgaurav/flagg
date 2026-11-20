"use client";

import Image from "next/image";
import { Check, ChevronDown, ChevronRight } from "lucide-react";
import { useState } from "react";

const examples = [
  { title: "Apex Legends", cover: "apex-legends", region: "Singapore", direct: 84, relay: 58 },
  { title: "Destiny 2", cover: "destiny-2", region: "Singapore", direct: 80, relay: 52 },
  { title: "Counter-Strike 2", cover: "counter-strike-2", region: "India", direct: 43, relay: 55 },
] as const;

const directVariation = [1, 0, 0, 6, 1, 2, -4, 0, -2, 2, 1];
const relayVariation = [-2, -1, 2, 0, 1, -1, 3, 1, 2, 0, 2];

function tracePoints(baseline: number, variation: number[], scale: number) {
  return variation.map((offset, index) => `${index * 32},${78 - (baseline + offset) * 68 / scale}`).join(" ");
}

export function RoutePreview({ children }: { children: React.ReactNode }) {
  const [selected, setSelected] = useState(0);
  const game = examples[selected];
  const directWins = game.direct <= game.relay;
  const best = Math.min(game.direct, game.relay);
  const delta = Math.abs(game.direct - game.relay);
  const scale = Math.max(game.direct, game.relay) + 6;

  return (
    <section className="route-preview" aria-label="Interactive sample route comparison">
      <header className="preview-head">
        <h2>Route demo</h2>
        <span className="data-label">Sample data</span>
      </header>
      {children}
      <div className="preview-content">
        <div className="preview-controls" role="group" aria-label="Choose a game to preview">
          {examples.map((option, index) => (
            <button key={option.cover} type="button" aria-pressed={index === selected} onClick={() => setSelected(index)}>
              <span className="preview-game-thumb">
                <Image src={`/art/games/${option.cover}.webp`} alt="" fill sizes="44px" />
              </span>
              <span className="preview-game-label">
                <strong>{option.title}</strong>
                <small>{option.region}</small>
              </span>
              {index === selected ? <Check size={15} aria-hidden="true" /> : <ChevronRight size={15} aria-hidden="true" />}
            </button>
          ))}
        </div>

        <label className="preview-mobile-picker">
          <span className="preview-game-thumb" aria-hidden="true">
            <Image src={`/art/games/${game.cover}.webp`} alt="" fill sizes="44px" />
          </span>
          <span className="preview-game-label" aria-hidden="true">
            <strong>{game.title}</strong>
            <small>{game.region}</small>
          </span>
          <ChevronDown size={16} aria-hidden="true" />
          <span className="sr-only">Choose a game to preview</span>
          <select value={selected} onChange={(event) => setSelected(Number(event.target.value))}>
            {examples.map((option, index) => <option key={option.cover} value={index}>{option.title}</option>)}
          </select>
        </label>

        <div className="preview-results" aria-live="polite" aria-atomic="true">
          <h3>Route comparison</h3>
          <div className="preview-result-main">
            <div><strong>{best}</strong> <span>ms {directWins ? "direct" : "via Flagg"}</span></div>
            <span className="preview-delta">−{delta} ms</span>
          </div>
          <p className="preview-outcome">{directWins ? "Direct is faster in this example" : "Relay is faster in this example"}</p>
          <dl className="preview-values">
            <div className={directWins ? "preview-value is-faster" : "preview-value"}>
              <dt>Direct</dt><dd>{game.direct} ms</dd>
            </div>
            <div className={directWins ? "preview-value" : "preview-value is-faster"}>
              <dt>Via Bengaluru</dt><dd>{game.relay} ms</dd>
            </div>
          </dl>
          <div className="preview-chart">
            <p>Sample latency over 30 seconds</p>
            <svg viewBox="0 0 320 84" preserveAspectRatio="none" aria-hidden="true">
              <path className="chart-grid" d="M0 20H320 M0 42H320 M0 64H320" />
              <polyline className={directWins ? "chart-selected" : "chart-baseline"} points={tracePoints(game.direct, directVariation, scale)} />
              <polyline className={directWins ? "chart-baseline" : "chart-selected"} points={tracePoints(game.relay, relayVariation, scale)} />
            </svg>
          </div>
        </div>
      </div>
    </section>
  );
}
