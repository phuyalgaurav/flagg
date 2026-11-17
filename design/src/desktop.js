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
