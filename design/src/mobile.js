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
