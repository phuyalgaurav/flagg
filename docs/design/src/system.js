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
