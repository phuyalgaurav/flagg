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
