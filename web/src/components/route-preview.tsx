"use client";

import { useState } from "react";
import { ArrowDownRight, CircleCheck, Crosshair, Gamepad2, Radio, Route } from "lucide-react";

const examples = [
  { title: "Valorant", platform: "PC", signal: "V", direct: 102, selected: 78, variant: "violet" },
  { title: "PUBG MOBILE", platform: "Mobile", signal: "P", direct: 116, selected: 91, variant: "amber" },
  { title: "Counter-Strike 2", platform: "PC", signal: "C", direct: 43, selected: 43, variant: "blue" },
] as const;

export function RoutePreview() {
  const [selected, setSelected] = useState(0);
  const game = examples[selected];
  const directWins = game.direct === game.selected;
  return (
    <section className="route-preview" aria-label="Interactive example route test">
      <div className="preview-title">
        <span><Route size={17} aria-hidden="true" /> Route check</span>
        <span className="preview-label"><span /> Example data</span>
      </div>
      <div className="preview-body">
        <div className="preview-game-list" aria-label="Try an example game">
          {examples.map((option, index) => (
            <button key={option.title} aria-pressed={index === selected} onClick={() => setSelected(index)} className="preview-game">
              <span className={`game-emblem ${option.variant}`} aria-hidden="true">{option.signal}</span>
              <span><strong>{option.title}</strong><small>{option.platform}</small></span>
            </button>
          ))}
        </div>
        <div className="preview-reading" aria-live="polite">
          <div className="reading-top">
            <p>{game.title}</p>
            <span className="status"><CircleCheck size={13} aria-hidden="true" />{directWins ? "Direct is best" : "Route ready"}</span>
          </div>
          <div className="reading-number"><strong>{game.selected}</strong><span>ms</span></div>
          <p className="metric-label">Route test latency</p>
          <div className="route-track" aria-hidden="true">
            <span className="route-dot"><Radio size={14} /></span><span className="route-segment" />
            {!directWins && <><span className="route-dot route-relay"><Route size={14} /></span><span className="route-segment" /></>}
            <span className="route-dot"><Crosshair size={14} /></span>
          </div>
          <div className="reading-bottom">
            <span>Direct test <strong>{game.direct} ms</strong></span>
            {!directWins && <span className="savings"><ArrowDownRight size={15} aria-hidden="true" /> {game.direct - game.selected} ms on this test</span>}
          </div>
        </div>
      </div>
      <div className="preview-foot"><Gamepad2 size={15} aria-hidden="true" /> In-game ping can differ from a route test.</div>
    </section>
  );
}
