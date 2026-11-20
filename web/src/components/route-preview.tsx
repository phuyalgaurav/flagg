"use client";

import { useState } from "react";
import { Activity, Crosshair, Radio, Route } from "lucide-react";

const examples = [
  { title: "VALORANT", direct: 102, relay: 78, via: "Singapore" },
  { title: "PUBG MOBILE", direct: 116, relay: 91, via: "India" },
  { title: "Counter-Strike 2", direct: 43, relay: 55, via: "India" },
] as const;

export function RoutePreview() {
  const [selected, setSelected] = useState(0);
  const game = examples[selected];
  const directWins = game.direct <= game.relay;

  return (
    <section className="route-preview" aria-label="Interactive route preview">
      <header className="preview-head">
        <span><Activity size={19} aria-hidden="true" /> Route comparison</span>
        <span className="data-label">Example data</span>
      </header>
      <div className="preview-controls" role="group" aria-label="Choose a game to preview">
        {examples.map((option, index) => (
          <button key={option.title} type="button" aria-pressed={index === selected} onClick={() => setSelected(index)}>
            {option.title}
          </button>
        ))}
      </div>
      <div className="preview-results" aria-live="polite">
        <div className="preview-metrics">
          <div className={directWins ? "metric metric-selected" : "metric"}>
            <span>Direct path</span>
            <strong>{game.direct} <small>ms</small></strong>
          </div>
          <div className={directWins ? "metric" : "metric metric-selected"}>
            <span>{game.via} relay</span>
            <strong>{game.relay} <small>ms</small></strong>
          </div>
        </div>
        <div className="preview-path">
          <Radio size={19} aria-hidden="true" />
          <span className="path-segment" />
          {!directWins && <><Route size={18} aria-hidden="true" /><span className="path-segment" /></>}
          <Crosshair size={19} aria-hidden="true" />
        </div>
        <p>{directWins ? "Direct is faster in this example." : game.direct - game.relay + " ms lower on the relay in this example."}</p>
      </div>
      <p className="preview-foot">Round-trip time to the same destination.</p>
    </section>
  );
}
