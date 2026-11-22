"use client";

import { ChevronLeft, ChevronRight, Pause, Play } from "lucide-react";
import Image from "next/image";
import Link from "next/link";
import { useEffect, useState, useSyncExternalStore } from "react";

export type LatencyExample = {
  slug: string;
  title: string;
  artwork: string | null;
  direct: number;
  relay: number;
};

const rotationMs = 4500;
const motionQuery = "(prefers-reduced-motion: reduce)";

function subscribeToMotionPreference(onChange: () => void) {
  const preference = window.matchMedia(motionQuery);
  preference.addEventListener("change", onChange);
  return () => preference.removeEventListener("change", onChange);
}

function prefersReducedMotion() {
  return window.matchMedia(motionQuery).matches;
}

export function HeroLatency({ examples }: { examples: readonly LatencyExample[] }) {
  const [selected, setSelected] = useState(0);
  const [playPreference, setPlayPreference] = useState<boolean | null>(null);
  const reduceMotion = useSyncExternalStore(subscribeToMotionPreference, prefersReducedMotion, () => true);
  const playing = playPreference ?? !reduceMotion;
  const total = examples.length;
  const canRotate = total > 1;
  const example = examples[selected] ?? examples[0];

  useEffect(() => {
    if (!playing || !canRotate) return;
    const timer = window.setInterval(() => {
      if (!document.hidden) setSelected((index) => (index + 1) % total);
    }, rotationMs);
    return () => window.clearInterval(timer);
  }, [playing, canRotate, total]);

  function step(direction: number) {
    setPlayPreference(false);
    setSelected((index) => (index + direction + total) % total);
  }

  if (!example) return null;
  const improvement = example.direct - example.relay;
  const endY = 12 + Math.min(improvement / 2, 28);

  return (
    <section className="hero-latency" aria-label="Sample game latency comparisons">
      <div className="hero-latency-heading">
        <a href="#route-demo" className="hero-latency-link">Sample probe RTT</a>
        {canRotate && (
          <div className="hero-latency-controls" role="group" aria-label="Rotate game examples">
            <button type="button" aria-label="Previous game example" onClick={() => step(-1)}>
              <ChevronLeft size={17} aria-hidden="true" />
            </button>
            <button
              type="button"
              aria-label={playing ? "Pause game rotation" : "Play game rotation"}
              onClick={() => setPlayPreference(!playing)}
            >
              {playing ? <Pause size={15} aria-hidden="true" /> : <Play size={15} aria-hidden="true" />}
            </button>
            <button type="button" aria-label="Next game example" onClick={() => step(1)}>
              <ChevronRight size={17} aria-hidden="true" />
            </button>
          </div>
        )}
      </div>

      <div aria-live={playing ? "off" : "polite"} aria-atomic="true">
        <div className="hero-latency-game">
          {example.artwork && <Image src={example.artwork} alt="" width={42} height={24} />}
          <Link href={"/games/" + example.slug} prefetch={false}>{example.title}</Link>
          <strong>{improvement} ms faster</strong>
        </div>

        <div className="hero-latency-comparison">
          <dl className="hero-latency-values">
            <div>
              <dt>Direct</dt>
              <dd>{example.direct}<span> ms</span></dd>
            </div>
            <div>
              <dt>Via Flagg</dt>
              <dd>{example.relay}<span> ms</span></dd>
            </div>
          </dl>
          <svg
            key={example.slug}
            className="hero-latency-chart"
            viewBox="0 0 136 46"
            fill="none"
            aria-hidden="true"
            focusable="false"
          >
            <path className="hero-latency-grid" d={`M3 12H133 M3 ${endY}H133`} />
            <path
              className="hero-latency-trace"
              pathLength="1"
              d={`M3 12H43L54 8L64 15L76 ${endY - 2}L88 ${endY + 2}L100 ${endY}H131`}
            />
            <circle className="hero-latency-end" cx="131" cy={endY} r="3" />
          </svg>
        </div>
      </div>
    </section>
  );
}
