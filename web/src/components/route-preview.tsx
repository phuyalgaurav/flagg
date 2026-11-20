"use client";

import { useState } from "react";

const examples = [
  { id: "apex", title: "Apex Legends", region: "Singapore", direct: 84, relay: 58 },
  { id: "destiny", title: "Destiny 2", region: "Singapore", direct: 80, relay: 52 },
  { id: "counter-strike", title: "Counter-Strike 2", region: "India", direct: 43, relay: 55 },
] as const;

const directVariation = [1, 0, 0, 6, 1, 2, -4, 0, -2, 2, 1];
const relayVariation = [-2, -1, 2, 0, 1, -1, 3, 1, 2, 0, 2];

function tracePoints(median: number, offsets: readonly number[]) {
  return offsets.map((offset, index) => `${index * 32},${100 - (median + offset)}`).join(" ");
}

export function RoutePreview() {
  const [selected, setSelected] = useState(0);
  const game = examples[selected];
  const directWins = game.direct <= game.relay;

  return (
    <section className="route-comparison" aria-label="Sample route check">
      <header className="route-comparison-header">
        <h3>Try a route check</h3>
        <span>Sample data</span>
      </header>
      <div className="example-tabs" role="group" aria-label="Choose a sample game">
        {examples.map((option, index) => (
          <button
            type="button"
            key={option.id}
            aria-pressed={index === selected}
            onClick={() => setSelected(index)}
          >
            {option.title}
          </button>
        ))}
      </div>
      <div className="route-comparison-body" aria-live="polite" aria-atomic="true">
        <div className="route-comparison-context">
          <p>{game.region} game region</p>
          <p className="route-result">{directWins ? "Direct is faster" : "Bengaluru relay is faster"} in this sample</p>
        </div>
        <dl className="route-values" aria-label="Median probe round-trip time">
          <div className={directWins ? "route-value is-faster" : "route-value"}>
            <dt>Direct</dt>
            <dd>{game.direct}<span> ms</span></dd>
          </div>
          <div className={!directWins ? "route-value is-faster" : "route-value"}>
            <dt>Via Bengaluru</dt>
            <dd>{game.relay}<span> ms</span></dd>
          </div>
        </dl>
        <div className="route-chart" aria-hidden="true">
          <span>Sample probe RTT</span>
          <svg viewBox="0 0 320 80" preserveAspectRatio="none" focusable="false">
            <path className="chart-grid" d="M0 10H320 M0 30H320 M0 50H320 M0 70H320" />
            <polyline className="chart-baseline" points={tracePoints(game.direct, directVariation)} />
            <polyline className="chart-selected" points={tracePoints(game.relay, relayVariation)} />
          </svg>
          <div><span>0 seconds</span><span>30 seconds</span></div>
        </div>
      </div>
    </section>
  );
}
