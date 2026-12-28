// Project a height field into a wireframe from back to front.
function point(i: number, j: number) {
  const peak = (x: number, y: number, width: number, depth: number) =>
    Math.exp(-(((i - x) / width) ** 2 + ((j - y) / depth) ** 2));
  const height =
    148 * peak(18, 11, 8, 9) +
    112 * peak(39, 20, 10, 12) +
    62 * peak(4, 27, 8, 8) +
    50 * peak(26, 35, 8, 7);
  const ridge =
    1 + 0.09 * Math.sin(i * 0.8 + j * 0.4) + 0.045 * Math.cos(j * 1.1 - i);
  return [
    Math.round(85 + i * 12 - j * 3.3),
    Math.round(192 + j * 5 - i * 0.82 - height * ridge),
  ];
}

export function Terrain() {
  const rows = Array.from({ length: 43 }, (_, j) =>
    Array.from({ length: 51 }, (_, i) => point(i, j))
  );
  const stops = [
    { x: 81, y: 301, name: "PLAYER" },
    { x: 302, y: 151, name: "RELAY" },
    { x: 532, y: 92, name: "SERVER" },
  ];
  const route = "M81 301 Q164 153 302 151 Q413 37 532 92";
  return (
    <svg
      viewBox="0 0 610 420"
      role="img"
      aria-label="An illustrative route from player to relay to game server over a wireframe landscape"
    >
      <defs>
        <radialGradient id="fade">
          <stop offset=".5" stopColor="white" />
          <stop offset="1" stopColor="black" />
        </radialGradient>
        <mask id="edge">
          <rect width="610" height="420" fill="url(#fade)" />
        </mask>
        <filter id="glow" x="-100%" y="-100%" width="300%" height="300%">
          <feGaussianBlur stdDeviation="5" />
        </filter>
      </defs>
      <g mask="url(#edge)">
        {rows.map((row, j) => (
          <g key={j} stroke="#718478" strokeWidth=".8">
            <polygon
              fill="#101614"
              points={row.join(" ") + " 700,440 -100,440"}
            />
            {j > 0 && (
              <path
                d={row.map((p, i) => "M" + p + "L" + rows[j - 1][i]).join("")}
              />
            )}
          </g>
        ))}
      </g>
      <g fill="none" stroke="currentColor">
        <path d={route} strokeWidth="5" filter="url(#glow)" opacity=".6" />
        <path d={route} strokeWidth="2.6" />
        {stops.map(({ x, y, name }) => (
          <g key={name} transform={`translate(${x} ${y})`}>
            <path d="M0 0v45" strokeDasharray="3 3" />
            <ellipse cy="45" rx="11" ry="4" fill="#d8fb5544" />
            <circle r="14" fill="#141b12" />
            <circle r="6" fill="currentColor" />
            <text
              y="-27"
              textAnchor="middle"
              fill="currentColor"
              stroke="none"
              fontSize="15"
              letterSpacing="2"
            >
              {name}
            </text>
          </g>
        ))}
      </g>
    </svg>
  );
}
