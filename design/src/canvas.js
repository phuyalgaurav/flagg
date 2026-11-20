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
