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
    text(a, x + 2, y + (h - Math.min(h * .58, 60) * 1.26) / 2, mark, Math.min(h * .58, 60), '#FFFFFF', { w: w - 4, align: 'center', weight: 800 });
  }
  function label(a, x, y, value) {
    text(a, x, y, value, 11, c.accent, { weight: 600, mono: true });
  }
  function pill(a, x, y, value, { fill = c.soft, color = c.accent, w } = {}) {
    const width = w ?? Math.max(44, Math.ceil(value.length * 6.8 + 24));
    box(a, x, y, width, 26, fill, { r: 13, name: value });
    text(a, x, y + 6, value, 11, color, { weight: 600, w: width, align: 'center' });
  }
  function logo(a, x, y) {
    box(a, x, y, 30, 30, c.accent, { r: 8, name: 'Flagg mark' });
    poly(a, [[x + 10, y + 23], [x + 10, y + 8], [x + 21, y + 8], [x + 18, y + 12], [x + 21, y + 16], [x + 10, y + 16]], c.dark, 1.8);
    text(a, x + 39, y + 4, 'FLAGG', 17, c.ink, { weight: 800 });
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

function getDesignBoards() {
  const design = makeDesign();
  drawFoundations(design);
  drawMobile(design);
  drawDesktop(design);
  drawWebsite(design);
  drawAppearance(design);
  drawAccessFlows(design);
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
    dataCard(a, 695, "DIRECT", "93 ms", "Sample median", c.muted);
    dataCard(a, 937, "FLAGG RELAY", "58 ms", "Sample median", c.green);
    routeChart(a, true);
    button(a, 695, 578, 449, "Play VALORANT", { to: names.playing });
    button(a, 695, 635, 449, "Disconnect", { kind: "secondary", to: names.pick });
  }

  {
    const a = flow(names.playing, "VALORANT is using the selected route.", "Game connected", c.green);
    routePanel(a, "SESSION ACTIVE", c.green, "VALORANT is connected", "Flagg keeps your selected route active while the game is open.");
    dataCard(a, 695, "DIRECT", "93 ms", "Sample median", c.muted);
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

  function sample(a, x, y, w, mobile = false) {
    box(a, x, y, w, mobile ? 335 : 470, c.dark, { r: 20, stroke: c.line });
    label(a, x + 20, y + 19, "ROUTE DEMO");
    pill(a, x + w - 145, y + 13, "Sample data", { w: 128 });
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
    text(a, cx + 15, cy + 14, "Route comparison", mobile ? 14 : 16, c.ink, { weight: 700 });
    const py = cy + (mobile ? 41 : 54);
    text(a, cx + 15, py, mobile ? "52" : "48", mobile ? 35 : 62, c.accent, { weight: 750 });
    text(a, cx + (mobile ? 63 : 95), py + (mobile ? 15 : 31), "ms via Flagg", mobile ? 12 : 16, c.muted);
    pill(a, cx + cw - (mobile ? 111 : 135), py + 11, mobile ? "−28 ms" : "−30 ms sample", {
      w: mobile ? 96 : 119, color: c.green, fill: c.soft,
    });
    if (!mobile) {
      text(a, cx + 18, cy + 129, "Direct connection  ·  78 ms", 15, c.muted);
      text(a, cx + 18, cy + 170, "PING OVER 30 SECONDS", 10, c.muted, { mono: true, weight: 700 });
    }
    const gx = cx + 16;
    const gy = cy + (mobile ? 94 : 258);
    const gw = cw - 32;
    const n = mobile ? 1 : 1.45;
    const graph = (values, hue) => poly(a, values.map((v, i) => [gx + i * gw / (values.length - 1), gy + v * n]), hue, 2);
    for (const level of [0, 20, 40]) line(a, gx, gy + level, gx + gw, gy + level, c.line);
    graph([13, 11, 12, 0, 8, 6, 17, 10, 14, 7, 10], c.muted);
    graph([49, 47, 42, 46, 44, 46, 39, 43, 41, 44, 40], c.accent);
    text(a, cx + 16, cy + ch - 20, "Results vary by game and network.", 10, c.muted);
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
    text(a, x + width - 122, y + 87, "NPR 399", 20, c.ink, { weight: 750 });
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
  sample(home, 699, 123, 652);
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
  text(plans, 88, 202, "Start with 60 minutes of optimized routing on every Flagg account.", 18, c.muted);
  box(plans, 88, 274, 520, 415, c.panel, { r: 16, stroke: c.line });
  pill(plans, 110, 296, "Sandbox price");
  text(plans, 110, 348, "Flagg Plus", 27, c.ink, { weight: 750 });
  text(plans, 110, 393, "NPR 399", 49, c.ink, { weight: 760 });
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
    text(a, x + w - 103, cardY + 52, "NPR 399", 15, c.ink, { weight: 750 });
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
  text(phoneHome, 20, 323, "Flagg checks your connection for a faster route to supported games.", 16, c.muted, { w: 350 });
  button(phoneHome, 20, 407, 350, "See plans & downloads", { to: screens.phonePlans });
  sample(phoneHome, 20, 479, 350, true);
  footer(phoneHome, 891, true);

  const phonePlans = board(screens.phonePlans, 390, 811, phone);
  header(phonePlans, true);
  text(phonePlans, 20, 104, "Flagg Plus", 40, c.ink, { weight: 770 });
  text(phonePlans, 20, 162, "One free hour per account. Buy a pass for continued access.", 16, c.muted, { w: 350 });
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
    text(a, x + 16, 513, "NPR 399 · Sample receipt", 13, c.muted);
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
        flow: 'Web purchase handoff', badge: 'Checkout on the website', note: ['One prepaid pass', 'NPR 399 · 30 days · Example price · No automatic renewal'],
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
      flow: 'Sign-in', note: ['Saved purchase', 'Flagg Plus · 30 days · NPR 399 sample price'],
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
      note: ['Flagg Plus', '30 days · NPR 399 example price · One-time payment'],
      actions: [['Buy a 30-day pass', checkout.name], go('Check an existing order', 'Order sign in'), ['Back to website', home.name]],
    });
    open('Refunded order', 'Payment refunded', 'This order was refunded. Access provided by this order has ended.', {
      flow: 'Payment recovery', badge: 'Refunded', color: c.amber, note: ['Refund details', 'NPR 399 · Example verified refund'],
      actions: [go('Check access status', 'Free hour used'), go('View orders', 'Order sign in')],
    });
    for (const alternate of [false, true]) {
      const suffix = alternate ? ' · Khalti' : '';
      const wallet = alternate ? 'Khalti' : 'eSewa ePay';
      const method = find(new RegExp('· Wallet checkout' + suffix + '$'));
      const status = find(new RegExp('· Checking payment' + suffix + '$'));
      const verifying = open('Verifying payment' + suffix, 'Verifying payment', 'Flagg is checking the wallet’s response. Keep your order reference if you close this page.', {
        flow: alternate ? 'Khalti checkout' : 'eSewa checkout', badge: 'Verification in progress',
        note: ['Waiting for ' + wallet, 'NPR 399 · Example order'], actions: [[ 'Check status', status.name ]],
      });
      d.auto(verifying, status.name, 2000);
      const handoff = open('Wallet handoff' + suffix, 'Approve payment in ' + wallet, 'After authorizing the payment, return to Flagg. Access is added when the payment is verified.', {
        flow: alternate ? 'Khalti checkout' : 'eSewa checkout', badge: 'Hosted wallet handoff', note: ['Payment summary', 'NPR 399 · Flagg Plus 30-day pass · Example order'],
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

const canvasPages = [
  { key: 'Mobile · Android', title: '01 · Android app', entry: 'Android · First launch', detail: 'Game picker, Android connection permission, sessions, account and Play Billing.' },
  { key: 'Mobile · iOS', title: '02 · iOS app', entry: 'iOS · First launch', detail: 'Game picker, iOS connection permission, sessions, account and App Store purchases.' },
  { key: 'Desktop · Windows', title: '03 · Windows app', entry: 'Desktop / First launch', detail: 'Game library, Windows service setup, route results, activity and settings.' },
  { key: 'Website · Desktop', title: '04 · Website / desktop', entry: '01 Website · Desktop · Home', detail: 'Sales page, pricing, Google sign-in, wallet checkout and account.' },
  { key: 'Website · Phone', title: '05 · Website / phone', entry: '07 Website · Phone · Home', detail: 'Phone layouts for the sales page, wallet checkout and customer account.' },
  { key: 'Design system', title: '06 · Design system', entry: 'Foundations and components', detail: 'Night Shift palette, typography, action styles, route states and game tiles.' },
];

const flowOrder = ['First run and access', 'Free hour and paywall', 'Sign-in', 'Sign-in recovery', 'Access recovery', 'Native purchases', 'Web purchase handoff', 'Play a game', 'Recovery', 'Sessions and activity', 'Account and settings', 'Sales and pricing', 'eSewa checkout', 'Khalti checkout', 'Payment recovery', 'Appearance', 'Foundations'];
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
  return [...flowOrder, ...gameVariants].filter((name) => groups.has(name)).map((name) => [name, groups.get(name).sort((a, b) => (a.flowRank ?? 10) - (b.flowRank ?? 10))]);
}

function canvasIntro(entries) {
  const d = makeDesign();
  const { c, board, logo, box, text, line } = d;
  const a = board('Start here', 1440, 862, 'Start here');
  logo(a, 64, 48);
  box(a, 64, 124, 62, 4, c.accent, { r: 0 });
  text(a, 64, 140, 'Flagg Product Design', 62, c.ink, { weight: 800 });
  text(a, 66, 224, 'Select a platform to review first launch, the free hour, paywalls and game routing.', 18, c.muted);
  const width = 640;
  entries.forEach((entry, index) => {
    const x = 64 + (index % 2) * (width + 32);
    const y = 291 + Math.floor(index / 2) * 147;
    box(a, x, y, width, 122, c.panel, { r: 7, stroke: c.line, name: entry.title });
    box(a, x, y + 16, 3, 89, c.accent, { r: 0 });
    text(a, x + 23, y + 17, entry.title, 26, c.ink, { weight: 750 });
    text(a, x + 23, y + 55, entry.detail, 15, c.muted, { w: width - 48 });
    text(a, x + 23, y + 88, 'Open canvas  ↗', 14, c.accent, { weight: 700 });
    a.items.at(-1).destination = entry.id;
  });
  line(a, 64, 763, 1376, 763);
  text(a, 64, 791, 'Prototype values and wallet orders are examples. Appearance frames show preset, custom, validation and reset states.', 14, c.muted, { w: 1280 });
  return a;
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
  const boards = getDesignBoards();
  const getFont = await fontCatalog();
  const pages = new Map();
  const frames = new Map();
  const links = [];
  const existing = new Map(figma.root.children.map((page) => [page.name, page]));
  const oldBlank = existing.get('Page 1');
  if (oldBlank) await oldBlank.loadAsync();
  const intro = existing.get('00 · Start here') || (oldBlank && oldBlank.children.length === 0 ? oldBlank : figma.createPage());
  intro.name = '00 · Start here';
  figma.root.insertChild(0, intro);
  const revision = 'night-shift-1';
  if (figma.root.getPluginData('flaggedStyles') !== revision) {
    addLocalStyles(getFont);
    figma.root.setPluginData('flaggedStyles', revision);
  }

  for (const [pageIndex, info] of canvasPages.entries()) {
    const section = info.key;
    const page = existing.get(info.title) || existing.get('Flagg · ' + section) || figma.createPage();
    page.name = info.title;
    figma.root.insertChild(pageIndex + 1, page);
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
          board.items.forEach((item, itemIndex) => {
            const child = node.children[itemIndex];
            if (item.to && child?.type === 'FRAME' && child.name === `${item.role} · ${item.name}`) {
              links.push({ node: child, to: item.to, section });
            }
          });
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
    if (section === 'Design system') addCanvasComponents(page, getFont, y);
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
          trigger: ms ? { type: 'AFTER_TIMEOUT', timeout: ms / 1000 } : { type: 'ON_CLICK' },
          actions: [action],
        }]);
      } catch (error) {
        const reason = error?.message || String(error);
        fail.push(`${node.name}: ${reason}`);
      }
    }
  }
  if (fail.length) console.error('Flagg prototype link failures', fail.slice(0, 8));
  await figma.setCurrentPageAsync(intro);
  const guide = canvasIntro(canvasPages.map((page) => ({ ...page, id: frames.get(page.entry).node.id })));
  const index = intro.children.find((node) => node.type === 'FRAME' && node.name === guide.name) || figma.createFrame();
  place(intro, index, 0, 0);
  index.name = guide.name;
  index.resize(guide.w, guide.h);
  index.fills = fillPaint(guide.bg);
  index.children.slice().forEach((child) => child.remove());
  guide.items.forEach((item) => insertItem(item, index, getFont, [], 'Start here'));
  intro.selection = [];
  figma.viewport.scrollAndZoomIntoView([index]);
  figma.closePlugin(`${boards.length} editable screens organized on ${pages.size} pages, plus Start here.` + (fail.length ? ` ${fail.length} links failed: ${fail[0]}` : ' Prototype links saved.'));
}

createFlaggDesign().catch((error) => figma.closePlugin('Flagg import stopped: ' + (error?.message || String(error))));
