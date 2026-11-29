// Generated from docs/product/contract.json; run node scripts/sync-contract.mjs.
const productContract = {
  "version": "4.1",
  "updated": "2026-11-19",
  "platforms": [
    "Windows",
    "Android",
    "iOS",
    "Web"
  ],
  "freeSeconds": 3600,
  "warningSeconds": 300,
  "maxDevices": 3,
  "maxOptimizedSessions": 1,
  "plans": [
    {
      "id": "weekly",
      "name": "Weekly pass",
      "amountMinor": 14900,
      "currency": "NPR",
      "label": "NPR 149",
      "days": 7
    },
    {
      "id": "monthly",
      "name": "Monthly pass",
      "amountMinor": 29900,
      "currency": "NPR",
      "label": "NPR 299",
      "days": 30
    },
    {
      "id": "half-year",
      "name": "180-day pass",
      "amountMinor": 99900,
      "currency": "NPR",
      "label": "NPR 999",
      "days": 180
    }
  ],
  "regions": [
    {
      "id": "sg",
      "node": "sg-01",
      "label": "Singapore"
    },
    {
      "id": "in",
      "node": "in-01",
      "label": "India"
    }
  ],
  "themes": [
    "Night Shift",
    "Midnight",
    "Ember",
    "Arcade",
    "Custom"
  ],
  "wallets": {
    "esewa": "merchant-qualified",
    "khalti": "merchant-qualified",
    "fonepay": "disabled-pending-merchant-contract"
  },
  "routing": {
    "windows": "process-scoped",
    "android": "selected-package",
    "ios": "approved-destinations",
    "web": "account-and-purchase-only"
  },
  "billing": "prepaid-manual-renewal",
  "routeMeasurement": "comparable-target-RTT; relay reachability is not in-game ping",
  "transport": "single regional WireGuard relay; reconnect required when relay egress changes",
  "defaults": {
    "routeState": "idle",
    "accessFixture": "paid-example",
    "regionPreference": "auto"
  }
};

// Outlined artwork shared by the Figma importer, design previews and asset exports.
const flaggBrand = {
  lime: '#D8FB55',
  ink: '#101113',
  white: '#EEF0F3',
  corner: 14,
  mark: 'M25 15H54L47 26H31L26 33H43L36 43H20L15 51H6Z M44 41H54L48 51H37Z',
  wordmark: 'M0 0H24L21 6H7V13H19V19H7V32H0Z M29 0H36V26H50V32H29Z M53 32L64 0H72L83 32H75L73 25H62L60 32Z M64 19H71L67.5 7Z M95 0H108L114 6L109 11L105 6H98L93 11V21L98 26H105L109 22V20H101V14H116V24L108 32H95L86 24V8Z M131 0H144L150 6L145 11L141 6H134L129 11V21L134 26H141L145 22V20H137V14H152V24L144 32H131L122 24V8Z',
};

const flaggLogoVariants = {
  dark: { badge: flaggBrand.lime, foreground: flaggBrand.ink, word: flaggBrand.white },
  light: { badge: flaggBrand.lime, foreground: flaggBrand.ink, word: flaggBrand.ink },
  white: { foreground: '#FFFFFF', word: '#FFFFFF' },
  black: { foreground: '#000000', word: '#000000' },
};

function flaggLogoSvg({ size = 64, variant = 'dark', kind = 'lockup', square = false } = {}) {
  const { badge, foreground, word } = flaggLogoVariants[variant];
  const width = kind === 'lockup' ? 230 : kind === 'wordmark' ? 152 : 64;
  const height = kind === 'wordmark' ? 32 : 64;
  const mark = kind === 'wordmark' ? '' : [
    badge ? `<rect width="64" height="64" rx="${square ? 0 : flaggBrand.corner}" fill="${badge}"/>` : '',
    `<path fill="${foreground}" d="${flaggBrand.mark}"/>`,
  ].join('');
  const wordmark = kind === 'mark' ? '' : `<path${kind === 'lockup' ? ' transform="translate(78 16)"' : ''} fill="${word}" fill-rule="evenodd" d="${flaggBrand.wordmark}"/>`;
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${width * size / height}" height="${size}" viewBox="0 0 ${width} ${height}">${mark}${wordmark}</svg>`;
}

const colors = {
  bg: '#101113', panel: '#181A1E', raised: '#202327', ink: '#EEF0F3',
  muted: '#ADB0B5', accent: '#D8FB55', line: '#343539', green: '#95EBAD',
  soft: '#2A3120', dark: '#0B0C0D', amber: '#FFC67D', red: '#FF9B91',
};

function makeDesign() {
  const c = colors;
  const boards = [];
  function auto(a, to, ms = 2400) {
    a.auto = { to, ms };
  }
  function board(name, w, h, section) {
    const artboard = { name, w, h, section, bg: c.bg, items: [] };
    boards.push(artboard);
    return artboard;
  }
  function box(a, x, y, w, h, fill = c.panel, { r = 12, stroke, name } = {}) {
    a.items.push({ type: 'box', x, y, w, h, r: r < 20 ? Math.min(r, 7) : r, fill, stroke, name });
  }
  function text(a, x, y, value, size = 16, fill = c.ink, { weight = 400, w, align = 'left', mono = false } = {}) {
    a.items.push({ type: 'text', x, y, value, size, fill, weight, w, align, mono, display: size >= 28 && !mono });
  }
  function poly(a, points, color = c.accent, width = 2) {
    a.items.push({ type: 'poly', points, color, width });
  }
  function line(a, x1, y1, x2, y2, color = c.line, width = 1) {
    poly(a, [[x1, y1], [x2, y2]], color, width);
  }
  function shape(a, points, fill) {
    a.items.push({ type: 'poly', points, fill, width: 0, closed: true });
  }
  function gameArt(a, x, y, w, h, gameName) {
    const palette = [
      ['VALORANT', '#351719', '#F34A54', '#AF3942', 'V'],
      ['COUNTER-STRIKE 2', '#302414', '#F6AC37', '#A97433', 'CS'],
      ['DOTA 2', '#331B16', '#F57654', '#9C3E2C', 'D2'],
      ['PUBG MOBILE', '#2E2519', '#FFC45C', '#BE8543', 'PM'],
      ['FREE FIRE', '#312012', '#F5893B', '#B94C32', 'FF'],
      ['MOBILE LEGENDS', '#192932', '#65D3FF', '#347A9E', 'ML'],
      ['CALL OF DUTY: MOBILE', '#262A1D', '#B7CF75', '#66753B', 'COD'],
    ];
    const match = palette.find(([name]) => name === gameName.toUpperCase()) || palette[0];
    const [, base, bright, trim, mark] = match;
    const p = (pairs) => pairs.map(([dx, dy]) => [x + dx * w, y + dy * h]);
    box(a, x, y, w, h, base, { r: 4, name: gameName + ' artwork' });
    shape(a, p([[.44, 0], [1, 0], [1, 1], [.12, 1]]), `${trim}AA`);
    shape(a, p([[.78, 0], [.96, 0], [.68, 1], [.50, 1]]), `${bright}94`);
    shape(a, p([[.95, .2], [1, .07], [1, .99], [.73, .99]]), `${bright}BD`);
    poly(a, p([[.11, .85], [.37, .17], [.67, .17], [.82, .07]]), `${bright}A8`, Math.max(1, w / 170));
    poly(a, p([[.26, .96], [.46, .43], [.73, .43], [.92, .14]]), `${bright}D0`, Math.max(1, w / 240));
    if (h > 90) {
      // Original editable key art: character silhouette, atmospheric planes and HUD details.
      shape(a, p([[0,.74],[.3,.42],[.38,.48],[.1,1],[0,1]]), '#080B0C60');
      shape(a, p([[.56,.18],[.68,.15],[.74,.23],[.72,.37],[.64,.43],[.56,.34]]), '#111519');
      shape(a, p([[.55,.19],[.68,.16],[.75,.25],[.59,.27]]), trim);
      shape(a, p([[.48,.43],[.61,.36],[.71,.4],[.83,.51],[.91,1],[.31,1],[.38,.59]]), '#13181D');
      shape(a, p([[.48,.44],[.59,.4],[.54,.67],[.42,.87],[.33,.98],[.39,.59]]), '#FFFFFF20');
      shape(a, p([[.68,.42],[.78,.49],[.84,.7],[.72,.79],[.62,.68],[.66,.59]]), trim+'B0');
      shape(a, p([[.39,.68],[.89,.35],[.92,.4],[.47,.79],[.4,.86],[.35,.8]]), '#080D11');
      poly(a,p([[.58,.29],[.7,.28]]),bright,Math.max(1,h*.012));
      poly(a,p([[.06,.15],[.06,.08],[.19,.08]]),'#FFFFFF60',1);
      poly(a,p([[.83,.08],[.95,.08],[.95,.17]]),'#FFFFFF60',1);
      text(a,x+w*.08,y+h*.28,mark,Math.min(h*.25,39),'#FFFFFFD0',{weight:800,w:w*.4});
    } else {
      text(a, x + 2, y + (h - Math.min(h * .58, 60) * 1.26) / 2, mark, Math.min(h * .58, 60), '#FFFFFF', { w: w - 4, align: 'center', weight: 800 });
    }
  }
  function label(a, x, y, value) {
    text(a, x, y, value, 11, c.accent, { weight: 600, mono: true });
  }
  function pill(a, x, y, value, { fill = c.soft, color = c.accent, w } = {}) {
    const width = w ?? Math.max(44, Math.ceil(value.length * 6.8 + 24));
    box(a, x, y, width, 26, fill, { r: 13, name: value });
    text(a, x, y + 6, value, 11, color, { weight: 600, w: width, align: 'center' });
  }
  function logo(a, x, y, { size = 30, kind = 'lockup', variant = 'dark' } = {}) {
    a.items.push({ type: 'brand', x, y, size, kind, variant });
  }
  function button(a, x, y, w, value, { kind = 'primary', h = 46, to } = {}) {
    const looks = {
      primary: [c.accent, c.dark], secondary: [c.panel, c.ink, c.line],
      ghost: [null, c.muted, c.line], disabled: [c.raised, c.muted, c.line],
      danger: ['#3B2530', c.red, '#79434F'], light: [c.ink, c.dark],
      google: [c.ink, c.dark], apple: [c.dark, c.ink, c.line],
    };
    const [fill, ink, stroke] = looks[kind] || looks.secondary;
    const size = h < 38 ? 13 : 14;
    const unit = { type: 'unit', name: value, role: 'Button', x, y, w, h, to, items: [] };
    a.items.push(unit);
    box(unit, 0, 0, w, h, fill, { r: 9, stroke, name: 'Surface' });
    text(unit, 8, Math.round((h - size * 1.22) / 2), value, size, ink, { weight: 650, w: w - 16, align: 'center' });
  }
  function tile(a, x, y, w, h, gameName, subtitle, { selected = false, tone = 'blue', to } = {}) {
    const unit = { type: 'unit', name: gameName, role: 'Game tile', x, y, w, h, to, items: [] };
    a.items.push(unit);
    box(unit, 0, 0, w, h, selected ? c.soft : c.panel, { r: 12, stroke: selected ? c.accent : c.line, name: 'Surface' });
    const icon = Math.min(48, h - 12);
    const top = (h - icon) / 2;
    gameArt(unit, 10, top, icon + 2, icon, gameName);
    const contentX = icon + 24;
    const contentWidth = w - contentX - 34;
    const titleSize = Math.min(15, Math.max(10, Math.floor(contentWidth / (gameName.length * 0.59))));
    text(unit, contentX, (h - 37) / 2 + (15 - titleSize) / 2, gameName, titleSize, c.ink, { weight: 650, w: contentWidth });
    text(unit, contentX, (h - 37) / 2 + 21, subtitle, 11, c.muted, { w: contentWidth });
    if (selected) {
      poly(unit, [[w - 25, h / 2], [w - 21, h / 2 + 4], [w - 14, h / 2 - 4]], c.accent, 2.2);
    } else {
      poly(unit, [[w - 22, h / 2 - 4], [w - 18, h / 2], [w - 22, h / 2 + 4]], c.muted, 1.5);
    }
  }
  return { c, boards, board, box, text, poly, line, label, pill, logo, button, tile, auto, gameArt, shape };
}

function drawFoundations(d) {
  const { c, board, box, text, label, line, pill, logo, button, tile, poly } = d;
  const a = board('Foundations and components', 1360, 830, 'Design system');
  logo(a, 56, 44);
  label(a, 56, 114, 'DESIGN SYSTEM');
  text(a, 56, 136, 'Night Shift', 48, c.ink, { weight: 750 });
  text(a, 57, 208, 'Flagg design foundations · graphite, silver and acid lime', 17, c.muted);
  line(a, 56, 253, 1304, 253);
  const swatches = [['Canvas', c.bg], ['Surface', c.panel], ['Action', c.accent], ['Positive', c.green], ['Pending', c.amber], ['Error', c.red]];
  swatches.forEach(([name, fill], index) => {
    const x = 56 + index * 207;
    box(a, x, 296, 185, 58, fill, { stroke: c.line });
    text(a, x, 366, name, 15, c.ink, { weight: 650 });
    text(a, x, 389, fill, 12, c.muted, { mono: true });
  });
  line(a, 56, 433, 1304, 433);
  label(a, 56, 468, 'TYPE');
  text(a, 56, 491, 'Pick your game', 38, c.ink, { weight: 750 });
  text(a, 56, 545, 'Choose a game to compare available routes.', 16, c.muted);
  text(a, 56, 581, '56 ms · median RTT', 18, c.accent, { mono: true, weight: 600 });
  label(a, 480, 468, 'ACTIONS & STATES');
  button(a, 480, 498, 312, 'Optimize route');
  button(a, 480, 557, 312, 'View session details', { kind: 'secondary' });
  pill(a, 480, 625, 'Optimized', { fill: '#17382E', color: c.green });
  pill(a, 577, 625, 'Checking', { fill: '#3B3222', color: c.amber });
  pill(a, 668, 625, 'Direct route');
  label(a, 845, 468, 'GAME TILE');
  tile(a, 845, 498, 459, 66, 'VALORANT', 'Mumbai · Windows', { selected: true, tone: 'violet' });
  tile(a, 845, 576, 459, 66, 'Counter-Strike 2', 'Singapore · Windows', { tone: 'amber' });
  line(a, 56, 704, 1304, 704);
  poly(a, [[56, 758], [91, 754], [121, 761], [156, 748], [191, 755], [230, 747]], c.accent, 2);
  text(a, 253, 743, 'Keep direct access when a relay fails to improve the connection.', 15, c.ink, { weight: 550 });
  text(a, 253, 769, 'Show route, units, measurement source and whether the reading is provisional.', 14, c.muted);
}

function drawBrand(d) {
  const { c, board, box, text, logo } = d;
  const a = board('Flagg logo', 1000, 716, 'Design system');
  a.flow = 'Foundations';
  text(a, 40, 35, 'Flagg logo', 48, c.ink, { weight: 800 });
  text(a, 42, 102, 'The forward-leaning F and trailing stroke suggest a shorter route.', 16, c.muted);
  const tiles = [
    ['On dark', 'dark', c.dark, c.ink],
    ['On light', 'light', c.ink, c.dark],
    ['White', 'white', c.dark, c.ink],
    ['Black', 'black', c.ink, c.dark],
  ];
  tiles.forEach(([label, variant, background, foreground], index) => {
    const x = 40 + (index % 2) * 470;
    const y = 155 + Math.floor(index / 2) * 202;
    box(a, x, y, 450, 182, background, { r: 8, stroke: c.line });
    logo(a, x + 32, y + 45, { size: 64, variant });
    text(a, x + 32, y + 130, label, 14, foreground, { weight: 650 });
  });
  [16, 24, 32, 48, 64].forEach((size, index) => {
    const x = 46 + index * 106;
    logo(a, x, 637 - size, { size, kind: 'mark' });
    text(a, x, 650, size + ' px', 12, c.muted, { mono: true });
  });
}

function getDesignBoards() {
  const design = makeDesign();
  drawFoundations(design);
  drawBrand(design);
  drawMobile(design);
  drawDesktop(design);
  drawWebsite(design);
  drawAppearance(design);
  drawAccessFlows(design);
  polishProduct(design);
  drawProductUI(design);
  reconcileDesign(design);
  return design.boards;
}

function drawMobile(d) {
  const { c, board, box, text, line, pill, button, logo, tile, label, poly, auto } = d;
  const W = 390;
  const H = 844;

  for (const platform of ["iOS", "Android"]) {
    const ios = platform === "iOS";
    const section = "Mobile · " + platform;
    const name = (title) => platform + " · " + title;
    const next = (title) => ({ to: name(title) });
    const show = (title) => {
      const a = board(name(title), W, H, section);
      text(a, 26, 15, "9:41", 13, c.ink, { weight: 700 });
      for (let i = 0; i < 4; i++) box(a, 304 + i * 4, 26 - i * 2, 2, 3 + i * 2, c.ink, { r: 1 });
      poly(a, [[326, 20], [330, 18], [334, 18], [338, 20]], c.ink, 1.5);
      poly(a, [[329, 23], [332, 21], [335, 23]], c.ink, 1.5);
      box(a, 331, 25, 2, 2, c.ink, { r: 1 });
      box(a, 346, 19, 20, 10, c.bg, { r: 3, stroke: c.muted });
      box(a, 348, 21, 15, 6, c.ink, { r: 1 });
      box(a, 368, 22, 2, 4, c.muted, { r: 1 });
      box(a, ios ? 124 : 143, 829, ios ? 142 : 104, ios ? 5 : 4, c.muted, { r: 3 });
      return a;
    };
    const shell = (a, active = "Play") => {
      logo(a, 24, 50);
      line(a, 0, 752, W, 752);
      const tabs = [
        ["Play", "Pick a game", 16, "▶"],
        ["History", "Session history", 138, "◴"],
        ["Account", "Account", 260, "◉"],
      ];
      for (const [tab, destination, x, icon] of tabs) {
        if (tab === active) box(a, x + 8, 758, 98, 54, c.soft, { r: 13 });
        button(a, x + 8, 760, 98, icon + "  " + tab, {
          h: 49, kind: "ghost", ...next(destination),
        });
      }
    };
    const title = (a, heading, sub, y = 104) => {
      text(a, 24, y, heading, 32, c.ink, { weight: 700, w: 342 });
      if (sub) text(a, 26, y + 47, sub, 15, c.muted, { w: 336 });
    };
    const small = (a, y, content) => text(a, 26, y, content, 13, c.muted, { w: 338 });
    const toggle = (a, action, destination, y = 685) =>
      button(a, 24, y, 342, action, { h: 52, ...next(destination) });
    const backTo = (a, destination, labelText = "‹  Back") =>
      button(a, 24, 50, 116, labelText, { h: 40, kind: "ghost", ...next(destination) });
    const note = (a, y, heading, body, color = c.accent) => {
      box(a, 24, y, 342, 86, c.panel, { r: 14, stroke: c.line });
      text(a, 39, y + 13, heading, 15, color, { weight: 700, w: 309 });
      text(a, 39, y + 38, body, 13, c.muted, { w: 302 });
    };
    const resultRows = [
      ["Baseline", "84 ms", "Direct route"],
      ["Selected", "58 ms", "Flagg relay"],
      ["Change", "−26 ms", "Example median RTT"],
    ];
    const game = (a, y, selected, subtitle = "Mobile · Battle royale") =>
      tile(a, 24, y, 342, 64, "PUBG MOBILE", subtitle, { selected, tone: "blue" });

    const auth = show("Sign in");
    logo(auth, 24, 55);
    box(auth, 24, 119, 342, 228, c.panel, { r: 25, stroke: c.line });
    for (const y of [160, 201, 242, 283]) line(auth, 44, y, 347, y, c.line);
    for (const x of [83, 139, 195, 251, 307]) line(auth, x, 143, x, 322, c.line);
    const path = [[47, 276], [77, 276], [109, 239], [148, 239], [177, 259], [222, 218], [261, 220], [300, 181], [343, 181]];
    poly(auth, path, c.soft, 11);
    poly(auth, path, c.accent, 3);
    for (const [px, py] of [path[0], path[5], path.at(-1)]) {
      box(auth, px - 6, py - 6, 12, 12, c.bg, { r: 6, stroke: c.accent });
    }
    box(auth, 69, 172, 78, 28, c.dark, { r: 14, stroke: c.line });
    text(auth, 80, 180, "DIRECT", 10, c.muted, { mono: true, weight: 700 });
    box(auth, 242, 264, 83, 29, c.soft, { r: 14 });
    text(auth, 255, 272, "RELAY", 10, c.accent, { mono: true, weight: 700 });
    title(auth, "Pick a game. Play.", "Flagg checks your route and uses the connection that performs best.", 376);
    button(auth, 24, ios ? 529 : 563, 342, "Continue with Google", { kind: "google", h: 54, ...next("Pick a game") });
    if (ios) button(auth, 24, 595, 342, "Continue with Apple", { h: 54, kind: "apple", ...next("Pick a game") });
    small(auth, 696, "By continuing, you agree to the Terms and acknowledge the Privacy Policy.");
    text(auth, 26, 767, "TERMS", 11, c.accent, { mono: true, weight: 700 });
    text(auth, 102, 767, "PRIVACY", 11, c.accent, { mono: true, weight: 700 });

    function picker(a) {
      shell(a);
      title(a, "Pick a game", "Flagg tests available routes before you play.");
      box(a, 24, 194, 342, 48, c.panel, { r: 14, stroke: c.line });
      text(a, 42, 208, "⌕   Search games", 15, c.muted, { w: 305 });
      text(a, 24, 260, "Game library", 18, c.ink, { weight: 750 });
      game(a, 293, true);
      tile(a, 24, 367, 342, 64, "Free Fire", "Mobile · Battle royale", { tone: "amber" });
      tile(a, 24, 441, 342, 64, "Mobile Legends", "Mobile · MOBA", { tone: "green" });
      tile(a, 24, 515, 342, 64, "Call of Duty: Mobile", "Mobile · Shooter", { tone: "red" });
      line(a, 24, 633, 366, 633);
      toggle(a, "Optimize PUBG MOBILE", "Connection permission");
    }
    const pickerFrame = show("Pick a game");
    picker(pickerFrame);

    const consent = show("Connection permission");
    picker(consent);
    box(consent, 0, 34, W, 788, "#070C16CC", { r: 0 });
    const sheetX = ios ? 40 : 29;
    const sheetW = ios ? 310 : 332;
    const dialogFill = ios ? "#23262C" : "#202838";
    box(consent, sheetX, 286, sheetW, 236, dialogFill, { r: ios ? 18 : 27, stroke: "#536078" });
    if (ios) {
      text(consent, 60, 309, "“Flagg” Would Like to Add VPN Configurations", 18, c.ink, { weight: 700, w: 270, align: "center" });
      text(consent, 64, 373, "iOS requests permission to create a VPN configuration for route optimization.", 14, c.muted, { w: 262, align: "center" });
      line(consent, sheetX, 466, sheetX + sheetW, 466, "#536078");
      line(consent, 195, 466, 195, 522, "#536078");
      button(consent, 45, 475, 144, "Don’t Allow", { kind: "ghost", h: 37, ...next("Permission declined") });
      button(consent, 203, 475, 139, "Allow", { kind: "ghost", h: 37, ...next("Measuring") });
    } else {
      text(consent, 51, 313, "Connection request", 21, c.ink, { weight: 700, w: 288 });
      text(consent, 51, 356, "Flagg wants to set up a VPN connection. Your device shows a key icon when the VPN is active.", 15, c.muted, { w: 281 });
      button(consent, 190, 464, 83, "Cancel", { kind: "ghost", h: 40, ...next("Permission declined") });
      button(consent, 279, 464, 65, "OK", { kind: "ghost", h: 40, ...next("Measuring") });
    }
    pill(consent, 78, 550, "Illustrative system dialog", { w: 234, fill: c.dark, color: c.muted });

    const denied = show("Permission declined");
    shell(denied);
    title(denied, "Permission needed", "Allow the system connection request to test a Flagg route.");
    game(denied, 221, false);
    note(denied, 314, "Game still available", "Your device can keep using its direct connection.");
    toggle(denied, "Try again", "Connection permission", 573);
    button(denied, 24, 636, 342, "Choose another game", { kind: "secondary", h: 51, ...next("Pick a game") });

    const measuring = show("Measuring");
    shell(measuring);
    pill(measuring, 24, 104, "Measuring", { w: 99 });
    title(measuring, "Testing your route", "Keep Flagg open for the connection check.", 143);
    game(measuring, 229, true);
    box(measuring, 24, 320, 342, 188, c.panel, { r: 18, stroke: c.line });
    const steps = [
      ["✓", "Direct connection", "Measured", c.green],
      ["◉", "Flagg routes", "Testing", c.accent],
      ["○", "Comparison", "Waiting", c.muted],
    ];
    steps.forEach(([icon, step, status, color], i) => {
      const y = 336 + i * 52;
      if (i > 0) line(measuring, 40, y - 7, 351, y - 7);
      text(measuring, 42, y + 6, icon, 17, color, { weight: 700 });
      text(measuring, 68, y + 7, step, 16, c.ink, { weight: 600 });
      text(measuring, 250, y + 8, status, 13, color, { w: 99, align: "right" });
    });
    note(measuring, 527, "How Flagg picks", "Ping, packet loss, and connection stability guide the choice.");
    auto(measuring, name("Optimized"), 3400);
    button(measuring, 24, 690, 342, "Cancel check", { kind: "ghost", h: 44, ...next("Pick a game") });

    const optimized = show("Optimized");
    shell(optimized);
    pill(optimized, 24, 104, "Connected", { w: 105, color: c.green, fill: "#17382F" });
    title(optimized, "Ready to play", "Flagg selected a measured route for PUBG MOBILE.", 143);
    game(optimized, 235, true, "Flagg relay · Connected");
    box(optimized, 24, 319, 342, 218, c.panel, { r: 19, stroke: c.line });
    label(optimized, 42, 336, "ROUTE COMPARISON");
    resultRows.forEach(([caption, value, explanation], i) => {
      const x = 42 + 106 * i;
      text(optimized, x, 363, caption, 11, c.muted, { weight: 600 });
      text(optimized, x, 383, value, 19, i === 2 ? c.green : c.ink, { weight: 700 });
      text(optimized, x, 412, explanation, 10, c.muted, { w: 88 });
    });
    for (const y of [459, 477, 495]) line(optimized, 42, y, 347, y, c.line);
    poly(optimized, [[42, 471], [74, 465], [104, 473], [137, 454], [171, 461], [203, 451], [236, 465], [269, 455], [306, 460], [347, 450]], c.muted, 1.5);
    poly(optimized, [[42, 481], [74, 487], [106, 482], [140, 488], [172, 486], [207, 491], [238, 485], [271, 489], [310, 488], [347, 488]], c.green, 2.3);
    text(optimized, 42, 509, "Illustrative route measurements", 11, c.muted);
    button(optimized, 24, 551, 342, "See direct-route outcome", { h: 42, kind: "ghost", ...next("Direct route best") });
    toggle(optimized, "Open game", "Playing", 603);
    button(optimized, 24, 670, 342, "Disconnect", { h: 49, kind: "secondary", ...next("Session history") });

    const playing = show("Playing");
    shell(playing);
    pill(playing, 24, 104, "Connected", { w: 105, color: c.green, fill: "#17382F" });
    title(playing, "PUBG MOBILE", "Flagg stays connected while your game is open.", 143);
    game(playing, 233, true, "Flagg relay · Connection active");
    note(playing, 325, "Connection is active", "Return here to review the route or disconnect.");
    toggle(playing, "View route details", "Optimized", 602);
    button(playing, 24, 669, 342, "Disconnect", { h: 49, kind: "secondary", ...next("Session history") });

    const direct = show("Direct route best");
    shell(direct);
    pill(direct, 24, 104, "Direct route best", { w: 144, fill: c.soft, color: c.accent });
    title(direct, "Ready to play", "Your usual connection measured better in this check.", 143);
    game(direct, 231, false, "Direct route · No Flagg relay");
    box(direct, 24, 319, 342, 139, c.panel, { r: 18, stroke: c.line });
    label(direct, 42, 335, "ROUTE COMPARISON");
    text(direct, 42, 364, "Direct", 13, c.muted, { weight: 600 });
    text(direct, 42, 388, "54 ms", 26, c.green, { weight: 700 });
    text(direct, 198, 364, "Flagg relay", 13, c.muted, { weight: 600 });
    text(direct, 198, 388, "61 ms", 26, c.ink, { weight: 700 });
    text(direct, 42, 429, "Illustrative median ping", 11, c.muted);
    note(direct, 479, "Direct connection selected", "Flagg can check again if your network changes.");
    button(direct, 24, 603, 342, "Open game", { h: 52 });
    button(direct, 24, 670, 342, "Run check again", { kind: "secondary", h: 49, ...next("Measuring") });

    const history = show("Session history");
    shell(history, "History");
    title(history, "Session history", "Review connection checks by game.");
    pill(history, 24, 194, "Example sessions", { w: 150, color: c.muted });
    const sessions = [
      ["PUBG MOBILE", "Today · 20:14", "58 ms", "Flagg relay", c.green],
      ["Free Fire", "Yesterday · 19:52", "54 ms", "Direct best", c.accent],
      ["Mobile Legends", "Nov 13 · 21:07", "No result", "Check interrupted", c.amber],
    ];
    sessions.forEach(([gameName, date, metric, status, color], i) => {
      const y = 244 + i * 98;
      box(history, 24, y, 342, 82, c.panel, { r: 15, stroke: c.line });
      text(history, 41, y + 15, gameName, 16, c.ink, { weight: 700 });
      text(history, 41, y + 48, date, 12, c.muted);
      text(history, 199, y + 15, metric, 18, color, { weight: 700, w: 149, align: "right" });
      text(history, 199, y + 48, status, 12, c.muted, { w: 149, align: "right" });
    });
    button(history, 24, 570, 342, "View example route", { kind: "secondary", ...next("Optimized") });
    toggle(history, "Choose a game", "Pick a game");

    const account = show("Account");
    shell(account, "Account");
    title(account, "Account", "Manage your access and purchases.");
    box(account, 24, 200, 342, 82, c.panel, { r: 14, stroke: c.line });
    box(account, 39, 218, 44, 44, c.soft, { r: 22 });
    text(account, 52, 229, "N", 19, c.accent, { weight: 700 });
    text(account, 96, 217, "Nisha", 16, c.ink, { weight: 700 });
    text(account, 96, 245, "nisha@example.com", 13, c.muted);
    box(account, 24, 304, 342, 157, c.panel, { r: 17, stroke: c.line });
    label(account, 41, 320, "FLAGG PASS");
    text(account, 41, 350, "Access active", 24, c.ink, { weight: 700 });
    pill(account, 41, 394, "Example account", { w: 145, color: c.muted });
    text(account, 205, 399, "30 days from purchase", 13, c.muted, { w: 144, align: "right" });
    toggle(account, "Manage pass", "Get a pass", 492);
    button(account, 24, 560, 342, "Restore purchases", { h: 51, kind: "secondary", ...next("Restore purchases") });
    button(account, 24, 620, 342, "Appearance", { h: 49, kind: "secondary", ...next("Appearance · Night Shift") });
    button(account, 24, 681, 342, "Sign out", { h: 49, kind: "ghost", ...next("Sign in") });

    const pay = show("Get a pass");
    backTo(pay, "Account");
    title(pay, "Flagg Pass", "Choose a pass for your Flagg account.");
    box(pay, 24, 208, 342, 223, c.panel, { r: 17, stroke: c.line });
    label(pay, 41, 226, "30 DAYS OF ACCESS");
    text(pay, 41, 261, "30-day pass", 26, c.ink, { weight: 700 });
    text(pay, 41, 306, ios ? "Price shown by the App Store" : "Price shown by Google Play", 14, c.muted, { w: 303 });
    line(pay, 41, 344, 347, 344);
    text(pay, 42, 365, "✓   Access follows this account", 14, c.ink, { w: 300 });
    text(pay, 42, 394, "✓   One-time purchase", 14, c.ink, { w: 300 });
    const shop = ios ? "App Store" : "Google Play";
    note(pay, 463, shop + " checkout", ios
      ? "Complete the purchase in the system sheet. Existing access syncs after sign-in."
      : "Google Play checkout appears where native billing is supported.");
    toggle(pay, "Continue to " + shop, "Store confirmation", 592);
    button(pay, 24, 659, 342, "Restore purchases", { h: 51, kind: "secondary", ...next("Restore purchases") });

    const store = show("Store confirmation");
    backTo(store, "Get a pass", "‹  Purchase");
    title(store, "Confirm purchase", shop + " system sheet preview");
    box(store, 0, 205, W, 608, ios ? "#23262C" : "#202838", { r: 25, stroke: c.line });
    line(store, 174, 220, 216, 220, c.muted, 3);
    text(store, 26, 250, shop, 22, c.ink, { weight: 700 });
    line(store, 26, 289, 364, 289);
    box(store, 26, 316, 56, 56, c.soft, { r: 14 });
    text(store, 42, 332, "F", 24, c.accent, { mono: true, weight: 700 });
    text(store, 97, 320, "Flagg 30-day pass", 18, c.ink, { weight: 700 });
    text(store, 97, 347, "One-time purchase", 14, c.muted);
    line(store, 26, 398, 364, 398);
    text(store, 26, 423, "Total", 16, c.ink, { weight: 600 });
    text(store, 163, 424, "Store-provided price", 14, c.muted, { w: 201, align: "right" });
    small(store, 497, "This screen illustrates the platform purchase confirmation.");
    toggle(store, "Preview verified purchase", "Purchase verified", 593);
    button(store, 24, 660, 342, "Cancel", { h: 50, kind: "secondary", ...next("Get a pass") });

    const verified = show("Purchase verified");
    backTo(verified, "Account", "‹  Account");
    pill(verified, 24, 124, "Purchase verified", { w: 152, color: c.green, fill: "#17382F" });
    title(verified, "Your pass is active", "Your verified access is linked to your Flagg account.", 179);
    note(verified, 304, "30-day pass", "Open the game picker when you’re ready to play.", c.green);
    toggle(verified, "Choose a game", "Pick a game", 544);
    button(verified, 24, 610, 342, "Back to account", { h: 51, kind: "secondary", ...next("Account") });

    const restore = show("Restore purchases");
    backTo(restore, "Account", "‹  Account");
    title(restore, "Restore purchases", "Recover access from earlier store purchases.");
    note(restore, 242, "Check your store account", "Use the same " + shop + " account that bought the pass.");
    toggle(restore, "Check store purchases", "Restore result", 563);
    button(restore, 24, 629, 342, "Back to account", { h: 51, kind: "secondary", ...next("Account") });

    const missing = show("Restore result");
    backTo(missing, "Account", "‹  Account");
    title(missing, "No purchase found", "An earlier purchase may belong to a different store account.");
    note(missing, 244, "Check the store account", "Switch to the account used at checkout and try again.", c.amber);
    toggle(missing, "Check again", "Restore purchases", 563);
    button(missing, 24, 629, 342, "Back to account", { h: 51, kind: "secondary", ...next("Account") });

    const switchable = ["PUBG MOBILE", "Free Fire", "Mobile Legends", "Call of Duty: Mobile"];
    const gameFrames = [pickerFrame, consent, denied, measuring, optimized, playing, direct];
    function assignPickerSelection(a, selected) {
      for (const [index, gameName] of switchable.entries()) {
        const position = a.items.findIndex((item) => item.role === "Game tile" && item.y === 293 + 74 * index);
        if (position < 0) continue;
        const replacement = { items: [] };
        tile(replacement, 24, 293 + 74 * index, 342, 64, gameName,
          ["Mobile · Battle royale", "Mobile · Battle royale", "Mobile · MOBA", "Mobile · Shooter"][index], {
            selected: gameName === selected,
            tone: ["blue", "amber", "green", "red"][index],
            to: a.name.includes("Connection permission") ? undefined : (gameName === switchable[0] ? pickerFrame.name : pickerFrame.name + " · " + gameName),
          });
        a.items[position] = replacement.items[0];
      }
    }
    for (const gameName of switchable.slice(1)) {
      const variants = new Map(gameFrames.map((a) => [a.name, a.name + " · " + gameName]));
      const changeGame = (item) => {
        const revised = { ...item };
        if (item.value) revised.value = item.value.replaceAll("PUBG MOBILE", gameName);
        if (item.name) revised.name = item.name.replaceAll("PUBG MOBILE", gameName);
        if (item.to) revised.to = variants.get(item.to) || item.to;
        if (item.items) revised.items = item.items.map(changeGame);
        if (item.role === "Game tile" && item.name === "PUBG MOBILE") {
          const unit = { items: [] };
          tile(unit, item.x, item.y, item.w, item.h, gameName, item.items.findLast((entry) => entry.type === 'text').value, { selected: true });
          return unit.items[0];
        }
        return revised;
      };
      gameFrames.forEach((base) => {
        const variant = board(variants.get(base.name), W, H, section);
        variant.items = base.items.map(changeGame);
        if (base.auto) auto(variant, variants.get(base.auto.to), base.auto.ms);
        if (base === pickerFrame || base === consent) assignPickerSelection(variant, gameName);
      });
    }
    assignPickerSelection(pickerFrame, switchable[0]);

    if (!ios) {
      const region = show("Billing unavailable");
      backTo(region, "Account", "‹  Account");
      title(region, "Store unavailable", "Native purchases are unavailable for this device or region.");
      note(region, 245, "Access can still sync", "Sign in with the account that already has a Flagg pass.");
      toggle(region, "Back to account", "Account", 563);
      button(region, 24, 629, 342, "Check existing purchases", { h: 51, kind: "secondary", ...next("Restore purchases") });
      button(pay, 24, 731, 342, "Preview regional availability", { h: 44, kind: "ghost", ...next("Billing unavailable") });
    }
  }
}

function drawDesktop(d) {
  const { c, board, box, text, line, pill, button, logo, tile, label, poly, auto, gameArt } = d;
  const names = {
    signIn: "Desktop / Sign in",
    pick: "Desktop / Game picker",
    permission: "Desktop / Windows setup",
    check: "Desktop / Comparing paths",
    ready: "Desktop / Optimized and ready",
    direct: "Desktop / Direct is best",
    playing: "Desktop / Playing",
    reconnect: "Desktop / Reconnect needed",
    history: "Desktop / Activity",
    account: "Desktop / Account and settings",
  };

  function window(name, tab, status = "Idle", statusColor = c.muted) {
    const a = board(name, 1200, 760, "Desktop · Windows");
    box(a, 0, 0, 1200, 760, c.bg, { r: 0 });
    box(a, 0, 0, 1200, 46, c.dark, { r: 0 });
    text(a, 23, 14, "Flagg", 14, c.ink, { weight: 700 });
    text(a, 1086, 12, "−", 18, c.muted);
    text(a, 1128, 12, "□", 17, c.muted);
    text(a, 1171, 11, "×", 18, c.muted);
    line(a, 0, 46, 1200, 46);
    if (!tab) return a;

    box(a, 0, 47, 205, 713, c.dark, { r: 0 });
    line(a, 205, 47, 205, 760);
    logo(a, 22, 71);
    const selected = { Games: names.pick, Activity: names.history, Settings: names.account };
    Object.entries(selected).forEach(([title, to], i) => {
      const y = 141 + i * 51;
      if (tab === title) box(a, 10, y + 4, 3, 32, c.accent, { r: 1 });
      button(a, 16, y, 171, title, { kind: "secondary", h: 40, to });
    });
    line(a, 19, 658, 186, 658);
    box(a, 22, 680, 8, 8, statusColor, { r: 4 });
    text(a, 42, 673, status, 14, c.ink, { weight: 600, w: 141 });
    text(a, 22, 705, "Windows · This device", 12, c.muted);
    return a;
  }

  function title(a, heading, description) {
    text(a, 237, 76, heading, 34, c.ink, { weight: 700, w: 895 });
    text(a, 237, 125, description, 16, c.muted, { w: 895 });
  }

  function gameList(a) {
    box(a, 237, 164, 413, 548, c.panel, { r: 12, stroke: c.line });
    text(a, 259, 185, "Game library", 18, c.ink, { weight: 700 });
    box(a, 259, 222, 369, 43, c.dark, { r: 8, stroke: c.line });
    text(a, 274, 234, "Search games", 14, c.muted);
    text(a, 593, 235, "⌕", 17, c.muted);
    tile(a, 259, 281, 369, 79, "VALORANT", "Installed · Riot Client", { selected: true, tone: "red", to: names.pick });
    tile(a, 259, 370, 369, 79, "Counter-Strike 2", "Installed · Steam", { tone: "amber", to: names.pick + " · Counter-Strike 2" });
    tile(a, 259, 459, 369, 79, "Dota 2", "Available · Steam", { tone: "blue", to: names.pick + " · Dota 2" });
    line(a, 259, 558, 628, 558);
    text(a, 259, 579, "Each game uses its own route policy.", 13, c.muted, { w: 349 });
    text(a, 259, 600, "Other traffic stays on your normal connection.", 13, c.muted, { w: 349 });
  }

  function routePanel(a, badge, color, heading, desc) {
    box(a, 671, 164, 497, 548, c.panel, { r: 12, stroke: c.line });
    pill(a, 695, 185, badge, { color, w: 173 });
    text(a, 695, 230, heading, 27, c.ink, { weight: 700, w: 442 });
    text(a, 695, 273, desc, 15, c.muted, { w: 442 });
  }

  function flow(name, desc, status, statusColor) {
    const a = window(name, "Games", status, statusColor);
    title(a, "Game library", desc);
    gameList(a);
    return a;
  }

  function dataCard(a, x, heading, value, footer, color) {
    box(a, x, 343, 207, 82, c.raised, { r: 9, stroke: c.line });
    text(a, x + 14, 353, heading, 12, c.muted);
    text(a, x + 14, 372, value, 25, color, { weight: 700 });
    text(a, x + 14, 402, footer, 11, c.muted);
  }

  function routeChart(a, optimized) {
    const base = optimized ? [19, 24, 18, 25, 23, 28, 19, 27, 23, 31, 24, 21] : [45, 50, 47, 52, 48, 43, 50, 48, 53, 47, 50, 46];
    const better = optimized ? [51, 54, 52, 56, 52, 51, 54, 52, 54, 53, 55, 51] : [31, 40, 33, 38, 32, 35, 29, 31, 36, 36, 30, 32];
    box(a, 695, 439, 449, 121, c.dark, { r: 9, stroke: c.line });
    text(a, 709, 449, "Route test · Sample data", 12, c.muted, { weight: 600 });
    [480, 500, 520].forEach(y => line(a, 709, y, 1128, y, c.line));
    poly(a, base.map((v, i) => [715 + 37 * i, 465 + v]), optimized ? c.muted : c.green, 2);
    poly(a, better.map((v, i) => [715 + 37 * i, 465 + v]), optimized ? c.green : c.muted, 2);
    text(a, 709, 537, "Direct", 11, optimized ? c.muted : c.green);
    text(a, 756, 537, "Relay", 11, optimized ? c.green : c.muted);
    text(a, 1000, 537, "Test round-trip time", 11, c.muted);
  }

  {
    const a = window(names.signIn);
    box(a, 254, 110, 692, 536, c.panel, { r: 17, stroke: c.line });
    logo(a, 293, 147);
    text(a, 294, 216, "Pick a game. Check its route.", 38, c.ink, { weight: 700, w: 614 });
    text(a, 294, 275, "Flagg compares your direct connection with available routes and uses the best verified option.", 17, c.muted, { w: 503 });
    button(a, 294, 366, 308, "Continue with Google", { h: 51, to: names.pick });
    text(a, 294, 435, "Sign-in opens in your default browser.", 14, c.muted, { w: 570 });
    line(a, 294, 522, 907, 522);
    text(a, 294, 550, "Use the same Flagg account on your PC and phone.", 14, c.ink, { weight: 600, w: 570 });
    text(a, 294, 580, "Access is shared across your registered devices.", 13, c.muted, { w: 570 });
  }

  {
    const a = flow(names.pick, "Choose the game you want to play.", "Ready");
    box(a, 671, 164, 497, 548, c.panel, { r: 8, stroke: c.line, name: 'Selected game panel' });
    gameArt(a, 691, 183, 456, 144, 'VALORANT');
    box(a, 691, 279, 456, 48, '#111214DD', { r: 4 });
    text(a, 708, 285, 'VALORANT', 27, c.ink, { weight: 750 });
    box(a, 695, 342, 449, 104, c.dark, { r: 9, stroke: c.line });
    label(a, 710, 357, "GAME SERVER REGION");
    text(a, 710, 382, "Singapore", 19, c.ink, { weight: 600 });
    text(a, 710, 413, "Based on your last selection", 12, c.muted);
    text(a, 695, 475, "First use may require Windows approval.", 14, c.muted, { w: 442 });
    button(a, 695, 578, 449, "Optimize & play", { to: names.permission });
    button(a, 695, 635, 449, "Continue with direct connection", { kind: "secondary", to: names.direct });
  }

  {
    const a = flow(names.permission, "Windows setup for this device.", "Setup needed", c.amber);
    routePanel(a, "WINDOWS APPROVAL", c.amber, "Allow the network service", "Windows asks for approval the first time Flagg prepares a game route on this PC.");
    box(a, 695, 347, 449, 110, c.dark, { r: 9, stroke: c.line });
    label(a, 710, 363, "WINDOWS USER ACCOUNT CONTROL");
    text(a, 710, 395, "Approve Flagg in the Windows prompt.", 15, c.ink, { weight: 600, w: 422 });
    text(a, 710, 421, "Setup finishes once the service reports ready.", 13, c.muted, { w: 422 });
    button(a, 695, 578, 449, "Continue to Windows prompt", { to: names.check });
    button(a, 695, 635, 449, "Return to game picker", { kind: "secondary", to: names.pick });
  }

  {
    const a = flow(names.check, "Comparing routes for VALORANT.", "Checking routes", c.accent);
    routePanel(a, "CHECK IN PROGRESS", c.accent, "Finding your best route", "Flagg checks the direct path and eligible relays for your game server.");
    [
      ["Direct connection checked", "Complete", c.green],
      ["Singapore relay", "Comparing", c.accent],
      ["Select a route", "Waiting", c.muted],
    ].forEach(([step, state, color], i) => {
      const y = 347 + i * 48;
      box(a, 695, y, 449, 39, c.dark, { r: 7, stroke: c.line });
      text(a, 709, y + 10, step, 14, c.ink, { weight: 600 });
      text(a, 1026, y + 10, state, 13, color, { w: 100, align: "right" });
    });
    text(a, 695, 505, "Your normal connection stays available during the check.", 13, c.muted, { w: 441 });
    auto(a, names.ready, 3200);
    button(a, 695, 635, 449, "Cancel check", { kind: "secondary", to: names.pick });
  }

  {
    const a = flow(names.ready, "VALORANT can launch on the selected route.", "Route ready", c.green);
    routePanel(a, "OPTIMIZED ROUTE", c.green, "Ready to play", "The Singapore relay had the better result in your latest route test.");
    dataCard(a, 695, "DIRECT", "84 ms", "Sample median", c.muted);
    dataCard(a, 937, "FLAGG RELAY", "58 ms", "Sample median", c.green);
    routeChart(a, true);
    button(a, 695, 578, 449, "Play VALORANT", { to: names.playing });
    button(a, 695, 635, 449, "Disconnect", { kind: "secondary", to: names.pick });
  }

  {
    const a = flow(names.playing, "VALORANT is using the selected route.", "Game connected", c.green);
    routePanel(a, "SESSION ACTIVE", c.green, "VALORANT is connected", "Flagg keeps your selected route active while the game is open.");
    dataCard(a, 695, "DIRECT", "84 ms", "Sample median", c.muted);
    dataCard(a, 937, "FLAGG RELAY", "58 ms", "Sample median", c.green);
    routeChart(a, true);
    button(a, 695, 578, 219, "View route details", { kind: "secondary", to: names.ready });
    button(a, 925, 578, 219, "Disconnect", { kind: "secondary", to: names.pick });
    button(a, 695, 635, 449, "Preview a route interruption", { kind: "ghost", to: names.reconnect });
  }

  {
    const a = flow(names.direct, "Play VALORANT on your normal connection.", "Direct ready", c.accent);
    routePanel(a, "DIRECT CONNECTION", c.accent, "Direct is best right now", "The route test favored your normal connection. You can play now or run another check.");
    dataCard(a, 695, "DIRECT", "52 ms", "Sample median", c.green);
    dataCard(a, 937, "BEST RELAY", "61 ms", "Sample median", c.muted);
    routeChart(a, false);
    button(a, 695, 578, 449, "Play VALORANT");
    button(a, 695, 635, 449, "Check again", { kind: "secondary", to: names.check });
  }

  {
    const a = flow(names.reconnect, "The game route needs your attention.", "Reconnect needed", c.amber);
    routePanel(a, "ROUTE INTERRUPTED", c.amber, "Reconnect to check a new path", "Flagg could not restore the current VALORANT route. Your game may need to reconnect.");
    box(a, 695, 349, 449, 105, c.dark, { r: 9, stroke: c.line });
    label(a, 710, 365, "LAST ROUTE");
    text(a, 710, 391, "VALORANT · Singapore", 17, c.ink, { weight: 600 });
    text(a, 710, 422, "The next check can select a new route.", 13, c.muted);
    button(a, 695, 578, 449, "Reconnect", { to: names.check });
    button(a, 695, 635, 449, "Disconnect", { kind: "secondary", to: names.pick });
  }

  {
    const a = window(names.history, "Activity");
    title(a, "Activity", "Review this device’s route checks and sessions.");
    box(a, 237, 168, 931, 430, c.panel, { r: 12, stroke: c.line });
    text(a, 260, 194, "Recent sessions", 20, c.ink, { weight: 700 });
    text(a, 946, 203, "Sample sessions · Nepal time", 12, c.muted);
    const columns = [260, 523, 729, 954];
    ["GAME / REGION", "WHEN", "ROUTE RESULT", "SESSION"].forEach((col, i) => label(a, columns[i], 250, col));
    [
      ["VALORANT · Singapore", "Today, 8:14 PM", "Optimized · 58 ms", "42 min", c.green],
      ["Counter-Strike 2 · Mumbai", "Yesterday, 9:01 PM", "Direct · 52 ms", "26 min", c.accent],
      ["VALORANT · Singapore", "15 Nov, 7:38 PM", "Interrupted", "7 min", c.amber],
    ].forEach(([game, date, outcome, duration, color], i) => {
      const y = 285 + i * 75;
      line(a, 260, y - 8, 1142, y - 8);
      text(a, columns[0], y + 15, game, 15, c.ink, { weight: 600 });
      text(a, columns[1], y + 15, date, 14, c.muted);
      pill(a, columns[2], y + 12, outcome, { color, w: 166 });
      text(a, columns[3], y + 15, duration, 14, c.muted);
    });
    text(a, 260, 540, "Times shown are connection durations. Ping values come from route tests.", 13, c.muted, { w: 850 });
    button(a, 237, 634, 198, "Back to games", { kind: "secondary", to: names.pick });
  }

  {
    const a = window(names.account, "Settings");
    title(a, "Account", "Manage access, devices and Windows preferences.");
    box(a, 237, 168, 451, 499, c.panel, { r: 12, stroke: c.line });
    box(a, 707, 168, 461, 499, c.panel, { r: 12, stroke: c.line });
    text(a, 260, 195, "Your Flagg account", 21, c.ink, { weight: 700 });
    label(a, 260, 247, "GOOGLE SIGN-IN");
    text(a, 260, 273, "player@example.com", 17, c.ink, { weight: 600 });
    line(a, 260, 308, 664, 308);
    label(a, 260, 333, "FLAGG PLUS");
    text(a, 260, 359, "Access through 17 December 2026", 16, c.ink, { weight: 600 });
    text(a, 260, 386, "Sample plan · 1 of 3 devices registered", 13, c.muted);
    text(a, 260, 416, "Plans, PC and phone purchases, receipts and privacy controls are managed on the website.", 14, c.muted, { w: 392 });
    button(a, 260, 500, 401, "Manage account on website", { kind: "secondary" });
    button(a, 260, 557, 401, "Sign out", { kind: "secondary", to: names.signIn });

    text(a, 731, 195, "Windows preferences", 21, c.ink, { weight: 700 });
    [
      ["Start Flagg when I sign in", "Off", "Starts the app in the notification area."],
      ["Keep service running when window closes", "On", "Use Disconnect to end an active game session."],
      ["Include diagnostic samples", "Off", "Review diagnostics before sending a report."],
    ].forEach(([setting, value, description], i) => {
      const y = 247 + i * 100;
      text(a, 731, y, setting, 14, c.ink, { weight: 600, w: 340 });
      pill(a, 1082, y - 4, value, { color: value === "On" ? c.green : c.muted, w: 62 });
      text(a, 731, y + 29, description, 12, c.muted, { w: 405 });
      line(a, 731, y + 65, 1144, y + 65);
    });
    text(a, 731, 567, "Flagg is ready on this device.", 13, c.muted);
    button(a, 731, 597, 413, "Appearance", { kind: "secondary", to: "Desktop / Appearance · Night Shift" });
  }
  const original = [names.pick, names.permission, names.check, names.ready, names.playing, names.direct, names.reconnect];
  for (const gameName of ["Counter-Strike 2", "Dota 2"]) {
    const variants = new Map(original.map((name) => [name, name + " · " + gameName]));
    const replace = (item) => {
      const revised = { ...item };
      for (const key of ["value", "name"]) {
        if (item[key] && item.role !== "Game tile" && !item[key].endsWith(' artwork')) revised[key] = item[key].replaceAll("VALORANT", gameName);
      }
      if (item.to && item.role !== "Game tile") revised.to = variants.get(item.to) || item.to;
      if (item.items && item.role !== "Game tile") revised.items = item.items.map(replace);
      if (item.role === "Game tile") {
        const unit = { items: [] };
        const subtitle = item.name === "VALORANT" ? "Installed · Riot Client" : item.name === "Counter-Strike 2" ? "Installed · Steam" : "Available · Steam";
        tile(unit, item.x, item.y, item.w, item.h, item.name, subtitle, { selected: item.name === gameName, tone: item.name === "VALORANT" ? "red" : item.name === "Dota 2" ? "blue" : "amber", to: item.to });
        return unit.items[0];
      }
      return revised;
    };
    for (const name of original) {
      const base = d.boards.find((entry) => entry.name === name);
      const variant = board(variants.get(name), base.w, base.h, base.section);
      variant.items = base.items.map(replace);
      if (name === names.pick) {
        const art = variant.items.findIndex((item) => item.name === 'VALORANT artwork');
        if (art >= 0) {
          const layer = { items: [] };
          gameArt(layer, 691, 183, 456, 144, gameName);
          variant.items.splice(art, layer.items.length, ...layer.items);
        }
      }
      if (base.auto) auto(variant, variants.get(base.auto.to), base.auto.ms);
    }
  }

}

function drawWebsite(d) {
  const { c, board, box, text, line, pill, button, logo, tile, label, poly, gameArt } = d;
  const desktop = "Website · Desktop";
  const entryPrice = productContract.plans.reduce((lowest, plan) => plan.amountMinor < lowest.amountMinor ? plan : lowest).label;
  const phone = "Website · Phone";
  const screens = {
    home: "01 Website · Desktop · Home",
    plans: "02 Website · Desktop · Pricing & downloads",
    signin: "03 Website · Desktop · Google sign-in",
    checkout: "04 Website · Desktop · Wallet checkout",
    pending: "05 Website · Desktop · Checking payment",
    receipt: "06 Website · Desktop · Confirmed payment",
    phoneHome: "07 Website · Phone · Home",
    phonePlans: "08 Website · Phone · Pricing",
    phoneSignIn: "09 Website · Phone · Google sign-in",
    phoneCheckout: "10 Website · Phone · Wallet checkout",
    phonePending: "11 Website · Phone · Checking payment",
    phoneReceipt: "12 Website · Phone · Confirmed payment",
  };

  function header(a, isPhone = false) {
    if (isPhone) {
      logo(a, 20, 19);
      button(a, 270, 14, 100, "Sign in", { kind: "secondary", h: 38, to: screens.phoneSignIn });
      line(a, 0, 68, 390, 68);
      return;
    }
    logo(a, 88, 20);
    button(a, 944, 16, 94, "Home", { kind: "secondary", h: 38, to: screens.home });
    button(a, 1048, 16, 152, "Plans & downloads", { kind: "secondary", h: 38, to: screens.plans });
    button(a, 1210, 16, 142, "Google sign-in", { kind: "secondary", h: 38, to: screens.signin });
    line(a, 0, 72, 1440, 72);
  }

  function footer(a, y, isPhone = false) {
    const w = isPhone ? 390 : 1440;
    line(a, 0, y, w, y);
    logo(a, isPhone ? 20 : 88, y + 17);
    text(a, isPhone ? 179 : 1080, y + 23, "Support   ·   Privacy", 12, c.muted);
  }

  function freeHourPanel(a, x, y, w, mobile = false) {
    box(a, x, y, w, mobile ? 335 : 470, c.dark, { r: 20, stroke: c.line });
    label(a, x + 20, y + 19, "HOW FLAGG HELPS");
    pill(a, x + w - 145, y + 13, "First session", { w: 128 });
    line(a, x, y + 56, x + w, y + 56);
    if (mobile) {
      tile(a, x + 14, y + 69, w - 28, 54, "Mobile Legends", "Southeast Asia", { selected: true, tone: "amber" });
    } else {
      tile(a, x + 18, y + 73, 189, 64, "Valorant", "Mumbai", { selected: true, tone: "violet" });
      tile(a, x + 18, y + 145, 189, 64, "Mobile Legends", "Southeast Asia", { tone: "amber" });
      tile(a, x + 18, y + 217, 189, 64, "Counter-Strike 2", "Singapore", { tone: "blue" });
      text(a, x + 21, y + 320, "Choose your game.\nFlagg checks which route\nresponds fastest.", 13, c.muted, { w: 184 });
    }
    const cx = mobile ? x + 14 : x + 220;
    const cy = mobile ? y + 135 : y + 73;
    const cw = mobile ? w - 28 : w - 238;
    const ch = mobile ? 179 : 367;
    box(a, cx, cy, cw, ch, c.panel, { r: 13, stroke: c.line });
    text(a, cx + 15, cy + 14, "Your first hour", mobile ? 14 : 16, c.ink, { weight: 700 });
    const py = cy + (mobile ? 41 : 54);
    text(a, cx + 15, py, "Play free", mobile ? 35 : 62, c.accent, { weight: 750 });
    pill(a, cx + cw - (mobile ? 111 : 135), py + 11, "No auto-renew", {
      w: mobile ? 96 : 119, color: c.green, fill: c.soft,
    });
    text(a, cx + 16, cy + (mobile ? 104 : 129), "Setup and connection checks are free.", 14, c.muted, { w: cw - 32 });
    if (!mobile) text(a, cx + 16, cy + 170, "Prepaid passes when you want more time.", 14, c.muted, { w: cw - 32 });
  }

  function walletRows(a, x, y, width, selected) {
    const items = [
      { key: "e", label: "eSewa ePay", detail: "Hosted test checkout", color: c.green, fill: c.soft },
      { key: "K", label: "Khalti", detail: "Hosted test checkout", color: "#DFCAFF", fill: "#352A54" },
      { key: "F", label: "Fonepay", detail: "Merchant setup required", color: c.muted, fill: c.dark },
    ];
    items.forEach((wallet, i) => {
      const rowY = y + i * 66;
      const active = wallet.label === selected;
      box(a, x, rowY, width, 58, active ? c.raised : c.panel, { r: 10, stroke: active ? c.accent : c.line });
      box(a, x + 11, rowY + 11, 36, 36, wallet.fill, { r: 8 });
      text(a, x + 22, rowY + 19, wallet.key, 17, wallet.color, { weight: 800 });
      text(a, x + 57, rowY + 10, wallet.label, 15, i === 2 ? c.muted : c.ink, { weight: 720 });
      text(a, x + 57, rowY + 33, wallet.detail, 12, c.muted);
      box(a, x + width - 34, rowY + 20, 16, 16, active ? c.accent : c.dark, { r: 8, stroke: active ? c.accent : c.line });
      if (active) box(a, x + width - 29, rowY + 25, 6, 6, c.dark, { r: 3 });
      if (!active && i < 2) {
        const route = a.w < 500 ? screens.phoneCheckout : screens.checkout;
        a.items.push({ type: 'unit', role: 'Payment option', name: wallet.label, x, y: rowY, w: width, h: 58, items: [], to: i === 1 ? route + ' · Khalti' : route });
      }
    });
  }

  function orderSummary(a, x, y, width, mobile = false) {
    box(a, x, y, width, mobile ? 143 : 243, c.panel, { r: 15, stroke: c.line });
    text(a, x + 18, y + 17, "Flagg Plus", 19, c.ink, { weight: 730 });
    text(a, x + 18, y + 47, "30 days · One-time payment", 14, c.muted);
    line(a, x + 18, y + 76, x + width - 18, y + 76, c.line);
    text(a, x + 18, y + 91, "Test total", 13, c.muted);
    text(a, x + width - 122, y + 87, "NPR 299", 20, c.ink, { weight: 750 });
    if (!mobile) {
      line(a, x + 18, y + 125, x + width - 18, y + 125, c.line);
      label(a, x + 18, y + 145, "SIGNED IN AS");
      text(a, x + 18, y + 168, "player@example.com", 14, c.ink);
      text(a, x + 18, y + 202, "Sample price for sandbox testing.", 12, c.muted, { w: width - 36 });
    }
  }

  const home = board(screens.home, 1440, 1032, desktop);
  header(home);
  for (let i = 0; i < 5; i++) {
    poly(home, [[639, 553 + i * 16], [838, 357 + i * 16], [1024, 357 + i * 16], [1308, 115 + i * 16], [1439, 115 + i * 16]], c.line, 1);
  }
  box(home, 88, 153, 76, 5, c.accent, { r: 0 });
  text(home, 88, 182, "PICK YOUR GAME.", 70, c.ink, { weight: 800 });
  text(home, 88, 268, "FIND A LOWER-", 70, c.ink, { weight: 800 });
  text(home, 88, 352, "PING ROUTE.", 70, c.accent, { weight: 800 });
  text(home, 88, 444, "Check your connection and send supported game traffic through the faster measured path when available.", 19, c.muted, { w: 553 });
  button(home, 88, 534, 218, "See plans & downloads", { to: screens.plans });
  button(home, 318, 534, 160, "Sign in with Google", { kind: "secondary", to: screens.signin });
  freeHourPanel(home, 699, 123, 652);
  line(home, 0, 635, 1440, 635);
  text(home, 88, 704, "How it works", 31, c.ink, { weight: 750 });
  [
    ["Choose a game", "Pick a supported title on your phone or desktop."],
    ["Compare paths", "Flagg checks latency, jitter, and loss before routing."],
    ["Play on the selected route", "See the latest measurement and disconnect anytime."],
  ].forEach(([title, detail], i) => {
    const x = 88 + i * 425;
    box(home, x, 764, 408, 127, c.panel, { r: 14, stroke: c.line });
    text(home, x + 19, 785, title, 18, c.ink, { weight: 740 });
    text(home, x + 19, 818, detail, 15, c.muted, { w: 359 });
  });
  footer(home, 957);

  const plans = board(screens.plans, 1440, 925, desktop);
  header(plans);
  text(plans, 88, 134, "One pass for your PC and phone", 49, c.ink, { weight: 760 });
  text(plans, 88, 202, `Play free first. Passes from ${entryPrice}.`, 18, c.muted);
  box(plans, 88, 274, 520, 415, c.panel, { r: 16, stroke: c.line });
  pill(plans, 110, 296, "Sandbox price");
  text(plans, 110, 348, "Flagg Plus", 27, c.ink, { weight: 750 });
  text(plans, 110, 393, "NPR 299", 49, c.ink, { weight: 760 });
  text(plans, 110, 459, "30 days of prepaid access · Manual renewal", 15, c.muted);
  line(plans, 110, 498, 584, 498, c.line);
  text(plans, 110, 520, "Pay on the website using eSewa or Khalti in the test environment.", 15, c.muted, { w: 444 });
  button(plans, 110, 603, 214, "Continue to checkout", { to: screens.signin });
  box(plans, 628, 274, 724, 415, c.panel, { r: 16, stroke: c.line });
  text(plans, 650, 299, "Get Flagg", 27, c.ink, { weight: 750 });
  text(plans, 650, 345, "The Flagg client sends game traffic over the selected route.", 15, c.muted, { w: 638 });
  line(plans, 650, 387, 1330, 387, c.line);
  [
    ["Windows desktop", "Choose a game and check its route.", "Installer pending"],
    ["Android and iPhone", "Route checks and sessions on your phone.", "Store release pending"],
  ].forEach(([platform, detail, state], i) => {
    const y = 414 + i * 105;
    text(plans, 650, y, platform, 19, c.ink, { weight: 730 });
    text(plans, 650, y + 31, detail, 13, c.muted);
    pill(plans, 1135, y + 9, state, { w: 189 });
    line(plans, 650, y + 73, 1330, y + 73, c.line);
  });
  footer(plans, 848);

  function signIn(isPhone) {
    const a = board(isPhone ? screens.phoneSignIn : screens.signin, isPhone ? 390 : 1440, isPhone ? 735 : 865, isPhone ? phone : desktop);
    header(a, isPhone);
    const x = isPhone ? 20 : 447;
    const y = isPhone ? 140 : 175;
    const w = isPhone ? 350 : 546;
    box(a, x, y, w, isPhone ? 378 : 350, c.panel, { r: 17, stroke: c.line });
    label(a, x + 20, y + 28, "FLAGG ACCOUNT");
    text(a, x + 20, y + 63, "Sign in to Flagg", isPhone ? 32 : 42, c.ink, { weight: 760 });
    text(a, x + 20, y + (isPhone ? 119 : 130), "Use your Google account to see the same Flagg pass on your PC and phone.", 16, c.muted, { w: w - 40 });
    button(a, x + 20, y + 206, w - 40, "Continue with Google", { kind: "primary", to: isPhone ? screens.phoneCheckout : screens.checkout });
    button(a, x + 20, y + 268, w - 40, "Back to plans", { kind: "secondary", to: isPhone ? screens.phonePlans : screens.plans });
    footer(a, isPhone ? 664 : 789, isPhone);
  }
  signIn(false);

  function checkout(isPhone, wallet = "eSewa ePay") {
    const suffix = wallet === "Khalti" ? " · Khalti" : "";
    const a = board((isPhone ? screens.phoneCheckout : screens.checkout) + suffix, isPhone ? 390 : 1440, isPhone ? 888 : 932, isPhone ? phone : desktop);
    header(a, isPhone);
    const x = isPhone ? 20 : 151;
    text(a, x, isPhone ? 104 : 133, "Checkout", isPhone ? 38 : 55, c.ink, { weight: 770 });
    text(a, x, isPhone ? 155 : 210, "Choose a wallet for your test payment.", 16, c.muted);
    orderSummary(a, isPhone ? x : 856, isPhone ? 205 : 272, isPhone ? 350 : 430, isPhone);
    const rowY = isPhone ? 408 : 327;
    text(a, x, rowY - 32, "Payment method", 16, c.ink, { weight: 720 });
    walletRows(a, x, rowY, isPhone ? 350 : 641, wallet);
    text(a, x, rowY + 207, "You’ll continue on the wallet’s hosted checkout page.", 13, c.muted, { w: isPhone ? 350 : 640 });
    button(a, x, rowY + 248, isPhone ? 350 : 251, `Continue to ${wallet}`, { to: (isPhone ? screens.phonePending : screens.pending) + suffix });
    footer(a, isPhone ? 818 : 855, isPhone);
  }
  checkout(false);

  function orderStatus(isPhone, confirmed, wallet = "eSewa ePay") {
    const suffix = wallet === "Khalti" ? " · Khalti" : "";
    const statusName = confirmed
      ? (isPhone ? screens.phoneReceipt : screens.receipt)
      : (isPhone ? screens.phonePending : screens.pending);
    const a = board(statusName + suffix, isPhone ? 390 : 1440, isPhone ? 780 : 866, isPhone ? phone : desktop);
    header(a, isPhone);
    const x = isPhone ? 20 : 440;
    const w = isPhone ? 350 : 560;
    const y = isPhone ? 114 : 166;
    pill(a, x, y, confirmed ? "Verified sandbox payment" : "Sandbox payment pending", {
      w: 211, color: confirmed ? c.green : c.amber, fill: c.soft,
    });
    text(a, x, y + 47, confirmed ? "Test payment confirmed" : "Waiting for confirmation", isPhone ? 29 : 42, c.ink, { weight: 760, w });
    text(a, x, y + (isPhone ? 128 : 118), confirmed ? "Your 30-day test pass is linked to your Flagg account." : "The wallet is checking your payment. You can come back to this status page.", 16, c.muted, { w });
    const cardY = y + 200;
    box(a, x, cardY, w, 165, c.panel, { r: 15, stroke: c.line });
    text(a, x + 16, cardY + 16, confirmed ? "Test receipt" : "Wallet order", 19, c.ink, { weight: 730 });
    text(a, x + 16, cardY + 52, wallet, 15, c.muted);
    text(a, x + w - 103, cardY + 52, "NPR 299", 15, c.ink, { weight: 750 });
    line(a, x + 16, cardY + 83, x + w - 16, cardY + 83, c.line);
    label(a, x + 16, cardY + 99, "EXAMPLE ORDER");
    text(a, x + 16, cardY + 125, "aea16c25-ccc9-46bb-b05a-487a55745591", isPhone ? 11 : 13, c.muted, { mono: true, w: w - 32 });
    const buttonW = isPhone ? (confirmed ? w : 166) : 214;
    button(a, x, cardY + 186, buttonW, confirmed ? "View account" : "Check payment", {
      to: confirmed ? websiteAccountName(isPhone) : (isPhone ? screens.phoneReceipt : screens.receipt) + suffix,
    });
    if (!confirmed) button(a, x + buttonW + 12, cardY + 186, buttonW, "Payment help", { kind: "secondary", to: paymentHelpName(isPhone) });
    footer(a, isPhone ? 713 : 789, isPhone);
  }
  orderStatus(false, false);
  orderStatus(false, true);

  const phoneHome = board(screens.phoneHome, 390, 963, phone);
  header(phoneHome, true);
  label(phoneHome, 20, 111, "GAME ROUTE OPTIMIZATION");
  text(phoneHome, 20, 150, "Pick your game.", 42, c.ink, { weight: 770 });
  text(phoneHome, 20, 206, "Find a lower-ping\nroute.", 42, c.accent, { weight: 770, w: 350 });
  text(phoneHome, 20, 290, "Flagg checks your connection for a faster route to supported games.", 16, c.muted, { w: 350 });
  button(phoneHome, 20, 407, 350, "See plans & downloads", { to: screens.phonePlans });
  freeHourPanel(phoneHome, 20, 479, 350, true);
  footer(phoneHome, 891, true);

  const phonePlans = board(screens.phonePlans, 390, 811, phone);
  header(phonePlans, true);
  text(phonePlans, 20, 104, "Flagg Plus", 40, c.ink, { weight: 770 });
  text(phonePlans, 20, 162, `Play free first. Passes from ${entryPrice}.`, 16, c.muted, { w: 350 });
  orderSummary(phonePlans, 20, 220, 350, true);
  button(phonePlans, 20, 388, 350, "Continue to checkout", { to: screens.phoneSignIn });
  text(phonePlans, 20, 453, "Sample price for sandbox testing. Use test wallet credentials.", 14, c.muted, { w: 350 });
  line(phonePlans, 20, 518, 370, 518);
  text(phonePlans, 20, 544, "Get the Flagg app", 20, c.ink, { weight: 740 });
  text(phonePlans, 20, 584, "Desktop installers and mobile store listings will appear here when available.", 15, c.muted, { w: 350 });
  footer(phonePlans, 736, true);

  signIn(true);
  checkout(true);
  orderStatus(true, false);
  orderStatus(true, true);
  function websiteAccountName(isPhone) { return (isPhone ? phone : desktop) + " · Account and receipts"; }
  function paymentHelpName(isPhone) { return (isPhone ? phone : desktop) + " · Canceled or expired payment"; }
  for (const isPhone of [false, true]) {
    checkout(isPhone, "Khalti");
    orderStatus(isPhone, false, "Khalti");
    orderStatus(isPhone, true, "Khalti");
    const section = isPhone ? phone : desktop;
    const x = isPhone ? 20 : 370;
    const w = isPhone ? 350 : 700;
    const shell = (title) => {
      const a = board(title, isPhone ? 390 : 1440, 828, section);
      header(a, isPhone);
      footer(a, 752, isPhone);
      return a;
    };
    const a = shell(websiteAccountName(isPhone));
    text(a, x, 136, "Your account", 36, c.ink, { weight: 750 });
    text(a, x, 191, "player@example.com", 16, c.muted);
    box(a, x, 237, w, 133, c.panel, { r: 14, stroke: c.line });
    pill(a, x + 17, 252, "Test pass active", { w: 124, color: c.green });
    text(a, x + 17, 291, "Flagg Plus", 23, c.ink, { weight: 700 });
    text(a, x + 17, 328, "30-day access on your signed-in devices", 14, c.muted);
    text(a, x, 414, "Order history", 24, c.ink, { weight: 700 });
    box(a, x, 460, w, 103, c.panel, { r: 14, stroke: c.line });
    text(a, x + 16, 477, "Verified sandbox order", 16, c.ink, { weight: 650 });
    text(a, x + 16, 513, "NPR 299 · Sample receipt", 13, c.muted);
    button(a, x, 600, Math.min(w, 250), "Downloads and plans", { to: isPhone ? screens.phonePlans : screens.plans });
    button(a, x, 658, Math.min(w, 250), "Appearance", { kind: "secondary", to: section + " · Appearance · Night Shift" });

    const error = shell(paymentHelpName(isPhone));
    pill(error, x, 125, "Payment status", { color: c.amber });
    text(error, x, 175, "Payment incomplete", isPhone ? 32 : 44, c.ink, { weight: 760, w });
    text(error, x, 239, "This order was canceled or expired before the wallet confirmed payment.", 16, c.muted, { w });
    box(error, x, 340, w, 117, c.panel, { r: 14, stroke: c.line });
    text(error, x + 16, 357, "Already paid?", 18, c.ink, { weight: 650 });
    text(error, x + 16, 393, "Check your order status or contact support with your order reference before trying again.", 14, c.muted, { w: w - 32 });
    button(error, x, 502, Math.min(w, 270), "Back to order status", { kind: "secondary", to: isPhone ? screens.phonePending : screens.pending });
    button(error, x, 560, Math.min(w, 270), "Choose a wallet", { to: isPhone ? screens.phoneCheckout : screens.checkout });
  }

}

function drawAppearance(d) {
  const { c, board, box, text, line, pill, button, logo, tile, gameArt, label } = d;
  const themes = [
    { name: 'Night Shift', bg: '#101113', panel: '#181A1E', accent: '#D8FB55', ink: '#EEF0F3' },
    { name: 'Midnight', bg: '#0E1724', panel: '#192940', accent: '#87D8FF', ink: '#EBF6FF' },
    { name: 'Ember', bg: '#1D1512', panel: '#2C201B', accent: '#FFAC72', ink: '#FFF1E9' },
    { name: 'Arcade', bg: '#161021', panel: '#241939', accent: '#D0A7FF', ink: '#F7EFFF' },
    { name: 'Custom', bg: '#14201D', panel: '#203129', accent: '#9DE8BC', ink: '#F1FFF5' },
  ];
  const platforms = [
    ['Mobile · iOS', 'iOS · Appearance · ', 'iOS · Account', 390],
    ['Mobile · Android', 'Android · Appearance · ', 'Android · Account', 390],
    ['Desktop · Windows', 'Desktop / Appearance · ', 'Desktop / Account and settings', 1200],
    ['Website · Desktop', 'Website · Desktop · Appearance · ', 'Website · Desktop · Account and receipts', 1440],
    ['Website · Phone', 'Website · Phone · Appearance · ', 'Website · Phone · Account and receipts', 390],
  ];
  const themed = (a, theme, x, y, w, value, to) => {
    button(a, x, y, w, value, { to, h: 46 });
    const unit = a.items.at(-1);
    unit.items[0].fill = theme.accent;
    unit.items[1].fill = theme.bg;
  };
  function thumbnail(a, x, y, w, theme, active, to) {
    box(a, x, y, w, 84, theme.panel, { r: 5, stroke: active ? theme.accent : c.line });
    box(a, x + 9, y + 10, w - 18, 30, theme.bg, { r: 3 });
    box(a, x + 16, y + 19, 34, 12, theme.accent, { r: 2 });
    text(a, x + 10, y + 49, theme.name, 14, theme.ink, { weight: 650 });
    if (active) text(a, x + w - 23, y + 50, '✓', 14, theme.accent, { weight: 700 });
    a.items.push({ type: 'unit', role: 'Theme preset', name: theme.name, x, y, w, h: 84, items: [], to });
  }
  function preview(a, theme, x, y, w, mobile) {
    const h = mobile ? 138 : 342;
    box(a, x, y, w, h, theme.panel, { r: 6, stroke: c.line });
    gameArt(a, x + 10, y + 10, mobile ? 76 : w - 20, mobile ? 75 : 159, mobile ? 'PUBG MOBILE' : 'VALORANT');
    text(a, x + (mobile ? 99 : 18), y + (mobile ? 20 : 190), mobile ? 'PUBG MOBILE' : 'VALORANT', mobile ? 20 : 31, theme.ink, { weight: 750 });
    pill(a, x + (mobile ? 98 : 19), y + (mobile ? 51 : 243), 'Route ready', { color: c.green, fill: '#1B3328', w: 93 });
    text(a, x + (mobile ? 197 : 128), y + (mobile ? 54 : 246), '58 ms', 17, theme.accent, { weight: 650, mono: true });
    themed(a, theme, x + 10, y + h - 53, w - 20, 'Play');
  }
  for (const [section, prefix, back, w] of platforms) {
    const mobile = w < 500;
    const margin = mobile ? 20 : 76;
    const h = mobile ? 962 : 845;
    const controls = mobile ? 350 : Math.min(w - 560, 610);
    const names = themes.map((theme) => prefix + theme.name);
    const errorName = prefix + 'Invalid color';
    const savedName = prefix + 'Theme saved';
    for (const [mode, theme] of [...themes.map((theme) => ['theme', theme]), ['error', themes[4]], ['saved', themes[4]]]) {
      const isCustom = theme.name === 'Custom';
      const a = board(mode === 'error' ? errorName : mode === 'saved' ? savedName : prefix + theme.name, w, h, section);
      a.bg = theme.bg;
      logo(a, margin, 35);
      button(a, w - margin - 114, 31, 114, 'Back', { kind: 'secondary', to: back, h: 42 });
      line(a, margin, 91, w - margin, 91);
      text(a, margin, 108, 'Appearance', mobile ? 36 : 53, theme.ink, { weight: 750 });
      text(a, margin, mobile ? 154 : 176, 'Make Flagg match your setup.', mobile ? 14 : 17, c.muted);
      const top = mobile ? 194 : 240;
      const gap = 10;
      const cell = (controls - gap) / 2;
      themes.slice(0, 4).forEach((preset, i) => {
        thumbnail(a, margin + (i % 2) * (cell + gap), top + Math.floor(i / 2) * 94,
          cell, preset, preset.name === theme.name, names[i]);
      });
      button(a, margin, top + 197, controls, 'Custom colors', { kind: 'secondary', to: names[4] });
      if (isCustom) {
        const colorFields = [
          ['Accent', mode === 'error' ? '#9DE8XC' : theme.accent, theme.accent, mode === 'error'],
          ['Canvas', theme.bg, theme.bg, false],
        ];
        colorFields.forEach(([title, hex, fill, invalid], i) => {
          const x = margin + i * (cell + gap);
          text(a, x, top + 257, title, 12, c.muted, { weight: 600 });
          box(a, x, top + 278, cell, 44, theme.panel, { r: 6, stroke: invalid ? c.red : c.line });
          box(a, x + 9, top + 289, 24, 22, fill, { r: 3 });
          text(a, x + 44, top + 291, hex, 13, theme.ink, { mono: true });
          a.items.push({ type: 'unit', role: 'Hex field', name: title, x, y: top + 278, w: cell, h: 44, items: [], to: mode === 'error' ? names[4] : errorName });
        });
        text(a, margin, top + 329, mode === 'error' ? 'Enter a six-digit hex color, such as #9DE8BC.' : 'Text color adjusts for contrast.', 12, mode === 'error' ? c.red : c.muted, { w: controls });
      } else {
        text(a, margin, top + 264, 'Selected · ' + theme.name, 14, theme.accent, { weight: 650 });
      }
      const px = mobile ? margin : margin + controls + 56;
      const py = mobile ? top + 378 : top;
      const pw = mobile ? controls : w - px - margin;
      label(a, px, py, 'LIVE PREVIEW');
      preview(a, theme, px, py + 22, pw, mobile);
      if (mode === 'saved') pill(a, px, mobile ? 836 : py + 385, 'Theme saved', { fill: '#1B3328', color: c.green, w: 108 });
      const applyY = mobile ? 765 : 645;
      if (mode === 'error') button(a, margin, applyY, controls, 'Apply theme', { kind: 'disabled' });
      else themed(a, theme, margin, applyY, controls, mode === 'saved' ? 'Done' : 'Apply theme', mode === 'saved' || !isCustom ? back : savedName);
      button(a, margin, applyY + 56, cell, 'Cancel', { kind: 'secondary', to: back });
      button(a, margin + cell + gap, applyY + 56, cell, 'Reset theme', { kind: 'secondary', to: names[0] });
    }
  }
}

// Prototype routes for identity and purchase decisions on each distribution channel.
function drawAccessFlows(d) {
  const { c, board, box, text, line, logo, gameArt, pill, button } = d;
  const account = 'player@example.com';
  const devices = [
    { key: 'Mobile · Android', prefix: 'Android · ', w: 390, kind: 'android', picker: 'Pick a game', buy: 'Get a pass' },
    { key: 'Mobile · iOS', prefix: 'iOS · ', w: 390, kind: 'ios', picker: 'Pick a game', buy: 'Get a pass' },
    { key: 'Desktop · Windows', prefix: 'Desktop / ', w: 1200, kind: 'windows', picker: 'Game picker', buy: 'Continue on the website' },
  ];

  function drawStep(config, step, title, detail, options = {}) {
    const { w, key, prefix, kind } = config;
    const mobile = w < 500;
    const web = kind === 'web';
    const a = board(prefix + step, w, mobile ? 844 : 760, key);
    a.flow = options.flow || 'First run and access';
    a.revision = 'access-4';
    const x = mobile ? 24 : w === 1200 ? 259 : 414;
    const width = mobile ? 342 : w === 1200 ? 682 : 612;
    const inside = mobile ? x : x + 38;
    const content = mobile ? width : width - 76;
    const header = mobile ? 48 : 35;
    logo(a, mobile ? x : 62, header);
    line(a, mobile ? x : 62, mobile ? 92 : 86, mobile ? w - x : w - 62, mobile ? 92 : 86);
    if (!mobile) {
      box(a, x, 121, width, 582, c.panel, { r: 6, stroke: c.line, name: 'Flow panel' });
      if (!web) text(a, w - 283, header + 9, 'Windows app', 14, c.muted, { w: 218, align: 'right' });
    } else if (!web) {
      text(a, 26, 16, '9:41', 13, c.ink, { weight: 700 });
      text(a, 299, 16, '5G   ▰', 13, c.ink, { w: 65, align: 'right' });
      box(a, 124, 824, 142, 4, c.muted);
    } else {
      text(a, 243, header + 9, 'Flagg website', 12, c.muted, { w: 123, align: 'right' });
    }
    const top = mobile ? 124 : 154;
    const head = options.art ? top + (mobile ? 164 : 122) : top + 42;
    if (options.art) gameArt(a, inside, top, content, mobile ? 139 : 102, kind === 'windows' ? 'VALORANT' : 'PUBG MOBILE');
    else pill(a, inside, top, options.badge || 'Flagg access', { color: options.color || c.accent });
    const titleSize = mobile ? 35 : 41;
    const needsTwoLines = title.length * titleSize * 0.61 >= content;
    const gap = needsTwoLines ? Math.ceil(titleSize * 2.48) + 7 : Math.ceil(titleSize * 1.24) + 12;
    text(a, inside, head, title, titleSize, c.ink, { w: content, weight: 750 });
    text(a, inside, head + gap, detail, 15, c.muted, { w: content });
    const y = options.art ? (mobile ? 493 : 432) : (mobile ? 369 : 356);
    if (options.note) {
      box(a, inside, y, content, mobile ? 100 : 83, mobile ? c.panel : c.dark, { stroke: c.line, name: options.note[0] });
      text(a, inside + 15, y + 14, options.note[0], 15, options.color || c.ink, { weight: 650, w: content - 30 });
      text(a, inside + 15, y + 37, options.note[1], 13, c.muted, { w: content - 30 });
    }
    const actionsY = mobile ? 545 : 489;
    const actions = options.actions || [];
    actions.forEach(([caption, target, treatment], i) => {
      button(a, inside, actionsY + i * 54, content, caption, { to: target, kind: treatment || (i ? 'secondary' : 'primary'), h: 46 });
    });
    if (options.foot) text(a, inside, mobile ? 757 : 660, options.foot, 12, c.muted, { w: content });
    return a;
  }

  const appendAction = (frame, x, y, w, caption, to) => button(frame, x, y, w, caption, { kind: 'secondary', to, h: 44 });
  const get = (name) => {
    const a = d.boards.find((frame) => frame.name === name);
    if (!a) throw new Error('Missing Flagg flow frame: ' + name);
    return a;
  };
  function retarget(a, label, to) {
    const control = a.items.find((item) => item.role === 'Button' && item.name === label);
    if (!control) throw new Error(`Missing control ${label} in ${a.name}`);
    control.to = to;
  }
  function relabel(a, label, value, to) {
    const control = a.items.find((item) => item.role === 'Button' && item.name === label);
    if (!control) throw new Error(`Missing control ${label} in ${a.name}`);
    control.name = value;
    control.items.find((item) => item.type === 'text').value = value;
    control.to = to;
  }
  function markChanged(a) { a.revision = 'access-1'; }

  for (const config of devices) {
    const { prefix, kind, picker, buy } = config;
    const name = (step) => prefix + step;
    const go = (caption, step, style) => [caption, name(step), style];
    const android = kind === 'android';
    const ios = kind === 'ios';
    const windows = kind === 'windows';
    const signIn = 'Sign in';
    const noPassAction = android ? go('Use an existing pass', 'Billing unavailable') : go(windows ? 'Buy a pass' : 'Get a pass', buy);
    const checkExisting = go('I already have a pass', 'Check existing access');
    const open = (step, title, detail, options) => drawStep(config, step, title, detail, options);

    const first = open('First launch', 'Pick a game. Play.', 'Flagg checks your connection to the game and uses the best measured route.', {
      art: true,
      actions: [go('Get started', signIn), go('I already have an account', 'Returning sign in')],
      foot: 'Flagg requests connection permission when you first optimize a game.',
    });
    first.flowRank = 0;
    open('Returning sign in', 'Sign in to your account', 'Use the same account you used to buy your pass. Your access follows that account.', {
      flow: 'Sign-in', actions: [go('Continue with Google', 'Returning with an active pass', 'google'), ...(ios ? [go('Sign in with Apple', 'Returning with an active pass', 'apple')] : []), go('Back', 'First launch')],
    });
    const approval = open('Google sign-in handoff', 'Finish signing in', windows ? 'Your browser opens Google sign-in. Return to Flagg when the confirmation appears.' : 'Complete Google sign-in in the system browser to return to Flagg.', {
      flow: 'Sign-in', badge: 'Google sign-in',
      actions: [go('Continue after sign-in', 'Checking access'), go('Cancel sign-in', 'Sign-in canceled'), go('Can’t connect', 'Sign-in unavailable')],
      foot: 'Illustrative browser handoff. Flagg never asks for your Google password in the app.',
    });
    approval.flowRank = 1;
    if (ios) open('Apple sign-in handoff', 'Sign in with Apple', 'The iOS system sheet lets you continue with your Apple Account.', {
      flow: 'Sign-in', badge: 'Apple system sheet', actions: [go('Continue after sign-in', 'Checking access', 'apple'), go('Cancel sign-in', 'Sign-in canceled')],
    });
    open('Sign-in canceled', 'Sign-in canceled', 'Sign in when you’re ready. Your device and purchases are still linked to your account.', {
      flow: 'Sign-in recovery', badge: 'Sign-in stopped', actions: [go('Try again', signIn), go('Back to welcome', 'First launch')],
    });
    open('Sign-in unavailable', 'Couldn’t sign in', 'Check your internet connection, then reopen the sign-in window.', {
      flow: 'Sign-in recovery', badge: 'Connection required', color: c.amber, actions: [go('Try again', signIn), go('Back to welcome', 'First launch')],
    });
    open('Signed out', 'You’re signed out', 'Sign back in to use your pass and see your saved sessions. Any active optimized route has ended.', {
      flow: 'Sign-in recovery', actions: [go('Sign in', 'Returning sign in'), go('Back to welcome', 'First launch')],
    });
    open('Session expired', 'Sign in again', 'For your security, this session has expired. Return to your game after signing back in.', {
      flow: 'Sign-in recovery', badge: 'Session expired', color: c.amber, actions: [go('Sign in again', 'Returning sign in'), go('Use the direct connection', 'Play without optimization')],
      foot: 'An active route ends when its valid access lease expires.',
    });
    open('Play without optimization', 'Play on your normal connection', 'Your game can still use the internet. Flagg route optimization is paused until you sign in and verify access.', {
      flow: 'Access recovery', actions: [go('Sign in', 'Returning sign in'), go('Back to welcome', 'First launch')],
    });
    const checking = open('Checking access', 'Checking your pass', 'Flagg is looking up access for the account you signed in with.', {
      badge: 'Checking access', note: ['Signed in as', account], foot: 'Example outcome for a new account without a purchase.',
    });
    d.auto(checking, name('No active pass'), 1900);
    open('No active pass', 'Start with 1 hour free', 'You have 60 minutes of optimized game routing on this account. Use them across your signed-in devices.', {
      badge: 'Free tier', note: ['60 minutes available', 'Time counts while an optimized route is active. Direct play and setup use no minutes.'],
      actions: [go('Start free', 'Free game picker'), checkExisting, go('Switch account', 'Returning sign in')],
      foot: 'One allowance per account. No payment details or automatic charge.',
    });
    const trial = (step, title, detail, options) => open(step, title, detail, { flow: 'Free hour and paywall', ...options });
    const gameNames = windows ? ['VALORANT', 'Counter-Strike 2', 'Dota 2'] : ['PUBG MOBILE', 'Free Fire', 'Mobile Legends', 'Call of Duty: Mobile'];
    const freePicker = trial('Free game picker', 'Pick a game', 'Choose a game to check its route.', { badge: '60m free available' });
    const gx = windows ? 297 : 24;
    const gw = windows ? 606 : 342;
    gameNames.forEach((game, i) => {
      d.tile(freePicker, gx, 290 + i * 69, gw, 58, game, windows ? 'Windows' : ios ? 'iOS' : 'Android', { to: name('Free permission · ' + game) });
    });
    button(freePicker, gx, windows ? 534 : 590, gw, 'Check my existing pass', { kind: 'secondary', to: name('Check existing access') });
    button(freePicker, gx, windows ? 592 : 648, gw, 'Play without optimization', { kind: 'ghost', to: name('Play without optimization') });
    for (const game of gameNames) {
      const paid = windows ? 'Windows' : ios ? 'iOS' : 'Android';
      const withGame = (stage) => stage + ' · ' + game;
      trial(withGame('Free permission'), 'Allow route optimization', `${paid} asks for connection permission on first use. Flagg will then compare routes for ${game}.`, {
        badge: 'System permission', note: ['Free balance stays saved', 'Permission and route checks do not use the allowance.'],
        actions: [go('Allow and check', withGame('Free measuring')), go('Not now', 'Free game picker')],
      });
      const testing = trial(withGame('Free measuring'), 'Checking routes', `Flagg is comparing direct and eligible relay paths for ${game}.`, {
        badge: 'Free tier', actions: [go('Cancel check', 'Free game picker')],
      });
      d.auto(testing, name(withGame('Free ready')), 2600);
      trial(withGame('Free ready'), 'Ready to play', `${game} has a better measured route in this example. Start the optimized route when you’re ready.`, {
        badge: 'Free tier', note: ['Measured RTT · Example', 'Direct 84 ms · Optimized 58 ms'],
        actions: [go('Optimize & play', withGame('Free playing')), go('Play directly', 'Free direct route'), go('Choose another game', 'Free game picker')],
      });
      trial(withGame('Free playing'), game, 'The optimized route is active. Your free balance is shared by all devices on this account.', {
        badge: '59m free left', color: c.green, note: ['Route active', 'The timer pauses when you disconnect.'],
        actions: [go('Disconnect', 'Free time paused'), go('Preview low balance', 'Free time almost used')],
      });
    }
    const resumed = board(name('Free game picker · Resumed balance'), freePicker.w, freePicker.h, config.key);
    resumed.flow = 'Free hour and paywall';
    resumed.revision = 'access-4';
    resumed.bg = freePicker.bg;
    resumed.items = JSON.parse(JSON.stringify(freePicker.items).replaceAll('60m free available', '59m free left'));
    trial('Free time paused', 'You have 59 minutes left', 'Your optimized route ended. The balance stays on your account for your next session.', {
      badge: 'Free tier paused', actions: [go('Choose a game', 'Free game picker · Resumed balance'), checkExisting],
    });
    trial('Free direct route', 'Use your normal connection', 'Your direct connection is available and won’t use any free minutes.', {
      badge: 'Free time unchanged', actions: [go('Choose another game', 'Free game picker'), go('Done', 'Free time paused')],
    });
    trial('Free time almost used', '5 minutes of free time left', 'When the free hour is used, optimization ends. Your game might need to reconnect on the direct connection.', {
      badge: '5m free left', color: c.amber,
      actions: [android ? noPassAction : go(windows ? 'Buy a pass' : 'Get a pass', buy), go('Preview the limit', 'Free time used'), go('Disconnect', 'Free time paused')],
      foot: 'Preview state for the in-session warning. Purchasing is optional.',
    });
    if (android) trial('Free time used · Play Billing enabled', 'Your free hour is used', 'Get a pass to continue optimized routing. Your ordinary internet connection stays available.', {
      badge: '0m free left', color: c.amber,
      note: ['Store checkout available', 'Eligible Play Billing release · Localized price shown by Google Play'],
      actions: [go('Get a pass', buy), go('Restore purchase', 'Restore purchases'), go('Continue without optimization', 'Play without optimization')],
    });
    trial('Free time used', 'Your free hour is used', android ? 'Optimization is locked for this account. An active pass unlocks routing again.' : 'Get a pass to keep using optimized routes. Your ordinary internet connection is available.', {
      badge: '0m free left', color: c.amber, note: ['Optimization paused', 'Your selected game stays saved. Reconnect the game if the connection dropped.'],
      actions: android ? [go('Check existing access', 'Check existing access'), go('Continue without optimization', 'Play without optimization')] : [noPassAction, checkExisting, go('Continue without optimization', 'Play without optimization')],
      foot: 'The free hour is a one-time allowance. Reinstalling does not reset it.',
    });
    open('Returning with an active pass', 'Your pass is ready', 'Your active pass has synced. Continue to your game library.', {
      badge: 'Access active', color: c.green, note: ['Account verified', account + ' · 18 days left (example)'], actions: [go('Choose a game', picker)],
    });
    open('Check existing access', 'Check your existing pass', 'Make sure you’re signed in with the account that received the purchase confirmation.', {
      flow: 'Access recovery', note: ['Checking this Flagg account', account],
      actions: [go('Check access', 'Returning with an active pass'), ...(!windows ? [go('Restore store purchase', 'Restore purchases')] : []), go('Switch account', 'Returning sign in')],
      foot: 'Example success path. A missing or unverified purchase keeps access locked.',
    });
    open('Access expired', 'Your pass expired', 'Your sessions are saved. A new pass restores access on your signed-in devices.', {
      flow: 'Access recovery', badge: 'Pass expired', color: c.amber, note: ['Prior pass', 'Ended 17 November 2026 · Example account'],
      actions: [android ? checkExisting : go('Get a new pass', buy), go('Play without optimization', 'Play without optimization')],
    });
    open('Access check offline', 'Connect to check access', 'Flagg can’t verify your pass right now. Reconnect and try again before starting a new optimization session.', {
      flow: 'Access recovery', badge: 'Offline', color: c.amber, actions: [go('Try again', 'Checking access'), go('Use the direct connection', 'Play without optimization')],
    });
    open('Purchase on another account', 'Check which account paid', 'Your store receipt or order is linked to a different Flagg account.', {
      flow: 'Access recovery', badge: 'Account mismatch', color: c.amber,
      note: ['Current account', `${account}. Switch to the account on your receipt.`],
      actions: [go('Switch account', 'Returning sign in'), go('Check existing access', 'Check existing access')],
    });
    open('Device limit reached', 'Your device list is full', 'Remove a device to use Flagg here. Removing an active device ends its optimized connection.', {
      flow: 'Access recovery', badge: 'Device limit', color: c.amber, note: ['3 of 3 devices registered', 'Example account · Windows PC, Android phone, iPhone'],
      actions: [go('Review device removal', 'Remove another device'), go('Use the direct connection', 'Play without optimization')],
    });
    open('Remove another device', 'Remove Windows PC?', 'This device will lose access and any active optimized route will end. You can add it again later.', {
      flow: 'Access recovery', badge: 'Manage devices', actions: [go('Remove Windows PC', 'Returning with an active pass', 'danger'), go('Cancel', 'Device limit reached')],
    });
    open('Session limit reached', 'Flagg is in use on another device', 'Disconnect the other session before optimizing this device.', {
      flow: 'Access recovery', badge: 'Session limit', color: c.amber, note: ['Connected device', 'Windows PC · VALORANT · Example session'],
      actions: [go('Check again', 'Returning with an active pass'), go('Use the direct connection', 'Play without optimization')],
    });
    if (windows) {
      open('Account on the website', 'Manage your pass in your browser', 'Use the same Google account to view orders, receipts and device access.', {
        flow: 'Account and settings', note: ['Signed in as', account], actions: [go('Back to settings', 'Account and settings')],
      });
      open(buy, 'Finish checkout in your browser', 'Buy a pass with the same Google account. Return here after the website confirms payment.', {
        flow: 'Web purchase handoff', badge: 'Checkout on the website', note: ['One prepaid pass', 'NPR 299 · 30 days · Example price · No automatic renewal'],
        actions: [go('Open browser checkout', 'Waiting for web purchase'), go('I already have a pass', 'Check existing access'), go('Back', 'No active pass')],
      });
      open('Waiting for web purchase', 'Waiting for payment confirmation', 'Keep the order in your browser. Once it’s verified, check access here and return to your game.', {
        flow: 'Web purchase handoff', badge: 'Payment pending', color: c.amber, note: ['Buying as', account],
        actions: [go('Check access', 'Returning with an active pass'), go('Reopen checkout', buy), go('Payment canceled', 'Web purchase canceled')],
        foot: 'Example refresh resolves after the website verifies your payment.',
      });
      open('Web purchase canceled', 'Checkout was canceled', 'Your account has no new pass. Check your order before starting another payment if you were charged.', {
        flow: 'Web purchase handoff', badge: 'Checkout canceled', color: c.amber,
        actions: [go('Open checkout again', buy), checkExisting, go('Back', 'No active pass')],
      });
    } else {
      if (ios) open('Active pass details', 'Your pass is active', 'This pass is linked to your Flagg account. You can manage store purchases under your Apple Account.', {
        flow: 'Account and settings', badge: 'Access active', color: c.green,
        note: ['Current pass', '18 days remaining · Example account'], actions: [go('Back to account', 'Account')],
      });
      open('Purchase verification', 'Checking your purchase', 'Flagg is verifying the store response. Keep your receipt if verification takes longer.', {
        flow: 'Native purchases', badge: 'Verifying purchase', note: ['Store confirmation received', 'Access starts after the store verifies the purchase.'],
        actions: [go('Check status', 'Purchase pending'), go('Return to access', 'No active pass')],
      });
      open('Purchase pending', 'Your purchase is pending', 'Your pass will be ready after the store confirms payment. Check again before purchasing a second time.', {
        flow: 'Native purchases', badge: 'Payment pending', color: c.amber,
        actions: [go('Check status again', 'Purchase verified'), go('Return to access', 'No active pass')],
        foot: 'Example recheck resolves once the store returns a verified purchase.',
      });
      open('Purchase canceled', 'Purchase canceled', 'Your pass hasn’t changed. If you were charged, restore or check your existing access before retrying.', {
        flow: 'Native purchases', badge: 'Purchase stopped', color: c.amber, actions: [go('Try again', buy), go('Restore purchase', 'Restore purchases'), go('Back', 'No active pass')],
      });
      open('Restore checking', 'Looking for purchases', 'Flagg checks your store purchases and the Flagg account that owns them.', {
        flow: 'Native purchases', badge: 'Checking store purchases', note: ['Signed in as', account],
        actions: [go('Use verified purchase', 'Purchase verified'), go('No purchase found', 'Restore result'), go('Wrong Flagg account', 'Purchase on another account')],
      });
    }

    const login = get(name(signIn));
    retarget(login, 'Continue with Google', name('Google sign-in handoff'));
    if (ios) retarget(login, 'Continue with Apple', name('Apple sign-in handoff'));
    const accountPage = get(name(windows ? 'Account and settings' : 'Account'));
    retarget(accountPage, 'Sign out', name('Signed out'));
    if (windows) retarget(accountPage, 'Manage account on website', name('Account on the website'));
    if (!windows) {
      if (android) retarget(accountPage, 'Manage pass', name('Billing unavailable'));
      else retarget(accountPage, 'Manage pass', name('Active pass details'));
      const plans = get(name(buy));
      retarget(plans, '‹  Back', name('No active pass'));
      const sheet = get(name('Store confirmation'));
      retarget(sheet, 'Preview verified purchase', name('Purchase verification'));
      retarget(sheet, 'Cancel', name('Purchase canceled'));
      const restore = get(name('Restore purchases'));
      retarget(restore, 'Check store purchases', name('Restore checking'));
      relabel(restore, 'Back to account', 'Back to access', name('No active pass'));
      relabel(restore, '‹  Account', '‹  Access', name('No active pass'));
      const missing = get(name('Restore result'));
      relabel(missing, 'Back to account', 'Back to access', name('No active pass'));
      relabel(missing, '‹  Account', '‹  Access', name('No active pass'));
      markChanged(missing);
      markChanged(restore);
      markChanged(sheet);
      if (android) {
        const unavailable = get(name('Billing unavailable'));
        relabel(unavailable, 'Back to account', 'Check existing access', name('Check existing access'));
        appendAction(unavailable, 24, 696, 342, 'Switch account', name('Returning sign in'));
        markChanged(unavailable);
      }
    }
    // Checkout after exhaustion must return to the exhausted gate on cancellation or pending payment.
    const exhaustedChain = windows
      ? [buy, 'Waiting for web purchase', 'Web purchase canceled']
      : [buy, 'Store confirmation', 'Purchase verification', 'Purchase pending', 'Purchase canceled'];
    const originalNames = exhaustedChain.map(name);
    const exhaustedNames = new Map(originalNames.map((original) => [original, original + ' · After free hour']));
    const gate = name('Free time used');
    const copyControl = (item) => {
      const copy = { ...item };
      if (item.to) copy.to = item.to === name('No active pass') || item.to === name('Account') || item.to === name('Account and settings') ? gate : exhaustedNames.get(item.to) || item.to;
      if (item.items) copy.items = item.items.map(copyControl);
      return copy;
    };
    originalNames.forEach((original) => {
      const source = get(original);
      const duplicate = board(exhaustedNames.get(original), source.w, source.h, source.section);
      duplicate.bg = source.bg;
      duplicate.revision = 'access-4';
      duplicate.flow = windows ? 'Web purchase handoff' : 'Native purchases';
      duplicate.items = source.items.map(copyControl);
      if (source.auto) duplicate.auto = { ...source.auto, to: exhaustedNames.get(source.auto.to) || source.auto.to };
    });
    for (const frame of [get(gate), get(name('Free time almost used')), ...(android ? [get(name('Free time used · Play Billing enabled'))] : [])]) {
      frame.items.forEach((item) => { if (exhaustedNames.has(item.to)) item.to = exhaustedNames.get(item.to); });
    }
    markChanged(login);
    markChanged(accountPage);
  }

  for (const phone of [false, true]) {
    const key = 'Website · ' + (phone ? 'Phone' : 'Desktop');
    const config = { w: phone ? 390 : 1440, key, prefix: key + ' · ', kind: 'web' };
    const name = (step) => config.prefix + step;
    const go = (caption, step, style) => [caption, name(step), style];
    const open = (step, title, detail, options) => drawStep(config, step, title, detail, options);
    const existing = d.boards.filter((a) => a.section === key);
    const find = (pattern) => existing.find((a) => pattern.test(a.name));
    const home = find(/· Home$/);
    const plans = find(/· Pricing/);
    const login = find(/· Google sign-in$/);
    const accountPage = find(/· Account and receipts$/);
    const checkout = find(/· Wallet checkout$/);
    const pending = find(/· Checking payment$/);
    const accountGate = open('Account sign-in gate', 'Sign in to view your account', 'See your pass, receipts and device access on this device.', {
      flow: 'Sign-in', actions: [go('Continue with Google', 'Account Google handoff', 'google'), ['Back to website', home.name]],
    });
    const purchaseSignIn = open('Checkout Google handoff', 'Finish Google sign-in', 'When you return, you’ll continue to the same 30-day pass checkout.', {
      flow: 'Sign-in', note: ['Saved purchase', 'Flagg Plus · 30 days · NPR 299 sample price'],
      actions: [['Continue after sign-in', checkout.name], go('Cancel sign-in', 'Checkout sign-in canceled')],
    });
    open('Checkout sign-in canceled', 'Sign-in canceled', 'Your plan is saved. Sign in again when you’re ready to continue checkout.', {
      flow: 'Sign-in recovery', badge: 'Checkout paused', actions: [['Resume sign-in', login.name], ['Back to plans', plans.name]],
    });
    open('Account Google handoff', 'Return to your account', 'You’ll return to your account after Google confirms your sign-in.', {
      flow: 'Sign-in', actions: [[ 'Continue after sign-in', accountPage.name ], go('Cancel sign-in', 'Account sign-in canceled')],
    });
    open('Account sign-in canceled', 'Sign-in canceled', 'Sign in again to see your account and orders.', {
      flow: 'Sign-in recovery', actions: [['Resume sign-in', accountGate.name], ['Back to website', home.name]],
    });
    open('Checkout session expired', 'Sign in to resume checkout', 'Your login expired. Sign back in to resume the same order and check its status before paying again.', {
      flow: 'Sign-in recovery', badge: 'Session expired', color: c.amber,
      actions: [go('Sign in', 'Order sign in'), ['Back to sales page', home.name]],
    });
    open('Order sign in', 'Sign in to check your order', 'Use the same Google account you used at checkout. Your order stays linked to that account.', {
      flow: 'Sign-in recovery', actions: [['Continue with Google', pending.name, 'google'], go('Use another account', 'Receipt belongs to another account')],
    });
    open('Receipt belongs to another account', 'This order belongs to another account', 'Switch to the account that started this order to see the receipt or verify its payment.', {
      flow: 'Payment recovery', badge: 'Account mismatch', color: c.amber, actions: [go('Switch account', 'Order sign in'), ['Go to my account', accountGate.name]],
    });
    open('Signed out', 'You’re signed out', 'Sign in again to see your access, orders and receipts.', {
      flow: 'Sign-in recovery', actions: [['Sign in', accountGate.name], ['Back to website', home.name]],
    });
    open('Account without a pass', 'Your free hour is available', 'Use Flagg on a supported device to spend your 60 free minutes. You can also buy a pass on this website.', {
      flow: 'Account and settings', badge: '60m free available',
      note: ['Signed in as', account], actions: [['Buy a 30-day pass', checkout.name], go('Check an existing order', 'Order sign in'), go('Sign out', 'Signed out')],
    });
    open('Free hour used', 'Your free hour is used', 'Buy a pass to use optimized routes again on devices signed in to this Flagg account.', {
      flow: 'Free hour and paywall', badge: '0m free left', color: c.amber,
      note: ['Flagg Plus', '30 days · NPR 299 example price · One-time payment'],
      actions: [['Buy a 30-day pass', checkout.name], go('Check an existing order', 'Order sign in'), ['Back to website', home.name]],
    });
    open('Refunded order', 'Payment refunded', 'This order was refunded. Access provided by this order has ended.', {
      flow: 'Payment recovery', badge: 'Refunded', color: c.amber, note: ['Refund details', 'NPR 299 · Example verified refund'],
      actions: [go('Check access status', 'Free hour used'), go('View orders', 'Order sign in')],
    });
    for (const alternate of [false, true]) {
      const suffix = alternate ? ' · Khalti' : '';
      const wallet = alternate ? 'Khalti' : 'eSewa ePay';
      const method = find(new RegExp('· Wallet checkout' + suffix + '$'));
      const status = find(new RegExp('· Checking payment' + suffix + '$'));
      const verifying = open('Verifying payment' + suffix, 'Verifying payment', 'Flagg is checking the wallet’s response. Keep your order reference if you close this page.', {
        flow: alternate ? 'Khalti checkout' : 'eSewa checkout', badge: 'Verification in progress',
        note: ['Waiting for ' + wallet, 'NPR 299 · Example order'], actions: [[ 'Check status', status.name ]],
      });
      d.auto(verifying, status.name, 2000);
      const handoff = open('Wallet handoff' + suffix, 'Approve payment in ' + wallet, 'After authorizing the payment, return to Flagg. Access is added when the payment is verified.', {
        flow: alternate ? 'Khalti checkout' : 'eSewa checkout', badge: 'Hosted wallet handoff', note: ['Payment summary', 'NPR 299 · Flagg Plus 30-day pass · Example order'],
        actions: [['Return from wallet', verifying.name], ['Choose another method', method.name]],
      });
      retarget(method, `Continue to ${wallet}`, handoff.name);
      markChanged(method);
    }
    retarget(login, 'Continue with Google', purchaseSignIn.name);
    for (const a of [home, accountPage]) markChanged(a);
    // The compact website header keeps checkout sign-in, while a signed-out Account action has its own return path.
    if (phone) appendAction(home, 20, 835, 350, 'Account', accountGate.name);
    else appendAction(home, 88, 586, 182, 'Open account', accountGate.name);
    appendAction(accountPage, phone ? 20 : 370, 705, phone ? 350 : 250, 'Sign out', name('Signed out'));
  }
}

// Presentation pass keeps the established access and payment destinations intact.
function polishProduct(d) {
  const { c, box, text, line, logo, button, gameArt, shape, poly, pill } = d;
  function poster(a, x, y, w, h, game, selected, to, subtitle) {
    const u = { type:'unit', role:'Game tile', name:game, x,y,w,h,to,items:[] };
    a.items.push(u);
    gameArt(u,0,0,w,h,game);
    box(u,0,h-57,w,57,'#0B0C0DF2',{r:0});
    text(u,12,h-49,game,game.length>17?14:18,c.ink,{weight:750,w:w-24});
    text(u,12,h-23,subtitle||'Tap to select',10,selected?c.accent:c.muted,{w:w-24});
    box(u,0,0,w,h,null,{r:7,stroke:selected?c.accent:'#343539'});
    if(selected) {box(u,w-29,9,20,20,c.accent,{r:5}); poly(u,[[w-24,19],[w-20,23],[w-14,15]],c.dark,2);}
  }
  for(const a of d.boards) {
    a.revision='night-shift-2';
    // Proposed web pricing. Store checkout continues to use store-localized prices.
    const visit = items => items.forEach(i=>{
      if(i.type==='text') i.value=i.value.replace(/NPR 399/g,'NPR 299').replace(/Sandbox price/g,'Monthly pass').replace(/Sample price for sandbox testing\./g,'One-time payment · Manual renewal.');
      if(i.type==='text'&&a.section.startsWith('Website')) {
        const copy={
          'Hosted test checkout':'Secure wallet checkout', 'Test total':'Total',
          'Choose a wallet for your test payment.':'Choose how you’d like to pay.',
          'Verified sandbox payment':'Payment verified', 'Sandbox payment pending':'Payment pending',
          'Test payment confirmed':'You’re ready to play', 'Test receipt':'Receipt',
          'Verified sandbox order':'Payment verified',
        };
        i.value=copy[i.value]||i.value;
        i.value=i.value.replace('30-day test pass','30-day pass').replace(' · Sample receipt',' · Receipt');
      }
      if(i.items) visit(i.items);
    }); visit(a.items);
    if(a.section.startsWith('Mobile')) {
      // Navigation uses quiet labels and a small active indicator instead of three boxed buttons.
      const activeTab=a.items.find(i=>i.type==='box'&&i.y===758);
      a.items=a.items.filter(i=>!(i.type==='box'&&i.y===758));
      for(const i of a.items.filter(i=>i.role==='Button'&&i.y===760)) {
        i.items.filter(n=>n.type==='box').forEach(n=>{n.fill=null;n.stroke=null;});
        const t=i.items.find(n=>n.type==='text');
        t.value=t.value.replace(/^[▶◴◉]\s*/, ''); t.size=13;
        if(activeTab&&i.x===activeTab.x) { t.fill=c.accent; box(i,36,43,26,2,c.accent,{r:1}); }
      }
      const isFree=/Free game picker/.test(a.name);
      const isPicker=/ · Pick a game(?: · |$)/.test(a.name);
      if(!isPicker&&!isFree) continue;
      const old=a.items.filter(i=>i.role==='Game tile');
      if(old.length!==4) continue;
      const selected=old.find(i=>i.items.some(n=>n.stroke===c.accent));
      const game=selected?selected.name:old[0].name;
      const action=a.items.find(i=>i.role==='Button'&&/Optimize/.test(i.name));
      const account=a.name.split(' · ')[0]+' · '+(isFree?'Check existing access':'Account');
      const prefix=a.name.split(' · ')[0]+' · ';
      const resumed=/Resumed/.test(a.name);
      a.items=[];
      text(a,26,15,'9:41',13,c.ink,{weight:700}); text(a,299,15,'5G   ▰',12,c.ink,{w:65,align:'right'});
      logo(a,24,52);
      button(a,282,50,84,'Account',{kind:'ghost',h:36,to:account});
      text(a,24,111,'YOUR NEXT SESSION',10,c.accent,{mono:true,weight:600});
      text(a,24,132,'Pick your game.',39,c.ink,{weight:800,w:342});
      text(a,24,187,'We’ll find the best measured route.',14,c.muted,{w:342});
      box(a,24,226,342,44,c.panel,{stroke:c.line,r:7});
      poly(a,[[39,240],[48,240],[52,244],[52,250],[48,254],[41,254],[37,250],[37,244],[39,240]],c.muted,1.5);
      line(a,51,253,56,258,c.muted,1.5); text(a,67,240,'Search your games',13,c.muted);
      text(a,24,290,'MOBILE LIBRARY',10,c.muted,{mono:true,weight:600});
      text(a,268,290,'4 supported',11,c.muted,{w:98,align:'right'});
      old.forEach((i,k)=>poster(a,24+(k%2)*177,319+Math.floor(k/2)*154,165,140,i.name,!isFree&&i.name===game,i.to,isFree?'Check route  ↗':i.name===game?'Selected  ·  Ready to check':'Select game'));
      box(a,24,640,342,37,c.soft,{r:6});
      text(a,36,651,isFree?(resumed?'59 min free remaining':'60 min free remaining'):'Pass active  ·  Ready when you are',12,c.accent,{weight:600,w:312});
      if(action) button(a,24,692,342,'Optimize & play',{h:50,to:action.to});
      else text(a,24,701,'Choose a game to check its route.',13,c.muted,{w:342,align:'center'});
      line(a,0,760,390,760);
      for(const [k,label] of ['Play','History','Account'].entries()) {
        button(a,16+122*k,769,114,label,{kind:'ghost',h:38,to:prefix+(k===0?(isFree?'Free game picker':'Pick a game'):k===1?'Session history':isFree?'Check existing access':'Account')});
        const u=a.items[a.items.length-1];u.items[0].stroke=null;
        if(k===0){u.items[1].fill=c.accent;box(u,43,35,28,2,c.accent,{r:1});}
      }
      box(a,124,829,142,4,c.muted,{r:2});
    }
    if(a.section==='Desktop · Windows') {
      if(/Free game picker/.test(a.name)) {
        const games=a.items.filter(i=>i.role==='Game tile');
        const links=a.items.filter(i=>i.role==='Button');
        a.items=[];
        logo(a,40,35);text(a,40,119,'A better route starts here.',51,c.ink,{weight:800,w:1000});
        text(a,42,191,'Pick a game. We’ll compare the direct path and available relays.',17,c.muted,{w:1000});
        pill(a,914,40,/Resumed/.test(a.name)?'59 min free left':'60 min free left',{w:242});
        games.forEach((i,k)=>poster(a,40+k*378,266,364,288,i.name,false,i.to,'Check route  ↗'));
        text(a,42,589,'Free time counts only while optimized routing is active.',14,c.muted,{w:1030});
        links.forEach((i,k)=>button(a,40+k*344,654,326,i.name,{kind:'secondary',to:i.to}));
      }

      // Active item carries the only filled navigation surface.
      for(const i of a.items.filter(i=>i.role==='Button'&&i.x===16&&i.w===171)){
        const active=a.items.some(n=>n.type==='box'&&n.x===10&&n.y===i.y+4);
        i.items[0].stroke=null;i.items[0].fill=active?c.raised:null;
        i.items[1].fill=active?c.ink:c.muted;i.items[1].align='left';i.items[1].x=16;
      }
      if(/Game picker/.test(a.name)) {
        const tiles=a.items.filter(i=>i.role==='Game tile');
        if(tiles.length===3){
          a.items=a.items.filter(i=>i.role!=='Game tile'&&!(i.type==='text'&&i.x===259&&i.y>=579&&i.y<=600));
          tiles.forEach((i,k)=>{
            const active=i.items.some(n=>n.stroke===c.accent);
            poster(a,259,281+k*128,369,114,i.name,active,i.to,k===2?'Steam · Supported':'Installed · Ready to play');
          });
        }
      }
      // A session failure is a separate prototype state, not a customer-facing preview action.
      for(const i of a.items.filter(i=>i.role==='Button'&&i.name==='Preview a route interruption')) {
        i.name='Connection health';i.items.find(n=>n.type==='text').value='Connection health';
      }
    }
  }

  const home=d.boards.find(a=>a.name==='01 Website · Desktop · Home');
  if(home){
    const old=home.items.filter(i=>i.role==='Button');
    const plans=old.find(i=>i.name==='See plans & downloads');
    home.items=home.items.filter(i=>i.y<76||(i.type==='poly'&&Math.max(...i.points.map(p=>p[1]))<76));home.h=1080;
    for(const i of home.items.filter(i=>i.role==='Button'))i.items[0].stroke=null;
    text(home,88,150,'YOUR FIRST HOUR IS FREE',11,c.accent,{mono:true,weight:600});
    text(home,84,193,'STAY IN',82,c.ink,{weight:800,w:610});
    text(home,84,291,'THE FIGHT.',82,c.accent,{weight:800,w:610});
    text(home,88,414,'Flagg looks for a faster way to your game server, so you can spend more time in the match.',20,c.muted,{w:535});
    button(home,88,531,240,'See app availability',{h:52,to:plans.to});
    button(home,344,531,202,'Find your game',{kind:'secondary',h:52,to:'Website · Desktop · Supported games'});
    text(home,88,605,'Setup and connection checks are free.',13,c.muted,{w:530});
    box(home,734,139,618,517,c.dark,{stroke:c.line,r:10});
    text(home,756,159,'HOW FLAGG HELPS',11,c.muted,{mono:true,weight:600});
    pill(home,1178,151,'First session',{w:150,color:c.green});
    gameArt(home,754,198,578,194,'VALORANT');
    box(home,754,338,578,54,'#0B0C0DEB',{r:0});
    text(home,774,350,'VALORANT',28,c.ink,{weight:750});
    text(home,1162,357,'Singapore',12,c.muted,{w:148,align:'right'});
    text(home,774,420,'Your first hour',15,c.muted,{weight:650});
    text(home,774,456,'Play free',46,c.accent,{weight:750});
    text(home,774,531,'One hour of optimized play per account.',16,c.ink,{w:530});
    text(home,774,575,'Prepaid passes when you want more time.',14,c.muted,{w:530});
    text(home,774,614,'No automatic renewal.',12,c.muted,{w:530});
    line(home,88,712,1352,712);
    text(home,88,748,'SAVE YOUR FREE HOUR FOR PLAY.',33,c.ink,{weight:750,w:1000});
    [
      ['Pick your game','Start with a supported title and the region you play in.'],
      ['Let Flagg handle the connection','Flagg checks for a faster path before you queue.'],
      ['See your time with Flagg','See which games you used Flagg with and for how long.'],
    ].forEach(([title, detail], index) => {
      const x = 88 + index * 428;
      text(home,x,842,title,23,c.ink,{weight:700});
      text(home,x,885,detail,15,c.muted,{w:390});
    });
    line(home,88,990,1352,990);logo(home,88,1020);
    text(home,1000,1028,'Windows  /  Android  /  iOS',13,c.muted,{w:352,align:'right'});
  }
  const monthlyPass=productContract.plans.find(plan=>plan.id==='monthly');
  const longPass=productContract.plans.find(plan=>plan.id==='half-year');
  const monthlyTotal=monthlyPass.amountMinor*(longPass.days/monthlyPass.days);
  const passSaving=Math.floor(100*(monthlyTotal-longPass.amountMinor)/monthlyTotal);
  const savingCopy='Save '+passSaving+'% vs. monthly';
  const pricing=d.boards.find(a=>a.name==='02 Website · Desktop · Pricing & downloads');
  if(pricing){
    const destinations=pricing.items.filter(i=>i.role==='Button');
    const buy=destinations.find(i=>i.name==='Continue to checkout');
    pricing.items=pricing.items.filter(i=>i.y<100||(i.type==='poly'&&Math.max(...i.points.map(p=>p[1]))<100));pricing.h=1120;
    text(pricing,88,130,'Flagg passes.',57,c.ink,{weight:800,w:1264});
    text(pricing,90,213,'Start with one free hour. Pick a prepaid pass when you’re ready.',18,c.muted,{w:1200});
    pill(pricing,90,260,'ONE HOUR FREE',{w:254});
    const plans=productContract.plans.map((p,i)=>[p.name.toUpperCase(),String(p.amountMinor/100),p.days+' days',['For the weekend grind.','Your everyday queue.',savingCopy][i]]);
    plans.forEach(([name,price,duration,desc],k)=>{
      const x=88+k*428;
      box(pricing,x,328,408,390,k===1?'#20251A':c.panel,{stroke:k===1?c.accent:c.line,r:9});
      if(k===1){box(pricing,x,308,408,28,c.accent,{r:4});text(pricing,x,314,'EVERYDAY PLAY',10,c.dark,{mono:true,weight:700,w:408,align:'center'});}
      text(pricing,x+28,363,name,12,k===1?c.accent:c.muted,{mono:true,weight:600});
      text(pricing,x+28,412,'NPR',13,c.muted);text(pricing,x+26,437,price,72,c.ink,{weight:800});
      text(pricing,x+28,530,duration+' · One-time payment',14,c.muted,{w:352});
      line(pricing,x+28,572,x+380,572);text(pricing,x+28,595,desc,17,c.ink,{weight:600});
      // Each pass preserves its order summary and payment recovery destinations.
      button(pricing,x+28,644,352,'Choose '+duration,{kind:k===1?'primary':'secondary',to:buy&&buy.to});
    });
    text(pricing,88,761,'Get your setup ready.',32,c.ink,{weight:750});
    text(pricing,88,812,'Windows  ·  Android  ·  iOS',17,c.muted);
    text(pricing,88,848,'Installers and store releases are pending. Your pass stays with your account.',14,c.muted,{w:850});
    text(pricing,88,921,'Payment options depend on availability',19,c.ink,{weight:650});
    text(pricing,88,955,'Prepaid access. Manual renewal. No automatic charges.',14,c.muted);
    line(pricing,88,1030,1352,1030);logo(pricing,88,1057);
  }
  // Keep the chosen duration through Google handoff, wallet selection and payment recovery.
  const originals=d.boards.filter(a=>a.section.startsWith('Website') &&
    /Google sign-in|Wallet checkout|Checking payment|Confirmed payment|Canceled or expired payment|Checkout Google handoff|Checkout sign-in canceled|Checkout session expired|Verifying payment|Wallet handoff|Account and receipts|Refunded order|Order sign in|Receipt belongs to another account/.test(a.name));
  for(const [suffix,amount,duration] of [['Weekly',149,'7 days'],['Six months',999,'6 months']]) {
    const mapping=new Map(originals.map(a=>[a.name,a.name+' · '+suffix]));
    for(const original of originals) {
      const a=JSON.parse(JSON.stringify(original));a.name=mapping.get(original.name);a.flow='Checkout · '+suffix;
      const update=items=>items.forEach(i=>{
        if(i.to&&mapping.has(i.to))i.to=mapping.get(i.to);
        if(i.value)i.value=i.value.replace(/NPR 299/g,'NPR '+amount).replace(/30 days/g,duration).replace(/30-day/g,suffix==='Weekly'?'7-day':'6-month');
        if(i.items)update(i.items);
      });update(a.items);
      if(a.auto&&mapping.has(a.auto.to))a.auto.to=mapping.get(a.auto.to);
      d.boards.push(a);
    }
    const desktopPlan=d.boards.find(a=>a.name==='02 Website · Desktop · Pricing & downloads');
    const selected=desktopPlan.items.find(i=>i.role==='Button'&&i.name==='Choose '+duration.replace('6 months','180 days').replace('1 month','30 days'));
    if(selected) selected.to=mapping.get('03 Website · Desktop · Google sign-in');
  }
  const phonePlans=d.boards.find(a=>a.name==='08 Website · Phone · Pricing');
  if(phonePlans){
    phonePlans.h=1080;phonePlans.items=phonePlans.items.filter(i=>i.y<70||(i.type==='poly'&&Math.max(...i.points.map(p=>p[1]))<70));
    text(phonePlans,24,106,'Flagg passes.',37,c.ink,{weight:800,w:342});
    text(phonePlans,24,164,'Your first hour of optimized play is free.',15,c.muted,{w:342});
    const options=productContract.plans.map((plan,index)=>[plan.name,String(plan.amountMinor/100),plan.days+' days',[' · Weekly','',' · Six months'][index]]);
    options.forEach(([name,price,duration,suffix],k)=>{
      const y=222+k*224;
      box(phonePlans,24,y,342,204,k===1?'#20251A':c.panel,{stroke:k===1?c.accent:c.line,r:8});
      text(phonePlans,42,y+18,name.toUpperCase(),11,k===1?c.accent:c.muted,{mono:true,weight:600});
      text(phonePlans,41,y+45,'NPR '+price,44,c.ink,{weight:800});
      text(phonePlans,42,y+104,duration+' · One-time payment',13,c.muted);
      if(k===2)text(phonePlans,42,y+124,savingCopy,13,c.accent,{weight:700});
      button(phonePlans,42,y+146,306,'Choose '+duration,{kind:k===1?'primary':'secondary',h:42,to:'09 Website · Phone · Google sign-in'+suffix});
    });
    text(phonePlans,24,932,'Payment options depend on availability',17,c.ink,{weight:650});
    text(phonePlans,24,970,'PC + phone. Manual renewal. No auto charges.',12,c.muted,{w:342});
    text(phonePlans,24,1016,'Google sign-in keeps your access together.',12,c.muted,{w:342});
  }

}

// Expanded full-product surfaces. All stateful examples are explicitly illustrative.
function drawProductUI(d) {
 const {c,board,box,text,line,poly,shape,pill,button,logo,gameArt,tile}=d;
 const configs=[['Desktop · Windows','Desktop / ',true],['Mobile · iOS','iOS · ',false],['Mobile · Android','Android · ',false]];
 const added=[];
 const get=n=>d.boards.find(a=>a.name===n);
 const hot=(a,x,y,w,h,name,to)=>a.items.push({type:'unit',role:'Navigation',name,x,y,w,h,to,items:[]});
 function eyebrow(a,x,y,s,color=c.accent){text(a,x,y,s.toUpperCase(),10,color,{mono:true,weight:600});}
 function metric(a,x,y,w,label,value,foot,color=c.ink){box(a,x,y,w,102,c.panel,{stroke:c.line,r:8});eyebrow(a,x+15,y+14,label,c.muted);text(a,x+14,y+32,value,36,color,{weight:750});text(a,x+15,y+79,foot,10,c.muted,{w:w-28});}
 function chart(a,x,y,w,h){
  box(a,x,y,w,h,c.dark,{r:8,stroke:c.line});
  eyebrow(a,x+16,y+15,'ROUND-TRIP TIME · EXAMPLE',c.muted);
  [0,1,2].forEach(i=>line(a,x+16,y+48+i*24,x+w-16,y+48+i*24,'#25292E'));
  const paths=[[24,31,18,42,20,25,19,44,28,21,24,31,20,25,24],[64,67,63,65,68,66,64,70,66,69,65,68,66,67,65]];
  paths.forEach((p,k)=>poly(a,p.map((v,i)=>[x+18+i*(w-36)/(p.length-1),y+38+v]),k?c.accent:'#767D88',k?2.3:1.5));
  text(a,x+16,y+h-28,'Direct',11,c.muted);text(a,x+87,y+h-28,'Via Flagg',11,c.accent);text(a,x+w-91,y+h-28,'Last 30 sec',10,c.muted);
 }
 function poster(a,x,y,w,h,game,to,tag){gameArt(a,x,y,w,h,game);box(a,x,y+h-56,w,56,'#090B0EF0',{r:0});text(a,x+13,y+h-47,game,game.length>18?14:19,c.ink,{weight:700,w:w-26});text(a,x+13,y+h-21,tag||'View game',10,c.muted,{w:w-26});hot(a,x,y,w,h,game,to);}
 for(const [section,prefix,desktop] of configs){
  const W=desktop?1280:390,H=desktop?840:932;
  const name=s=>prefix+s;
  const game=desktop?'VALORANT':'PUBG MOBILE';
  const pick=desktop?'Game picker':'Pick a game';
  const account=desktop?'Account and settings':'Account';
  const oldReady=desktop?'Optimized and ready':'Optimized';
  const permission=desktop?'Windows setup':'Connection permission';
  const supported=desktop?['VALORANT','Counter-Strike 2','Dota 2']:['PUBG MOBILE','Free Fire','Mobile Legends','Call of Duty: Mobile'];
  const x=desktop?228:24,w=desktop?1016:342,top=desktop?169:221;
  function screen(step,title,sub,group='Game discovery',active='Play'){
   const a=board(name(step),W,H,section);a.flow=group;a.revision='product-ui-4';added.push(a);
   if(desktop){
    box(a,0,0,196,H,c.dark,{r:0});line(a,196,0,196,H);logo(a,24,32);
    text(a,24,97,'YOUR SPACE',10,c.muted,{mono:true,weight:600});
    [['Play','Play hub'],['Sessions','Session report'],['Network','Network check'],['Account','Pass hub']].forEach(([label,to],i)=>{
     const yy=130+i*53;button(a,16,yy,164,label,{kind:active===label?'secondary':'ghost',h:42,to:name(to)});
     const u=a.items.at(-1);u.items[0].stroke=null;u.items[1].align='left';u.items[1].x=18;
     if(active===label){u.items[0].fill=c.raised;box(a,16,yy+10,3,22,c.accent,{r:0});}
    });
    line(a,24,666,172,666);eyebrow(a,24,691,'PASS ACTIVE');text(a,24,716,'18 days remaining',12,c.muted);
    button(a,16,756,164,'Personalize',{kind:'ghost',h:38,to:name('Theme studio')});
    text(a,228,32,'PLAY / '+(active==='Play'?'LIBRARY':active.toUpperCase()),10,c.muted,{mono:true,weight:600});
    button(a,1103,23,141,'My account',{kind:'ghost',h:35,to:name('Pass hub')});
    text(a,x,78,title,44,c.ink,{weight:800,w:w});text(a,x,135,sub,14,c.muted,{w:w});
   }else{
    text(a,26,15,'9:41',13,c.ink,{weight:700});text(a,301,15,'5G  ▰',12,c.ink,{w:65,align:'right'});logo(a,24,53);
    button(a,278,51,88,'My pass',{kind:'ghost',h:35,to:name('Pass hub')});
    eyebrow(a,24,111,active==='Play'?'YOUR NEXT SESSION':active);
    text(a,24,133,({'Your next win starts here.':'Your next game.','Your pass. Your devices.':'Your account.','A little help, when needed.':'Here to help.','Your registered devices.':'Your devices.','You choose what to share.':'Your diagnostics.'})[title]||title,title.length>18?28:34,c.ink,{weight:800,w:342});text(a,24,182,sub,13,c.muted,{w:342});
    line(a,0,861,390,861);
    [['Play','Play hub'],['Sessions','Session report'],['Network','Network check'],['Account','Pass hub']].forEach(([label,to],i)=>{
     button(a,8+i*95,872,88,label,{kind:'ghost',h:33,to:name(to)});const u=a.items.at(-1);u.items[0].stroke=null;
     if(label===active){u.items[1].fill=c.accent;box(u,32,32,24,2,c.accent,{r:1});}
    });box(a,124,921,142,4,c.muted,{r:2});
   }return a;
  }
  let a=screen('Play hub','Your next win starts here.','Pick a game. We’ll compare the available routes.');
  if(desktop){
   gameArt(a,x,top,w,235,game);box(a,x,top+115,w,120,'#0A0D11E8',{r:0});
   eyebrow(a,x+24,top+133,'LAST PLAYED');text(a,x+22,top+151,game,43,c.ink,{weight:800});
   text(a,x+24,top+205,'Singapore · Automatic route selection',13,c.muted);
   button(a,x+w-245,top+161,219,'Optimize & play',{h:48,to:name(permission)});
   eyebrow(a,x,435,'YOUR LIBRARY',c.muted);
   button(a,x+w-155,424,155,'Browse games  ↗',{kind:'ghost',h:30,to:name('Browse games')});
   supported.forEach((g,i)=>poster(a,x+i*343,475,330,209,g,i?name(pick+' · '+g):name('Game detail'),i?'Supported · View game':'Last played · View game'));
   box(a,x,712,w,79,c.panel,{stroke:c.line});text(a,x+18,729,'Make this your setup.',20,c.ink,{weight:700});text(a,x+18,760,'Themes, density and reduced motion.',12,c.muted);button(a,x+w-197,731,177,'Open theme studio',{kind:'secondary',h:40,to:name('Theme studio')});
  }else{
   gameArt(a,x,top,w,175,game);box(a,x,top+104,w,71,'#080B0DEB',{r:0});eyebrow(a,x+13,top+115,'LAST PLAYED');text(a,x+12,top+134,game,26,c.ink,{weight:800});
   eyebrow(a,x,421,'YOUR LIBRARY',c.muted);button(a,260,410,106,'Browse all',{kind:'ghost',h:29,to:name('Browse games')});
   supported.forEach((g,i)=>poster(a,x+(i%2)*177,453+Math.floor(i/2)*148,165,135,g,i?name(pick+' · '+g):name('Game detail'),'View game  ↗'));
   button(a,x,777,w,'Optimize & play',{h:52,to:name(permission)});
  }
  a=screen('Browse games','Find your next game.','Supported games, clear routing scope.');
  box(a,x,top,w,44,c.panel,{stroke:c.line});text(a,x+16,top+14,'Search games',13,c.muted);hot(a,x,top,w,44,'Search games',name('Search games'));
  button(a,x,top+60,104,'All games',{h:31,to:name('Browse games')});button(a,x+114,top+60,104,'Favorites',{kind:'secondary',h:31,to:name('Favorite games')});
  supported.forEach((g,i)=>poster(a,x+(desktop?i%3:i%2)*(desktop?343:177),top+114+Math.floor(i/(desktop?3:2))*(desktop?234:163),desktop?330:165,desktop?213:149,g,i?name(pick+' · '+g):name('Game detail'),prefix.startsWith('iOS')?'Destination-scoped':'Selected-game routing'));
  a=screen('Favorite games','Your regular rotation.','One place for the games you come back to.');
  poster(a,x,top,desktop?480:w,desktop?300:230,game,name('Game detail'),'Favorite · Route ready to check');
  button(a,x,top+(desktop?328:252),desktop?480:w,'Browse all supported games',{kind:'secondary',to:name('Browse games')});
  a=screen('Search games','Search the library.','Example search: '+(desktop?'VAL':'PUBG'));
  box(a,x,top,w,48,c.raised,{stroke:c.accent});text(a,x+17,top+15,desktop?'VAL':'PUBG',15,c.ink,{weight:600});
  tile(a,x,top+75,w,80,game,'Supported · View routing details',{to:name('Game detail')});button(a,x,top+184,desktop?300:w,'Try an unmatched search',{kind:'secondary',to:name('No search results')});
  a=screen('No search results','No matches yet.','Try another title or check the supported catalog.');
  box(a,x,top,w,48,c.panel,{stroke:c.line});text(a,x+17,top+15,'Unknown game',15,c.muted);text(a,x,top+105,'Your game isn’t listed?',28,c.ink,{weight:750,w:w});text(a,x,top+152,'We only enable routing for reviewed game profiles.',14,c.muted,{w:w});button(a,x,top+232,desktop?340:w,'Browse supported games',{to:name('Browse games')});button(a,x,top+290,desktop?340:w,'Request a game',{kind:'secondary',to:name('Support hub')});
  a=screen('Game detail',game,'Your game, with the routing scope made clear.');
  gameArt(a,x,top,desktop?590:w,desktop?260:164,game);
  const dx=desktop?850:x,dy=desktop?top:410,dw=desktop?394:w;
  eyebrow(a,dx,dy,'SERVER REGION');text(a,dx,dy+27,'Singapore',29,c.ink,{weight:750});button(a,dx,dy+80,dw,'Automatic · Change region',{kind:'secondary',to:name('Choose region')});
  text(a,dx,dy+149,prefix.startsWith('iOS')?'Routes approved game destinations. Shared endpoints may be unsupported.':'Routes the selected game profile. Other app traffic stays on your normal connection.',13,c.muted,{w:dw});
  pill(a,dx,dy+221,'Check before you connect',{w:235});
  button(a,desktop?x:24,desktop?top+440:733,desktop?590:w,'Optimize & play',{h:52,to:name(permission)});
  button(a,desktop?850:24,desktop?top+440:796,desktop?394:w,'How routing works',{kind:'secondary',h:42,to:name('Routing scope')});
  a=screen('Choose region','Let the route decide.','Automatic compares eligible paths before you play.');
  [['Automatic','Recommended · Compare eligible regions'],['Singapore','SG relay · Availability checked before connecting'],['India','India relay · May change your game connection']].forEach(([h,b],i)=>{
   const yy=top+i*105;box(a,x,yy,w,90,i?c.panel:c.soft,{stroke:i?c.line:c.accent});text(a,x+17,yy+15,h,20,c.ink,{weight:700});text(a,x+17,yy+49,b,12,c.muted,{w:w-35});hot(a,x,yy,w,90,h,name(i===2?'India unavailable':'Game detail'));
  });text(a,x,top+346,'Region preference does not move the game server.',13,c.muted,{w:w});
  a=screen('India unavailable','India is unavailable.','Choose another eligible region or play directly.','Support and recovery','Network');
  pill(a,x,top,'No route enabled',{color:c.amber,w:194});text(a,x,top+73,'No optimized connection was started. Your normal connection stays available.',16,c.muted,{w:w});button(a,x,top+187,desktop?400:w,'Choose another region',{to:name('Choose region')});button(a,x,top+246,desktop?400:w,'Back to games',{kind:'secondary',to:name('Play hub')});
  a=screen('Routing scope','Know what connects.','A game picker should never hide the network scope.');
  const scope=[['What Flagg can do','Compare supported routes and keep the best verified option.'],['What changes','Selected traffic leaves through Singapore or India while connected.'],['What stays honest',prefix.startsWith('iOS')?'iOS uses approved destination routes, not arbitrary per-app filtering.':'Game and network compatibility are checked before routing.'],['When direct wins','Use your normal connection. No free time is consumed.']];
  scope.forEach(([h,b],i)=>{const yy=top+i*(desktop?110:133);eyebrow(a,x,yy,'0'+(i+1));text(a,x+35,yy,h,18,c.ink,{weight:700});text(a,x+35,yy+33,b,13,c.muted,{w:w-40});line(a,x,yy+(desktop?88:110),x+w,yy+(desktop?88:110));});
  a=screen('Live session','You’re connected.','Example session · '+game,'Session control','Sessions');
  const mw=desktop?Math.floor((w-32)/3):106;
  [['VIA FLAGG','58 ms','Measured RTT',c.accent],['JITTER','3 ms','Successive RTT',c.ink],['PACKET LOSS','0.0%','Latest test',c.ink]].forEach(([h,v,f,color],i)=>metric(a,x+i*(mw+(desktop?16:12)),top,mw,h,v,f,color));
  chart(a,x,top+124,w,desktop?206:157);
  const yy=top+(desktop?357:305);
  box(a,x,yy,w,desktop?91:131,c.panel,{stroke:c.line});eyebrow(a,x+15,yy+15,'ACTIVE ROUTE');text(a,x+15,yy+40,'Singapore relay',21,c.ink,{weight:700});text(a,x+15,yy+75,'12:48 connected · Last checked just now',11,c.muted,{w:w-30});
  button(a,x,desktop?top+482:733,desktop?310:165,'Disconnect',{kind:'secondary',h:49,to:name('Session report')});button(a,desktop?x+326:x+177,desktop?top+482:733,desktop?310:165,'Route details',{h:49,to:name('Route details')});
  if(desktop)button(a,x+652,top+482,364,'Compact view',{kind:'ghost',h:49,to:name('Compact session')});
  a=screen('Route details','The path you’re using.','Example route · No hidden performance claims.','Session control','Network');
  const rowH=desktop?104:124;
  [['YOUR DEVICE','Normal internet access'],['SINGAPORE RELAY','Encrypted device-to-relay transport'],['GAME DESTINATION',game+' · Approved profile']].forEach(([h,b],i)=>{
   const yy=top+i*rowH;box(a,x+3,yy+4,20,20,i===1?c.accent:c.raised,{r:10,stroke:c.line});if(i<2)line(a,x+13,yy+26,x+13,yy+rowH,c.line,2);eyebrow(a,x+48,yy+1,h,c.muted);text(a,x+48,yy+30,b,desktop?19:15,c.ink,{w:w-55,weight:600});
  });text(a,x,top+3*rowH+17,'Changing relay can interrupt the match. Recheck between games.',13,c.muted,{w:w});button(a,x,desktop?top+460:779,desktop?400:w,'Back to session',{to:name('Live session')});
  a=screen('Network check','A clearer connection.','Check the path before changing your setup.','Network diagnostics','Network');
  [['Internet access','Available',c.green],['Connection permission','Allowed',c.green],['Singapore relay','Reachable · 58 ms sample',c.accent],['India relay','Reachable · 72 ms sample',c.muted],['Game profile','Current',c.green]].forEach(([h,b,color],i)=>{
   const yy=top+i*83;line(a,x,yy+70,x+w,yy+70);text(a,x,yy+10,h,17,c.ink,{weight:600,w:desktop?500:w});text(a,desktop?x+560:x,desktop?yy+10:yy+40,b,12,color,{w:desktop?450:w,align:desktop?'right':'left'});
  });button(a,x,desktop?top+467:779,desktop?400:w,'Troubleshoot a connection',{to:name('Connection help')});
  a=screen('Connection help','Let’s find the cause.','Your game can keep using its normal connection.','Support and recovery','Network');
  [['Another VPN is active','Disconnect the other VPN before starting Flagg.'],['Your connection changed','Recheck after switching Wi-Fi or mobile data.'],['The relay is unavailable','Try direct play, or check another eligible region.'],['Ping didn’t improve','Direct may already be the better measured path.']].forEach(([h,b],i)=>{
   const yy=top+i*122;text(a,x,yy,h,19,c.ink,{weight:700,w:w});text(a,x,yy+38,b,13,c.muted,{w:w});line(a,x,yy+98,x+w,yy+98);
  });
  a=screen('Session report','Your match, in context.','Example report · Comparable measurements only.','Session control','Sessions');
  metric(a,x,top,desktop?492:165,'DIRECT','84 ms','Sample median');metric(a,desktop?x+516:x+177,top,desktop?500:165,'VIA FLAGG','58 ms','Sample median',c.accent);
  chart(a,x,top+124,w,180);
  text(a,x,top+334,game+' · Singapore',24,c.ink,{weight:750,w:w});text(a,x,top+373,'12 min 48 sec optimized · No free time used (paid pass)',12,c.muted,{w:w});text(a,x,top+417,'This result describes this session’s sample. Your next route may differ.',13,c.muted,{w:w});button(a,x,desktop?top+493:779,desktop?400:w,'Back to games',{to:name('Play hub')});
  a=screen('Pass hub','Your pass. Your devices.','One account keeps your access together.','Pass and devices','Account');
  box(a,x,top,desktop?600:w,211,'#222B1C',{stroke:'#546C34'});eyebrow(a,x+20,top+21,'FLAGG / MONTHLY PASS');text(a,x+18,top+55,'18 days left.',43,c.ink,{weight:800,w:w-38});text(a,x+20,top+116,'Active on this account · Example',13,c.muted);text(a,x+20,top+165,'Free balance saved: 60 minutes',12,c.accent);
  const rows=[['Devices','2 of 3 registered','Devices hub'],['Orders & receipts','View your purchase history',account],['Appearance','Make it match your setup','Theme studio'],['Support','Check first, share only what you choose','Support hub']];
  rows.forEach(([h,b,to],i)=>{const yy=desktop?top+i*102:top+237+i*87,xx=desktop?860:x,ww=desktop?384:w;box(a,xx,yy,ww,desktop?87:74,c.panel,{stroke:c.line});text(a,xx+14,yy+12,h,17,c.ink,{weight:650});text(a,xx+14,yy+42,b,11,c.muted,{w:ww-28});hot(a,xx,yy,ww,desktop?87:74,h,name(to));});
  if(desktop)button(a,x,top+248,600,'Manage prepaid access',{kind:'secondary',to:name('Continue on the website')});
  a=screen('Devices hub','Your registered devices.','One optimized session at a time.','Pass and devices','Account');
  [['Windows PC','Last seen today · '+(desktop?'This device':'Not connected')],['Mobile phone','Last seen today · '+(desktop?'Not connected':'This device')]].forEach(([h,b],i)=>{const yy=top+i*126;box(a,x,yy,w,105,c.panel,{stroke:c.line});text(a,x+17,yy+15,h,21,c.ink,{weight:700});text(a,x+17,yy+54,b,12,c.muted);button(a,x+w-107,yy+14,90,'Review',{kind:'ghost',h:34,to:name('Device review')});});
  text(a,x,top+283,'2 of 3 slots used',14,c.muted);text(a,x,top+329,'Removing a device ends its optimized route. It can be registered again later.',13,c.muted,{w:w});
  a=screen('Device review','Remove this device?','Review before changing device access.','Pass and devices','Account');
  box(a,x,top,w,130,c.panel,{stroke:c.line});text(a,x+18,top+20,'Other registered device',23,c.ink,{weight:700,w:w-36});text(a,x+18,top+65,'Removing it signs it out of routing access and ends any active route.',13,c.muted,{w:w-36});button(a,x,top+182,desktop?400:w,'Remove device',{kind:'danger',to:name('Device removed')});button(a,x,top+241,desktop?400:w,'Keep device',{kind:'secondary',to:name('Devices hub')});
  a=screen('Device removed','Device removed.','Your other devices keep their existing access.','Pass and devices','Account');pill(a,x,top,'Device access revoked',{color:c.green,w:226});text(a,x,top+69,'1 of 3 slots used',31,c.ink,{weight:750,w:w});button(a,x,top+153,desktop?400:w,'Back to my account',{to:name('Pass hub')});
  for(const mode of ['Theme studio','Theme studio · Ice','Theme studio · Accessible']){
   a=screen(mode,'Make it your setup.','Preview the look before applying it.','Theme studio','Account');
   const accent=mode.endsWith('Ice')?'#8BDAFF':c.accent;const accessible=mode.endsWith('Accessible');
   eyebrow(a,x,top,'COLOR PRESET',c.muted);
   ['Night Shift','Ice','Ember','Arcade'].forEach((s,i)=>{
    const xx=x+(i%2)*(desktop?258:177),yy=top+30+Math.floor(i/2)*78,ww=desktop?244:165;
    box(a,xx,yy,ww,64,c.panel,{stroke:(s==='Ice'&&mode.endsWith('Ice'))||(s==='Night Shift'&&!mode.endsWith('Ice'))?accent:c.line});box(a,xx+12,yy+14,23,23,[c.accent,'#8BDAFF','#FFAC72','#D0A7FF'][i],{r:5});text(a,xx+46,yy+17,s,13,c.ink,{weight:600});
    hot(a,xx,yy,ww,64,s,s==='Ice'?name('Theme studio · Ice'):s==='Night Shift'?name('Theme studio'):prefix+'Appearance · '+s);
   });
   const fy=top+208;eyebrow(a,x,fy,'CUSTOM ACCENT',c.muted);box(a,x,fy+26,desktop?502:w,44,c.panel,{stroke:c.line});box(a,x+12,fy+37,20,20,accent,{r:4});text(a,x+45,fy+39,accent,13,c.ink,{mono:true});hot(a,x,fy+26,desktop?502:w,44,'Edit custom colors',prefix+'Appearance · Custom');
   const py=desktop?top:top+392,px=desktop?790:x,pw=desktop?454:w;
   box(a,px,py,pw,desktop?341:155,c.raised,{stroke:c.line});eyebrow(a,px+16,py+15,'LIVE PREVIEW',c.muted);text(a,px+16,py+49,game,26,c.ink,{weight:750});text(a,px+16,py+89,'58 ms · Example route',13,accent);box(a,px+pw-122,py+63,105,42,accent);text(a,px+pw-122,py+76,'Play',14,c.dark,{weight:700,w:105,align:'center'});
   if(desktop){gameArt(a,px+16,py+143,pw-32,175,game);}
   button(a,x,fy+91,desktop?502:w,accessible?'Reduced motion · On':'Reduced motion · Off',{kind:'secondary',to:name(accessible?'Theme studio':'Theme studio · Accessible')});
   button(a,x,desktop?top+468:779,desktop?502:w,'Apply appearance',{to:name('Theme applied')});
  }
  a=screen('Theme applied','All yours.','Your appearance preference has been saved.','Theme studio','Account');pill(a,x,top,'Appearance saved',{color:c.green,w:194});text(a,x,top+76,'Your next session, your style.',31,c.ink,{weight:750,w:w});button(a,x,top+175,desktop?400:w,'Back to games',{to:name('Play hub')});
  a=screen('Support hub','A little help, when needed.','Start with a check. Share diagnostics only by choice.','Support and recovery','Account');
  [['Check my connection','Review permission, reachability and eligible relays.','Network check'],['Troubleshoot a session','Find the cause before changing settings.','Connection help'],['Preview diagnostics','See exactly what a support export includes.','Diagnostics preview']].forEach(([h,b,to],i)=>{const yy=top+i*151;box(a,x,yy,w,130,c.panel,{stroke:c.line});text(a,x+17,yy+15,h,23,c.ink,{weight:700,w:w-34});text(a,x+17,yy+57,b,13,c.muted,{w:w-34});hot(a,x,yy,w,130,h,name(to));});
  a=screen('Diagnostics preview','You choose what to share.','Preview only · Nothing has been sent.','Support and recovery','Account');
  [['Included','App version, platform, error code, relay region and aggregate test results.'],['Excluded','Passwords, tokens, private keys, packet contents and your account email.']].forEach(([h,b],i)=>{eyebrow(a,x,top+i*154,h,i?c.muted:c.accent);text(a,x,top+33+i*154,b,15,c.ink,{w:w});});
  button(a,x,top+350,desktop?400:w,'Prepare diagnostic file',{to:name('Diagnostics ready')});button(a,x,top+409,desktop?400:w,'Cancel',{kind:'secondary',to:name('Support hub')});
  a=screen('Diagnostics ready','Your report is ready.','Example export state · Nothing sent automatically.','Support and recovery','Account');box(a,x,top,w,132,c.panel,{stroke:c.line});text(a,x+17,top+20,'flagg-diagnostics.txt',22,c.ink,{weight:700,w:w-34});text(a,x+17,top+65,'Sanitized summary · Review before sharing',13,c.muted,{w:w-34});button(a,x,top+184,desktop?400:w,'Back to support',{to:name('Support hub')});
  if(desktop){
   a=board(name('Compact session'),360,480,section);a.flow='Session control';a.revision='product-ui-4';added.push(a);logo(a,22,23);pill(a,202,23,'Connected',{color:c.green,w:134});gameArt(a,22,82,316,146,game);text(a,22,249,'58 ms',60,c.accent,{weight:800});text(a,22,323,'Singapore · Example RTT',13,c.muted);button(a,22,376,316,'Open full session',{to:name('Live session')});button(a,22,431,316,'Disconnect',{kind:'secondary',h:34,to:name('Session report')});
  }

  const updatedMap=new Map([['Devices hub','Devices hub · Updated'],['Pass hub','Pass hub · Updated']].map(([k,v])=>[name(k),name(v)]));
  for(const [from,to] of updatedMap){
   const src=get(from),clone=board(to,W,H,section);clone.flow='Pass and devices';clone.revision='product-ui-4';clone.items=JSON.parse(JSON.stringify(src.items));added.push(clone);
   clone.items.forEach(n=>{if(n.to&&updatedMap.has(n.to))n.to=updatedMap.get(n.to);if(n.type==='text')n.value=n.value.replace('2 of 3','1 of 3');});
   if(from.endsWith('Devices hub'))clone.items=clone.items.filter(n=>!(n.y>=top+126&&n.y<top+231));
  }
  const removed=get(name('Device removed'));removed.items.find(n=>n.name==='Back to my account').to=name('Pass hub · Updated');
  // Promote expanded surfaces into established navigation without bypassing first-run access gates.
  const original=get(name(pick));const hub=get(name('Play hub'));original.items=JSON.parse(JSON.stringify(hub.items));original.w=hub.w;original.h=hub.h;original.revision='product-ui-4';
  const oldAccount=get(name(account));if(oldAccount)button(oldAccount,desktop?259:24,desktop?588:685,desktop?388:342,'Open account hub',{kind:'secondary',h:44,to:name('Pass hub')});

 }

 // Responsive sales and customer portal extensions.
 for(const mobile of [false,true]){
  const section='Website · '+(mobile?'Phone':'Desktop'),prefix='Website · '+(mobile?'Phone':'Desktop')+' · ';
  const W=mobile?390:1440,x=mobile?24:88,w=W-x*2;
  const home=mobile?'07 Website · Phone · Home':'01 Website · Desktop · Home';
  const plans=mobile?'08 Website · Phone · Pricing':'02 Website · Desktop · Pricing & downloads';
  const signin=mobile?'09 Website · Phone · Google sign-in':'03 Website · Desktop · Google sign-in';
  function web(step,title,desc,h=mobile?1120:1080){
   const a=board(prefix+step,W,h,section);a.flow='Website expansion';a.revision='product-ui-4';added.push(a);
   logo(a,x,24);button(a,mobile?270:1210,19,mobile?96:142,'My account',{kind:'secondary',h:38,to:prefix+'Account sign-in gate'});
   line(a,0,80,W,80);text(a,x,mobile?117:142, mobile&&title==='Welcome back, player.'?'Your account.':mobile&&title==='Play with a clearer path.'?'Game support.':title,mobile?(title.length>18?28:34):59,c.ink,{weight:800,w:w});text(a,x,mobile?174:224,desc,mobile?14:18,c.muted,{w:w});
   line(a,x,h-75,W-x,h-75);text(a,x,h-49,'FLAGG / YOUR NEXT SESSION',10,c.muted,{mono:true});return a;
  }
  let a=web('Supported games','Find your game.','Check platform support before you install.',mobile?1150:1070);
  const games=['VALORANT','Counter-Strike 2','Dota 2','PUBG MOBILE','Free Fire','Mobile Legends'];
  games.forEach((g,i)=>poster(a,x+(i%(mobile?2:3))*(mobile?177:428),(mobile?241:306)+Math.floor(i/(mobile?2:3))*(mobile?220:290),mobile?165:408,mobile?202:268,g,prefix+'Game support details',i<3?'Windows · Supported':'Mobile · Check device support'));
  button(a,x,mobile?934:921,mobile?w:408,'Compare prepaid passes',{to:plans});
  a=web('Game support details','Play with a clearer path.','Compatibility is checked per game and platform.',mobile?1140:1080);
  gameArt(a,x,mobile?255:311,mobile?w:720,mobile?195:294,'PUBG MOBILE');
  const dx=mobile?x:850,dy=mobile?488:311,dw=mobile?w:502;
  [['Android','Selected-package routing after VPN permission.'],['iOS','Approved destination routes; some profiles unavailable.'],['Windows','Supported PC games use approved process profiles.']].forEach(([h,b],i)=>{text(a,dx,dy+i*124,h,21,c.ink,{weight:700});text(a,dx,dy+36+i*124,b,14,c.muted,{w:dw});line(a,dx,dy+99+i*124,dx+dw,dy+99+i*124);});
  button(a,x,mobile?928:746,mobile?w:720,'See passes & downloads',{to:plans});text(a,x,mobile?991:815,'A better route depends on your game, ISP and network conditions.',12,c.muted,{w:mobile?w:720});
  const supportBase=a;
  games.forEach((g,i)=>{
   const detail=board(prefix+'Game support details · '+g,W,supportBase.h,section);detail.flow='Website expansion';detail.revision='product-ui-4';detail.items=JSON.parse(JSON.stringify(supportBase.items));added.push(detail);
   const artIndex=detail.items.findIndex(n=>n.name==='PUBG MOBILE artwork');
   const layer={items:[]};gameArt(layer,x,mobile?255:311,mobile?w:720,mobile?195:294,g);
   if(artIndex>=0)detail.items.splice(artIndex,layer.items.length,...layer.items);
   detail.items.filter(n=>n.type==='text').forEach(n=>{
    if(n.value==='Game support.'||n.value==='Play with a clearer path.')n.value=g;
    if(i<3&&n.value==='Selected-package routing after VPN permission.')n.value='This PC title is unavailable on Android.';
    if(i<3&&n.value==='Approved destination routes; some profiles unavailable.')n.value='This PC title is unavailable on iOS.';
    if(i>=3&&n.value==='Supported PC games use approved process profiles.')n.value='This mobile title is not a Windows profile.';
   });
   const gallery=get(prefix+'Supported games');const card=gallery.items.find(n=>n.role==='Navigation'&&n.name===g);card.to=detail.name;
  });

  a=web('Customer portal','Welcome back, player.','Example signed-in account · Your access in one place.',mobile?1190:1030);
  box(a,x,mobile?249:313,mobile?w:742,211,'#222B1C',{stroke:'#546C34'});eyebrow(a,x+20,mobile?271:335,'MONTHLY PASS / ACTIVE');text(a,x+18,mobile?306:369,'18 days remaining',mobile?37:49,c.ink,{weight:800,w:mobile?w-36:690});text(a,x+20,mobile?381:449,'Free hour saved · 60 minutes',13,c.accent);
  const yy=mobile?487:557;
  [['My devices','2 of 3 registered','Portal devices'],['Receipts','Payment and pass history','Portal receipts'],['Game support','Check your platform and game','Supported games']].forEach(([h,b,to],i)=>{const xx=mobile?x:x+i*428,y=mobile?yy+i*134:yy,ww=mobile?w:408;box(a,xx,y,ww,114,c.panel,{stroke:c.line});text(a,xx+18,y+17,h,24,c.ink,{weight:700});text(a,xx+18,y+60,b,13,c.muted);hot(a,xx,y,ww,114,h,prefix+to);});
  button(a,x,mobile?937:738,mobile?w:408,'Compare passes',{kind:'secondary',to:plans});button(a,mobile?x:516,mobile?995:738,mobile?w:408,'Sign in as another account',{kind:'ghost',to:signin});
  a=web('Portal devices','Your setup, together.','Registered access across your PC and phone.',mobile?970:1030);
  [['Windows PC','Last used today · Not connected'],['iPhone','Last used today · Example device']].forEach(([h,b],i)=>{const yy=(mobile?259:322)+i*132;box(a,x,yy,w,109,c.panel,{stroke:c.line});text(a,x+18,yy+18,h,24,c.ink,{weight:700});text(a,x+18,yy+63,b,13,c.muted);});
  text(a,x,mobile?564:633,'2 of 3 device slots used. One optimized session at a time.',14,c.muted,{w:w});button(a,x,mobile?725:752,mobile?w:408,'Back to my account',{to:prefix+'Customer portal'});
  a=web('Portal receipts','Every pass, accounted for.','Example receipt · Verified payments only.',mobile?1040:1060);
  box(a,x,mobile?255:320,w,mobile?289:235,c.panel,{stroke:c.line});eyebrow(a,x+20,mobile?276:344,'PAYMENT VERIFIED');text(a,x+18,mobile?315:385,'Monthly pass',32,c.ink,{weight:750});text(a,x+18,mobile?365:438,'NPR 299 · 30 days · One-time payment',15,c.muted,{w:w-36});text(a,x+18,mobile?415:478,'Khalti · Example order FG-2026-0142',13,c.muted,{w:w-36});
  button(a,x,mobile?599:615,mobile?w:408,'Back to my account',{to:prefix+'Customer portal'});text(a,x,mobile?677:704,'Pending wallet returns do not unlock a pass. We verify payment with the provider first.',14,c.muted,{w:mobile?w:810});
  // Wire new pages into both existing sales home layouts.
  const old=get(home);if(mobile)button(old,20,874,350,'Browse supported games',{kind:'secondary',h:43,to:prefix+'Supported games'});
 }
 // Put the new component vocabulary on the system page for handoff.
 let a=board('Expanded product components',1360,900,'Design system');a.flow='Foundations';a.revision='product-ui-4';logo(a,48,34);text(a,48,111,'A complete play experience.',54,c.ink,{weight:800});text(a,48,186,'Discovery · Route control · Account access · Personalization · Recovery',17,c.muted);
 metric(a,48,252,292,'MEASURED RTT','58 ms','Example · Relay path',c.accent);metric(a,356,252,292,'DIRECT RTT','84 ms','Example · Same test');metric(a,664,252,292,'FREE BALANCE','59m','Account-wide · One allowance');
 chart(a,48,391,600,225);tile(a,686,391,620,92,'VALORANT','Singapore · Selected game',{selected:true});pill(a,686,507,'Direct is best',{w:157});pill(a,864,507,'Needs attention',{w:157,color:c.amber});pill(a,1041,507,'Connected',{w:157,color:c.green});
 ['Night Shift','Ice','Ember','Arcade'].forEach((s,i)=>{box(a,48+i*322,671,306,120,c.panel,{stroke:c.line});box(a,65+i*322,689,40,30,[c.accent,'#8BDAFF','#FFAC72','#D0A7FF'][i]);text(a,65+i*322,744,s,19,c.ink,{weight:650});});
 return added;
}

// Canonical cross-surface semantics, executed after layout construction.
function reconcileDesign(d) {
 const {c,board,button,gameArt}=d;
 const get=n=>d.boards.find(b=>b.name===n);
 const walk=(items,fn)=>items.forEach(i=>{fn(i);if(i.items)walk(i.items,fn);});
 function rename(i,value,to){i.name=value;const t=i.items?.find(n=>n.type==='text');if(t)t.value=value;if(to)i.to=to;}
 for(const b of d.boards){
  b.revision='contract-'+productContract.version+'-2026-11-29';
  if(b.auto&&/Measuring|Comparing paths|Free measuring/i.test(b.name))b.auto.ms=Math.max(5000,b.auto.ms);
  walk(b.items,i=>{
   if(i.value)i.value=i.value.replaceAll('NPR 399','NPR 299').replaceAll('6 months','180 days').replaceAll('6-month','180-day').replaceAll('6 MONTHS','180 DAYS').replaceAll('1 month','30 days').replaceAll('Ice','Midnight').replaceAll('93 ms','84 ms').replaceAll('−35 ms','−26 ms').replaceAll('nisha@example.com','player@example.com').replaceAll('Nisha','Player').replaceAll('History','Sessions');
   for(const k of ['fill','stroke','color'])if(i[k]==='#8BDAFF')i[k]='#87D8FF';
   if(i.name?.includes('Ice'))i.name=i.name.replaceAll('Ice','Midnight');
  });
  if(b.section.startsWith('Mobile')&&/Get a pass|Store confirmation|Store purchase|Purchase pending|Restore purchases/.test(b.name))walk(b.items,i=>{
   if(i.value)i.value=i.value.replace(/30-day pass/g,'Store pass').replace(/30 DAYS OF ACCESS/g,'STORE-DEFINED ACCESS').replace(/30 days/g,'the store period');
  });
  if(b.name==='07 Website · Phone · Home'){
   const browse=b.items.find(i=>i.name==='Browse supported games');if(browse){browse.x=20;browse.y=889;browse.h=43;for(const n of browse.items){if(n.type==='box')n.h=43;}}
   // Preserve the full game demo and account action; move the footer beneath both actions.
   b.h=1040;for(const i of b.items){if((i.type==='text'||i.type==='brand')&&i.y>900)i.y+=76;if(i.type==='box'&&i.y>900)i.y+=76;if(i.type==='poly'&&Math.min(...i.points.map(p=>p[1]))>=891)i.points=i.points.map(([x,y])=>[x,y+76]);}
  }
  // A link hotspot must not compete with another action under the same pixels.
  b.items=b.items.filter(i=>i.name!=='Open account hub'&&i.name!=='Open live session');
  if(/Optimized(?: ·|$)/.test(b.name)&&b.section.startsWith('Mobile')){
   walk(b.items,i=>{if(i.value==='Connected')i.value='Route ready';if(i.value==='Flagg relay · Connected')i.value='Measured relay · Not connected';});
   for(const i of b.items){if(i.name==='Disconnect')rename(i,'Back to games',b.name.split(' · ')[0]+' · Pick a game');}
  }
 }
 for(const [section,prefix,desktop] of [['Desktop · Windows','Desktop / ',true],['Mobile · iOS','iOS · ',false],['Mobile · Android','Android · ',false]]){
  const label=s=>prefix+s,defaultGame=desktop?'VALORANT':'PUBG MOBILE';
  const games=desktop?['VALORANT','Counter-Strike 2','Dota 2']:['PUBG MOBILE','Free Fire','Mobile Legends','Call of Duty: Mobile'];
  const baseSteps=['Play hub','Game detail','Choose region','India unavailable','Routing scope','Live session','Route details','Session report','Compact session'];
  // Same selected game survives start, details, disconnect and report transitions.
  for(const game of games){
   const suffix=game===defaultGame?'':' · '+game;
   const mapping=new Map(baseSteps.filter(s=>get(label(s))).map(s=>[label(s),label(s)+suffix]));
   if(suffix)for(const [from,to] of mapping){const src=get(from);const b=board(to,src.w,src.h,section);Object.assign(b,JSON.parse(JSON.stringify(src)),{name:to});b.flow='Game context · '+game;walk(b.items,i=>{if(i.value)i.value=i.value.replaceAll(defaultGame,game);if(i.to&&mapping.has(i.to))i.to=mapping.get(i.to);});}

   if(suffix)for(const [from,to] of mapping){
    const clone=get(to),base=get(from);
    if(from===label('Play hub'))clone.items=JSON.parse(JSON.stringify(base.items)).map(i=>{
     if(i.type==='text'&&i.value===defaultGame&&i.y<(desktop?475:453))i.value=game;
     if(i.to&&mapping.has(i.to)&&!(i.y>=(desktop?475:453)&&i.y<(desktop?700:736)))i.to=mapping.get(i.to);
     if(i.name==='Optimize & play')i.to=label(desktop?'Windows setup':'Connection permission')+suffix;
     return i;
    });
    function art(container){
     for(let j=container.items.length-1;j>=0;j--){const i=container.items[j];
      if(i.items)art(i);
      if(i.name===defaultGame+' artwork'&&(from!==label('Play hub')||i.y<(desktop?475:453))){
       const layer={items:[]};gameArt(layer,i.x,i.y,i.w,i.h,game);container.items.splice(j,layer.items.length,...layer.items);
      }
     }
    }art(clone);
   }
   const readyName=desktop?'Optimized and ready':'Optimized';const ready=get(label(readyName)+suffix);
   if(ready){const primary=ready.items.find(i=>i.role==='Button'&&(i.name==='Open game'||i.name.startsWith('Play ')));if(primary)rename(primary,'Optimize & play',mapping.get(label('Live session')));}
   const detail=get(mapping.get(label('Game detail')));
   if(detail){walk(detail.items,i=>{if(i.value==='SERVER REGION')i.value='RELAY PREFERENCE';if(i.value==='Singapore'&&i.size===29)i.value='Automatic';if(i.name==='Optimize & play')i.to=label(desktop?'Windows setup':'Connection permission')+suffix;});}
   const chooser=get(mapping.get(label('Choose region')));
   if(chooser)walk(chooser.items,i=>{if(i.name==='Singapore')i.to=label('Game detail · Singapore')+suffix;});
   const selected=board(label('Game detail · Singapore')+suffix,detail.w,detail.h,section);Object.assign(selected,JSON.parse(JSON.stringify(detail)),{name:selected.name});walk(selected.items,i=>{if(i.value==='Automatic')i.value='Singapore';if(i.value==='Automatic · Change region')i.value='Singapore · Change relay';});
   // Old selected-game entry points use the same layout as the expanded default.
   if(suffix){const old=get(label(desktop?'Game picker':'Pick a game')+suffix);if(old){const src=get(mapping.get(label('Play hub')));Object.assign(old,JSON.parse(JSON.stringify(src)),{name:old.name});}}
   const playing=get(label('Playing')+suffix);if(playing){const view=playing.items.find(i=>i.name==='View route details');if(view)view.to=mapping.get(label('Route details'));}
  }
  // Account navigation preserves sign out; pass management has one clear destination.
  const acct=get(label(desktop?'Account and settings':'Account'));
  if(acct)for(const i of acct.items)if(i.name==='Manage pass')i.to=label('Pass hub');
  const direct=get(label('Free direct route'));if(direct){const done=direct.items.find(i=>i.name==='Done');if(done)done.to=label('Free game picker');}
  // Warning disconnect cannot refill a depleted allowance with the 59-minute fixture.
  const low=get(label('Free time almost used'));
  const pause=get(label('Free time paused'));
  const lowPause=board(label('Free time paused · 5 minutes'),pause.w,pause.h,section);Object.assign(lowPause,JSON.parse(JSON.stringify(pause)),{name:lowPause.name});walk(lowPause.items,i=>{if(i.value)i.value=i.value.replaceAll('59 minutes','5 minutes');if(i.to===label('Free game picker · Resumed balance'))i.to=label('Free game picker · 5 minutes');});
  const picker=get(label('Free game picker · Resumed balance'));
  const lowPicker=board(label('Free game picker · 5 minutes'),picker.w,picker.h,section);Object.assign(lowPicker,JSON.parse(JSON.stringify(picker)),{name:lowPicker.name});walk(lowPicker.items,i=>{if(i.value)i.value=i.value.replaceAll('59 min','5 min').replaceAll('59m','5m');});
  const freeFamily=d.boards.filter(b=>b.section===section&&(/Free (permission|measuring|ready|playing) · /.test(b.name)||b.name===label('Free direct route')));
  const lowMap=new Map(freeFamily.map(b=>[b.name,b.name+' · Low balance']));
  for(const src of freeFamily){const clone=board(lowMap.get(src.name),src.w,src.h,section);Object.assign(clone,JSON.parse(JSON.stringify(src)),{name:clone.name});walk(clone.items,i=>{if(i.to&&lowMap.has(i.to))i.to=lowMap.get(i.to);if(i.to===label('Free time paused'))i.to=label('Free time paused · 5 minutes');if(i.to===label('Free game picker'))i.to=lowPicker.name;if(i.value)i.value=i.value.replaceAll('59m','5m');});if(clone.auto&&lowMap.has(clone.auto.to))clone.auto.to=lowMap.get(clone.auto.to);}
  walk(lowPicker.items,i=>{if(i.to&&lowMap.has(i.to))i.to=lowMap.get(i.to);});
  if(low)for(const i of low.items)if(i.name==='Disconnect')i.to=lowPause.name;
  // Theme names and applied return state agree in native design examples.
  const ice=get(label('Theme studio · Ice'));
  if(ice){ice.name=label('Theme studio · Midnight');for(const b of d.boards.filter(b=>b.section===section))walk(b.items,i=>{if(i.to===label('Theme studio · Ice'))i.to=ice.name;});
   const hub=get(label('Play hub'));const themed=board(label('Play hub · Midnight'),hub.w,hub.h,section);Object.assign(themed,JSON.parse(JSON.stringify(hub)),{name:themed.name});
   walk(themed.items,i=>{for(const k of ['fill','stroke','color'])if(i[k]===c.accent)i[k]='#87D8FF';});themed.bg='#0E1724';
   const saved=get(label('Theme applied'));const savedMid=board(label('Theme applied · Midnight'),saved.w,saved.h,section);Object.assign(savedMid,JSON.parse(JSON.stringify(saved)),{name:savedMid.name});walk(savedMid.items,i=>{if(i.to===hub.name)i.to=themed.name;});for(const i of ice.items)if(i.name==='Apply appearance')i.to=savedMid.name;
  }
 }
 // Relabel durations in action names without changing stable frame IDs.
 for(const b of d.boards)walk(b.items,i=>{if(i.role==='Button'&&i.name?.includes('Choose '))i.name=i.name.replace('1 month','30 days').replace('6 months','180 days');});
 // Update visible copy after cloning states so frame keys and prototype destinations stay stable.
 const copy = new Map([
  ["Flagg tests available routes before you play.", "Flagg looks for a faster path before you queue."],
  ["Flagg checks your route and uses the connection that performs best.", "Flagg looks for a faster way to your game server."],
  ["Choose a game to compare available routes.", "Pick a game and let Flagg check your connection."],
  ["Choose a game to check its route.", "Find your game and get ready to play."],
  ["Keep Flagg open for the connection check.", "Keep Flagg open during the check."],
  ["Testing your route", "Checking your connection"],
  ["Checking routes", "Checking connection"],
  ["Direct is best", "Connection checked"],
  ["Direct best", "Connection checked"],
  ["Direct route best", "Connection checked"],
  ["Your usual connection measured better in this check.", "Your connection is already the better option. Keep your free minutes for another match."],
  ["Direct connection selected", "Free minutes saved"],
  ["Your device can keep using its direct connection.", "You can still play over your usual connection."],
  ["Play directly", "Continue to game"],
  ["See direct-route outcome", "See another check result"],
  ["Route ready", "Flagg is ready"],
  ["Flagg relay · Connection active", "Playing with Flagg"],
  ["Route active", "Playing with Flagg"],
  ["Connection is active", "Playing with Flagg"],
  ["Return here to review the route or disconnect.", "View details or disconnect here."],
  ["Route comparison", "Connection results"],
  ["ROUTE COMPARISON", "CONNECTION RESULTS"],
  ["Free tier", "Free hour"],
  ["Start with 1 hour free", "Your first hour is free"],
  ["The optimized route is active. Your free balance is shared by all devices on this account.", "Flagg is carrying your game traffic. Your free time follows your account."],
  ["Your free hour is used", "You’ve used your free hour"],
  ["Buy a pass to use optimized routes again on devices signed in to this Flagg account.", "Ready for another match? Get a prepaid pass to keep playing with Flagg."],
  ["Use Flagg on a supported device to spend your 60 free minutes. You can also buy a pass on this website.", "Play your first hour with Flagg free on a supported device. Get a pass when you want more time."],
  ["Choose a pass for your Flagg account.", "Pick how long you want to play with Flagg."],
  ["Find a lower-ping\nroute.", "the fight."],
  ["Pick your game.", "Stay in"],
  ["GAME ROUTE OPTIMIZATION", "YOUR FIRST HOUR IS FREE"],
  ["Flagg checks your connection for a faster route to supported games.", "Flagg looks for faster paths to your game server."],
  ["See plans & downloads", "See app availability"],
  ["ROUTE DEMO", "HOW FLAGG HELPS"],
  ["Results vary by game and network.", "Example only. Results vary."],
  ["Flagg Plus", "Monthly pass"],
  ["Comparison", "Results"],
 ]);
 for (const board of d.boards) walk(board.items, item => {
  if (item.type !== 'text') return;
  if (board.section.startsWith('Mobile') && /Home/.test(board.name)) {
   if (item.value === 'Direct connection') item.value = 'No active session';
   if (item.value === 'Network performance') item.value = 'Connection history';
   if (item.value === 'Plan tiers') item.value = 'See passes';
   item.value = item.value.replace(/^Latest paired check · /, 'Connection check · ');
  }
  if (item.value === 'Optimize & play') {
   item.value = /Optimized|Ready/.test(board.name) ? 'Turn on Flagg' : 'Check connection';
  }
  if (copy.has(item.value)) item.value = copy.get(item.value);
 });

}

const canvasPages = [
  { key: 'Mobile · Android', title: '01 · Android app', entry: 'Android · First launch', detail: 'Game picker, Android connection permission, sessions, account and Play Billing.' },
  { key: 'Mobile · iOS', title: '02 · iOS app', entry: 'iOS · First launch', detail: 'Game picker, iOS connection permission, sessions, account and App Store purchases.' },
  { key: 'Desktop · Windows', title: '03 · Windows app', entry: 'Desktop / First launch', detail: 'Game library, Windows service setup, route results, activity and settings.' },
  { key: 'Website · Desktop', title: '04 · Website / desktop', entry: '01 Website · Desktop · Home', detail: 'Sales page, pricing, Google sign-in, wallet checkout and account.' },
  { key: 'Website · Phone', title: '05 · Website / phone', entry: '07 Website · Phone · Home', detail: 'Phone layouts for the sales page, wallet checkout and customer account.' },
  { key: 'Design system', title: '06 · Design system', entry: 'Foundations and components', detail: 'Night Shift palette, typography, action styles, route states and game tiles.' },
];

const flowOrder = ['Website expansion', 'Game discovery', 'Session control', 'Network diagnostics', 'Pass and devices', 'Theme studio', 'Support and recovery', 'First run and access', 'Free hour and paywall', 'Sign-in', 'Sign-in recovery', 'Access recovery', 'Native purchases', 'Web purchase handoff', 'Play a game', 'Recovery', 'Sessions and activity', 'Account and settings', 'Sales and pricing', 'Checkout · Weekly', 'Checkout · Six months', 'eSewa checkout', 'Khalti checkout', 'Payment recovery', 'Appearance', 'Foundations'];
const gameVariants = ['Free Fire', 'Mobile Legends', 'Call of Duty: Mobile', 'Counter-Strike 2', 'Dota 2'];

function canvasGroup(board) {
  const title = board.name;
  if (board.flow) return board.flow;
  if (board.section === 'Design system') return 'Foundations';
  if (title.includes(' · Appearance · ')) return 'Appearance';
  if (/sign.in/i.test(title)) return 'Sign-in';
  if (board.section.startsWith('Website')) {
    if (/Canceled|Expired|Refund|payment help/i.test(title)) return 'Payment recovery';
    if (/Checkout|Checking payment|Confirmed payment|Wallet handoff/i.test(title)) {
      return title.endsWith(' · Khalti') ? 'Khalti checkout' : 'eSewa checkout';
    }
    if (/Account|Device|Receipts|Order|Preferences/i.test(title)) return 'Account and settings';
    return 'Sales and pricing';
  }
  const variant = gameVariants.find((game) => title.endsWith(' · ' + game));
  if (variant) return variant;
  if (/permission declined|direct route best|direct is best|Reconnect|Offline|Unsupported|No result/i.test(title)) return 'Recovery';
  if (/history|Activity|Session detail/i.test(title)) return 'Sessions and activity';
  if (/Account|Settings|Help|Diagnostics/i.test(title)) return 'Account and settings';
  if (/pass|Store confirmation|Purchase|Restore|Billing/i.test(title)) return 'Native purchases';
  return 'Play a game';
}

function organizeGroups(boards) {
  const groups = new Map();
  for (const board of boards) {
    const name = canvasGroup(board);
    if (!groups.has(name)) groups.set(name, []);
    groups.get(name).push(board);
  }
  return [...new Set([...flowOrder, ...gameVariants, ...groups.keys()])].filter((name) => groups.has(name)).map((name) => [name, groups.get(name).sort((a, b) => (a.flowRank ?? 10) - (b.flowRank ?? 10))]);
}

const flaggBrandLayer = 'Flagg logo';
const flaggBrandVersion = 'fast-route-v1';

function makeFlaggLogo(options) {
  const logo = figma.createNodeFromSvg(flaggLogoSvg(options));
  logo.name = flaggBrandLayer;
  logo.setPluginData('flaggBrand', flaggBrandVersion);
  return logo;
}

function replaceLegacyFlaggLogos(page) {
  const logos = page.findAllWithCriteria({ types: ['RECTANGLE'] }).filter((node) =>
    node.name === 'Flagg mark' && Math.abs(node.width - node.height) < .1,
  );
  let replaced = 0;
  for (const mark of logos) {
    const parent = mark.parent;
    if (!parent || parent.type === 'PAGE') continue;
    let ancestor = parent;
    while (ancestor && ancestor.type !== 'INSTANCE') ancestor = ancestor.parent;
    if (ancestor) continue;
    const { x, y, visible, locked } = mark;
    const siblings = parent.children;
    const index = siblings.indexOf(mark);
    const stroke = siblings[index + 1];
    const word = siblings[index + 2];
    const expectedStroke = stroke?.type === 'VECTOR' && stroke.name === 'Stroke' &&
      Math.abs(stroke.x - mark.x - mark.width * 10 / 30) < .75 &&
      Math.abs(stroke.y - mark.y - mark.height * 8 / 30) < .75;
    if (!expectedStroke) continue;
    const expectedWord = word?.type === 'TEXT' && word.characters === 'FLAGG' &&
      Math.abs(word.x - mark.x - mark.width * 39 / 30) < .75 &&
      Math.abs(word.y - mark.y - mark.height * 4 / 30) < .75;
    const options = { size: mark.height, kind: expectedWord ? 'lockup' : 'mark' };
    const logo = makeFlaggLogo(options);
    parent.insertChild(index, logo);
    if ('layoutPositioning' in mark) logo.layoutPositioning = mark.layoutPositioning;
    logo.x = x;
    logo.y = y;
    logo.visible = visible;
    logo.locked = locked;
    mark.remove();
    stroke.remove();
    if (expectedWord) word.remove();
    replaced++;
  }
  return replaced;
}

function addFlaggBrandComponents(page) {
  const sectionName = 'Flagg · Logo components';
  const section = page.children.find((node) => node.type === 'SECTION' && node.name === sectionName) ||
    figma.createSection();
  const existing = page.children.filter((node) => node !== section && 'x' in node);
  if (section.name !== sectionName) {
    section.name = sectionName;
    page.appendChild(section);
    section.x = Math.max(0, ...existing.map((node) => node.x + node.width)) + 96;
    section.y = 0;
  }
  section.resizeWithoutConstraints(1160, 450);
  const samples = [
    ['Lockup on dark', { variant: 'dark' }, 40, 60, '#101113'],
    ['Lockup on light', { variant: 'light' }, 330, 60, '#EEF0F3'],
    ['Lockup white', { variant: 'white' }, 620, 60, '#101113'],
    ['Lockup black', { variant: 'black' }, 910, 60, '#EEF0F3'],
    ['App icon', { kind: 'mark', square: true }, 40, 258, '#101113'],
    ['Mark', { kind: 'mark' }, 330, 258, '#101113'],
    ['Mark white', { kind: 'mark', variant: 'white' }, 620, 258, '#101113'],
    ['Mark black', { kind: 'mark', variant: 'black' }, 910, 258, '#EEF0F3'],
  ];
  for (const [name, options, x, y, backdrop] of samples) {
    const componentName = 'Flagg / ' + name;
    if (section.children.some((node) => node.type === 'COMPONENT' && node.name === componentName)) continue;
    const background = figma.createRectangle();
    section.appendChild(background);
    background.name = name + ' backdrop';
    background.resize(name.startsWith('Lockup') ? 246 : 96, 88);
    background.x = x - 8;
    background.y = y - 12;
    background.fills = fillPaint(backdrop);
    const logo = makeFlaggLogo({ size: 64, ...options });
    const component = figma.createComponent();
    section.appendChild(component);
    component.name = componentName;
    component.resize(logo.width, logo.height);
    component.fills = [];
    component.x = x;
    component.y = y;
    component.appendChild(logo);
    logo.x = 0;
    logo.y = 0;
  }
  return section;
}

async function updateFlaggLogosOnly() {
  figma.skipInvisibleInstanceChildren = true;
  let replaced = 0;
  let flaggedFile = false;
  const currentPage = figma.currentPage;
  for (const page of figma.root.children) {
    await page.loadAsync();
    flaggedFile ||= canvasPages.some(({ title, key }) => page.name === title || page.name === 'Flagg · ' + key);
    replaced += replaceLegacyFlaggLogos(page);
  }
  if (!replaced && !flaggedFile) {
    figma.closePlugin('Open the Flagg product design file to replace its logos.');
    return;
  }
  const designPage = figma.root.children.find((page) => ['06 · Design system', 'Flagg · Design system'].includes(page.name)) || currentPage;
  await figma.setCurrentPageAsync(designPage);
  const section = addFlaggBrandComponents(designPage);
  figma.viewport.scrollAndZoomIntoView([section]);
  figma.closePlugin(`${replaced} legacy Flagg logos replaced. Logo components are ready in the Assets panel.`);
}

const fillPaint = (hex) => {
  if (!hex || hex === 'none' || hex === 'transparent') return [];
  const value = hex.slice(1);
  const color = Object.fromEntries(['r', 'g', 'b'].map((channel, i) => [channel, parseInt(value.slice(i * 2, i * 2 + 2), 16) / 255]));
  return [{ type: 'SOLID', color, opacity: value.length === 8 ? parseInt(value.slice(6), 16) / 255 : 1 }];
};

function place(parent, node, x, y) {
  parent.appendChild(node);
  node.x = x;
  node.y = y;
  return node;
}

async function fontCatalog() {
  const fonts = (await figma.listAvailableFontsAsync()).map((font) => font.fontName);
  const lookup = new Map();
  const available = (family, style) => fonts.find((font) => font.family === family && font.style.toLowerCase().replace(/[^a-z]/g, '') === style);
  const defaultFont = available('Inter', 'regular') || fonts.find((font) => font.style === 'Regular');
  if (!defaultFont) throw new Error('A regular font is required to build the design.');
  for (const family of ['Inter', 'IBM Plex Mono', 'Barlow Condensed']) {
    for (const style of ['regular', 'medium', 'semibold', 'bold', 'extrabold']) {
      lookup.set(family + style, available(family, style) || available(family, 'regular') || defaultFont);
    }
  }
  await Promise.all([...new Set(lookup.values())].map((font) => figma.loadFontAsync(font)));
  return (weight, mono = false, display = false) => {
    const style = weight >= 780 ? 'extrabold' : weight >= 700 ? 'bold' : weight >= 600 ? 'semibold' : weight >= 500 ? 'medium' : 'regular';
    return lookup.get((mono ? 'IBM Plex Mono' : display ? 'Barlow Condensed' : 'Inter') + style);
  };
}

function insertItem(item, parent, getFont, links, section) {
  if (item.type === 'brand') return place(parent, makeFlaggLogo(item), item.x, item.y);
  if (item.type === 'box') {
    const node = place(parent, figma.createRectangle(), item.x, item.y);
    node.name = item.name || 'Surface';
    node.resize(item.w, item.h);
    node.fills = fillPaint(item.fill);
    node.cornerRadius = Math.min(item.r, item.w / 2, item.h / 2);
    if (item.stroke) {
      node.strokes = fillPaint(item.stroke);
      node.strokeAlign = 'INSIDE';
    }
    return node;
  }
  if (item.type === 'text') {
    const node = place(parent, figma.createText(), item.x, item.y);
    node.fontName = getFont(item.weight, item.mono, item.display);
    node.fontSize = item.size;
    node.lineHeight = { unit: 'PERCENT', value: 124 };
    node.fills = fillPaint(item.fill);
    node.characters = item.value;
    if (item.destination) node.setRangeHyperlink(0, node.characters.length, { type: 'NODE', value: item.destination });
    node.textAutoResize = 'WIDTH_AND_HEIGHT';
    if (item.w) {
      node.textAutoResize = 'HEIGHT';
      node.resize(item.w, node.height);
      node.textAlignHorizontal = item.align.toUpperCase();
    }
    return node;
  }
  if (item.type === 'poly') {
    const x = Math.min(...item.points.map((point) => point[0]));
    const y = Math.min(...item.points.map((point) => point[1]));
    const points = item.points.map(([px, py]) => `${px - x} ${py - y}`);
    const node = figma.createVector();
    node.name = 'Stroke';
    node.vectorPaths = [{ windingRule: 'NONZERO', data: `M ${points.join(' L ')}${item.closed ? ' Z' : ''}` }];
    node.fills = fillPaint(item.fill);
    node.strokes = fillPaint(item.color);
    if (item.width) node.strokeWeight = item.width;
    node.strokeCap = 'ROUND';
    node.strokeJoin = 'ROUND';
    return place(parent, node, x, y);
  }
  const node = place(parent, figma.createFrame(), item.x, item.y);
  node.name = `${item.role} · ${item.name}`;
  node.resize(item.w, item.h);
  node.fills = item.items.length === 0 ? fillPaint('#00000000') : [];
  node.clipsContent = false;
  item.items.forEach((child) => insertItem(child, node, getFont, links, section));
  if (item.to) links.push({ node, to: item.to, section });
  return node;
}

function addLocalStyles(getFont) {
  const names = { bg: 'Canvas', panel: 'Surface', raised: 'Raised surface', ink: 'Text', muted: 'Secondary text', accent: 'Action', line: 'Border', green: 'Success', soft: 'Selected', dark: 'Deep canvas', amber: 'Pending', red: 'Error' };
  for (const [name, value] of Object.entries(colors)) {
    const style = figma.createPaintStyle();
    style.name = 'Flagg/Color/' + names[name];
    style.paints = fillPaint(value);
  }
  for (const [name, size, weight, mono] of [['Display', 48, 750], ['Title', 32, 700], ['Body', 16, 400], ['Label', 11, 600, true], ['Metric', 18, 600, true]]) {
    const style = figma.createTextStyle();
    style.name = 'Flagg/Type/' + name;
    style.fontName = getFont(weight, mono);
    style.fontSize = size;
    style.lineHeight = { unit: 'PERCENT', value: 124 };
  }
}

function addCanvasComponents(page, getFont, y) {
  const title = 'Reusable components';
  let section = page.children.find((child) => child.type === 'SECTION' && child.name === title);
  if (section) return;
  section = place(page, figma.createSection(), 0, y);
  section.name = title;
  section.fills = fillPaint('#232427');
  section.resizeWithoutConstraints(1440, 420);
  const d = makeDesign();
  const examples = { items: [] };
  d.text(examples, 44, 38, 'Reusable components', 36, colors.ink, { weight: 780 });
  d.text(examples, 44, 97, 'Use the Assets panel to insert these components into a frame.', 16, colors.muted);
  d.button(examples, 48, 171, 250, 'Play');
  d.button(examples, 48, 237, 250, 'View route details', { kind: 'secondary' });
  d.button(examples, 48, 303, 250, 'Finish setup', { kind: 'disabled' });
  d.tile(examples, 380, 171, 412, 78, 'VALORANT', 'Singapore · Windows', { selected: true });
  d.tile(examples, 380, 273, 412, 78, 'Counter-Strike 2', 'Mumbai · Windows');
  const names = ['Button / Primary', 'Button / Secondary', 'Button / Disabled', 'Game tile / Selected', 'Game tile / Default'];
  let sample = 0;
  for (const item of examples.items) {
    if (item.type !== 'unit') {
      insertItem(item, section, getFont, [], 'Design system');
      continue;
    }
    const component = place(section, figma.createComponent(), item.x, item.y);
    component.name = names[sample++];
    component.resize(item.w, item.h);
    component.fills = [];
    item.items.forEach((child) => insertItem(child, component, getFont, [], 'Design system'));
  }
  [
    ['Status / Ready', 'Ready', '#1B3328', colors.green],
    ['Status / Checking', 'Checking', '#30281C', colors.amber],
    ['Status / Direct', 'Direct route', '#313322', colors.accent],
  ].forEach(([name, text, fill, color], i) => {
    const component = place(section, figma.createComponent(), 886, 184 + 61 * i);
    component.name = name;
    component.resize(140, 26);
    component.fills = [];
    const sample = { items: [] };
    d.pill(sample, 0, 0, text, { w: 140, fill, color });
    sample.items.forEach((child) => insertItem(child, component, getFont, [], 'Design system'));
  });
}

async function createFlaggDesign() {
  const existing = new Map(figma.root.children.map((page) => [page.name, page]));
  const windows = existing.get('03 · Windows app');
  if (windows) {
    await windows.loadAsync();
    const sections = new Set(windows.children.filter((node) => node.type === 'SECTION').map((node) => node.name));
    if (sections.has('Windows components') && sections.has('01 · Entry and Home')) {
      figma.closePlugin('This file contains the current Windows design. Import these reference layouts into a separate Design file.');
      return;
    }
  }
  const boards = getDesignBoards();
  const getFont = await fontCatalog();
  const pages = new Map();
  const frames = new Map();
  const links = [];
  const oldBlank = existing.get('Page 1');
  if (oldBlank) await oldBlank.loadAsync();
  const reusableBlank = oldBlank?.children.length === 0 ? oldBlank : null;
  const revision = 'night-shift-1';
  if (figma.root.getPluginData('flaggedStyles') !== revision) {
    addLocalStyles(getFont);
    figma.root.setPluginData('flaggedStyles', revision);
  }

  for (const [pageIndex, info] of canvasPages.entries()) {
    const section = info.key;
    const page = existing.get(info.title) || existing.get('Flagg · ' + section) || (pageIndex === 0 && reusableBlank) || figma.createPage();
    page.name = info.title;
    figma.root.insertChild(pageIndex, page);
    pages.set(section, page);
    await figma.setCurrentPageAsync(page);
    const children = page.children.flatMap((node) => node.type === 'SECTION' ? node.children : [node]);
    const nodeByName = new Map(children.filter((node) => node.type === 'FRAME').map((node) => [node.name, node]));
    const existingSections = new Map(page.children.filter((node) => node.type === 'SECTION').map((node) => [node.name, node]));
    const groups = organizeGroups(boards.filter((board) => board.section === section));
    let y = 0;

    for (const [groupName, group] of groups) {
      const container = existingSections.get(groupName) || figma.createSection();
      if (container.parent !== page) page.appendChild(container);
      container.name = groupName;
      container.fills = fillPaint('#232427');
      container.x = 0;
      container.y = y;
      const maxW = Math.max(...group.map((board) => board.w));
      const maxH = Math.max(...group.map((board) => board.h));
      const columns = Math.min(group.length, maxW < 500 ? 5 : 3);
      const rowCount = Math.ceil(group.length / columns);
      const gap = 44;
      const padding = 40;
      const width = 2 * padding + columns * maxW + (columns - 1) * gap;
      const height = 2 * padding + rowCount * maxH + (rowCount - 1) * gap;
      container.resizeWithoutConstraints(width, height);

      group.forEach((board, index) => {
        const node = nodeByName.get(board.name) || figma.createFrame();
        node.name = board.name;
        place(container, node, padding + (index % columns) * (maxW + gap), padding + Math.floor(index / columns) * (maxH + gap));
        const frameRevision = board.revision || revision;
        if (node.getPluginData('flaggedRevision') !== frameRevision) {
          node.children.slice().forEach((child) => child.remove());
          node.resize(board.w, board.h);
          node.fills = fillPaint(board.bg);
          node.clipsContent = true;
          board.items.forEach((item) => insertItem(item, node, getFont, links, section));
          node.setPluginData('flaggedRevision', frameRevision);
        } else {
          const children = new Map(node.children.filter((child) => child.type === 'FRAME').map((child) => [child.name, child]));
          for (const item of board.items) {
            const child = children.get(`${item.role} · ${item.name}`);
            if (item.to && child) links.push({ node: child, to: item.to, section });
          }
        }
        frames.set(board.name, { node, section });
        if (board.auto) links.push({ node, ...board.auto, section });
      });
      y += height + 120;
    }
    const choose = (pattern) => frames.get(groups.flatMap(([, group]) => group).find(({ name }) => pattern.test(name))?.name);
    const isWeb = section.startsWith('Website');
    const shortcuts = [
      [isWeb ? 'Explore the website' : 'Fresh install', frames.get(info.entry)],
      ['Returning with a pass', choose(/Returning sign in$/)],
      ['Signed out', choose(/Signed out$/)],
      ['Expired session', choose(/Session expired$|Checkout session expired$/)],
      ['Pass expired', choose(/Access expired$/)],
      ['Start the free hour', choose(/No active pass$|Account without a pass$/)],
      ['Free hour used · paywall', choose(/Free time used$|Free hour used$/)],
      ['Restore a purchase', choose(/Restore purchases$/)],
      ['Eligible store checkout', choose(/Get a pass$/)],
      ['Buy a pass', choose(/· Pricing(?: & downloads)?$/)],
      ['Open account while signed out', choose(/Account sign-in gate$/)],
      ['Resume an existing order', choose(/Order sign in$/)],
      ['Account without a pass', choose(/Account without a pass$/)],
      ['Device limit reached', choose(/Device limit reached$/)],
      ['Connect to check access', choose(/Access check offline$/)],
      ['Appearance', choose(/Appearance · Night Shift$/)],
    ];
    replaceLegacyFlaggLogos(page);
    if (section === 'Design system') {
      addCanvasComponents(page, getFont, y);
      addFlaggBrandComponents(page);
    }
    else {
      const flowByNode = new Map();
      for (const [name, target] of shortcuts) {
        if (target && !flowByNode.has(target.node.id)) flowByNode.set(target.node.id, { nodeId: target.node.id, name });
      }
      page.flowStartingPoints = [...flowByNode.values()];
    }
  }

  const fail = [];
  for (const [section, page] of pages) {
    await figma.setCurrentPageAsync(page);
    for (const { node, to, ms } of links.filter((link) => link.section === section)) {
      const destination = frames.get(to);
      if (!destination || destination.section !== section || destination.node.id === node.parent?.id) continue;
      try {
        const action = { type: 'NODE', destinationId: destination.node.id, navigation: 'NAVIGATE', transition: null, preserveScrollPosition: false };
        await node.setReactionsAsync([{
          trigger: ms ? { type: 'AFTER_TIMEOUT', timeout: ms } : { type: 'ON_CLICK' },
          actions: [action],
        }]);
      } catch (error) {
        const reason = error?.message || String(error);
        fail.push(`${node.name}: ${reason}`);
      }
    }
  }
  if (fail.length) console.error('Flagg prototype link failures', fail.slice(0, 8));
  const firstView = canvasPages.find((page) => page.key === 'Desktop · Windows');
  await figma.setCurrentPageAsync(pages.get(firstView.key));
  const entry = frames.get(firstView.entry);
  if (entry) figma.viewport.scrollAndZoomIntoView([entry.node]);
  figma.closePlugin(`${boards.length} editable screens organized on ${pages.size} pages.` + (fail.length ? ` ${fail.length} links failed: ${fail[0]}` : ' Prototype links saved.'));
}

const runFlaggPlugin = figma.command === 'brand' ? updateFlaggLogosOnly : createFlaggDesign;
runFlaggPlugin().catch((error) => figma.closePlugin('Flagg design update stopped: ' + (error?.message || String(error))));
