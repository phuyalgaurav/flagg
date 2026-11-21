import { apexRouteExample as example } from "@/lib/route-examples";

export function HeroLatency() {
  return (
    <div className="hero-latency">
      <a href="#route-demo" className="hero-latency-link">{example.title} · Sample probe RTT</a>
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
        <svg className="hero-latency-chart" viewBox="0 0 136 46" fill="none" aria-hidden="true" focusable="false">
          <path className="hero-latency-grid" d="M3 12H133 M3 35H133" />
          <path className="hero-latency-trace" pathLength="1" d="M3 12H43L54 8L64 15L76 33L88 37L100 35H131" />
          <circle className="hero-latency-end" cx="131" cy="35" r="3" />
        </svg>
      </div>
    </div>
  );
}
