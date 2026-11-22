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

const runFlaggPlugin = figma.command === 'brand' ? updateFlaggLogosOnly : createFlaggDesign;
runFlaggPlugin().catch((error) => figma.closePlugin('Flagg design update stopped: ' + (error?.message || String(error))));
