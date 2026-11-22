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
