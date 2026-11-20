import { readFileSync, writeFileSync, mkdirSync, readdirSync, rmSync } from 'node:fs';
import vm from 'node:vm';

const read = (path) => readFileSync(new URL(path, import.meta.url), 'utf8');
const write = (path, data) => writeFileSync(new URL(path, import.meta.url), data);
const source = ['contract', 'brand', 'system', 'mobile', 'desktop', 'website', 'appearance', 'access', 'polish', 'product-ui', 'consistency'].map((name) => read(`src/${name}.js`)).join('\n');
const { boards, flaggLogoSvg } = vm.runInNewContext(
  `${source}\n({ boards: getDesignBoards(), flaggLogoSvg })`, {}, { filename: 'flagg-artboards.js' },
);
const names = new Map(boards.map((board) => [board.name, board.section]));
if (names.size !== boards.length) throw new Error('Artboard names must be unique.');
const sections = [...new Set(boards.map((board) => board.section))];
let linkCount = 0;
for (const board of boards) {
  for (const item of [...board.items, board.auto].filter(Boolean)) {
    if (!item.to) continue;
    if (names.get(item.to) !== board.section) throw new Error(`Broken link from ${board.name} to ${item.to}`);
    linkCount++;
  }
}

const escape = (value) => String(value).replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;').replaceAll("'", '&apos;');
const id = (value) => value.toLowerCase().normalize('NFKD').replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');
const color = (value) => value || 'none';
const safeJson = (value) => JSON.stringify(value).replaceAll('<', '\\u003c');

function textWidth(text, size, mono) {
  return [...text].reduce((width, char) => {
    if (mono) return width + size * .6;
    const factor = ' .,:;!iIl|\''.includes(char) ? .28 : 'mwMW@%'.includes(char) ? .85 : /[A-Z]/.test(char) ? .65 : .52;
    return width + factor * size;
  }, 0);
}
function textLines(value, size, width, mono) {
  return value.split('\n').flatMap((line) => {
    if (!width) return [line];
    const lines = [];
    let current = '';
    for (const word of line.split(/\s+/)) {
      const combined = current ? `${current} ${word}` : word;
      if (current && textWidth(combined, size, mono) > width) {
        lines.push(current);
        current = word;
      } else {
        current = combined;
      }
    }
    return [...lines, current];
  });
}
function svgItem(item, interactive) {
  switch (item.type) {
    case 'brand':
      return `<g transform="translate(${item.x} ${item.y})" aria-label="Flagg">${flaggLogoSvg(item)}</g>`;
    case 'box':
      return `<rect x="${item.x}" y="${item.y}" width="${item.w}" height="${item.h}" rx="${item.r}" fill="${color(item.fill)}" stroke="${color(item.stroke)}"/>`;
    case 'poly':
      if (item.closed) return `<polygon points="${item.points.map((point) => point.join(',')).join(' ')}" fill="${item.fill}"/>`;
      return `<polyline points="${item.points.map((point) => point.join(',')).join(' ')}" stroke="${item.color}" fill="none" stroke-width="${item.width}" stroke-linecap="round" stroke-linejoin="round"/>`;
    case 'text': {
      const family = item.mono ? 'IBM Plex Mono, Menlo, monospace' : item.display ? 'Barlow Condensed, Arial Narrow, sans-serif' : 'Inter, Helvetica Neue, Arial, sans-serif';
      const anchor = { center: 'middle', right: 'end', left: 'start' }[item.align];
      const x = item.x + (item.align === 'center' ? item.w / 2 : item.align === 'right' ? item.w : 0);
      const lines = textLines(item.value, item.size, item.w, item.mono);
      return `<text font-family="${family}" font-weight="${item.weight}" font-size="${item.size}" fill="${item.fill}" text-anchor="${anchor}">${lines.map((line, index) => `<tspan x="${x}" y="${item.y + item.size * (1 + index * 1.24)}">${escape(line)}</tspan>`).join('')}</text>`;
    }
    case 'unit': {
      const content = `<g transform="translate(${item.x} ${item.y})">${item.items.map((child) => svgItem(child, interactive)).join('')}</g>`;
      return interactive && item.to ? `<a href="#${id(item.to)}" aria-label="${escape(item.name)}">${content}<rect x="${item.x}" y="${item.y}" width="${item.w}" height="${item.h}" rx="9" fill="transparent"/></a>` : content;
    }
    default: throw new Error(`Unknown item ${item.type}`);
  }
}
function artboardSvg(board, interactive = false) {
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${board.w}" height="${board.h}" viewBox="0 0 ${board.w} ${board.h}" aria-label="${escape(board.name)}"><title>${escape(board.name)}</title><rect width="${board.w}" height="${board.h}" fill="${board.bg}"/>${board.items.map((item) => svgItem(item, interactive)).join('')}</svg>`;
}
for (const board of boards) {
  const folder = `preview/artboards/${id(board.section)}`;
  mkdirSync(new URL(folder, import.meta.url), { recursive: true });
  write(`${folder}/${id(board.name)}.svg`, artboardSvg(board));
}
// Remove only unreferenced generated SVGs; stable source files are untouched.
const artRoot=new URL('preview/artboards/',import.meta.url);
const expected=new Set(boards.map(b=>`${id(b.section)}/${id(b.name)}.svg`));
for(const file of readdirSync(artRoot,{recursive:true}))if(file.endsWith('.svg')&&!expected.has(file))rmSync(new URL(file,artRoot));
write('figma-plugin/code.js', `${source}\n${read('src/canvas.js')}\n${read('src/brand-figma.js')}\n${read('src/figma.js')}`);
write('preview/design.json', JSON.stringify({ sections, count: boards.length, links: linkCount, boards: boards.map(({ name, section, flow, w, h }) => ({ name, section, flow, w, h, id: id(name) })) }, null, 2));

const views = boards.map((board) => ({ id: id(board.name), name: board.name, section: board.section, w: board.w, auto: board.auto && { to: id(board.auto.to), ms: board.auto.ms }, markup: artboardSvg(board, true) }));
const gallery = `<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Flagg · Interactive design preview</title><style>
:root{color-scheme:dark;font-family:Inter,system-ui,sans-serif;background:#0B0C0D;color:#EEF0F3}*{box-sizing:border-box}body{margin:0}header{position:sticky;top:0;z-index:2;display:flex;align-items:center;justify-content:space-between;gap:12px;flex-wrap:wrap;padding:16px 28px;background:#101113;border-bottom:1px solid #343539}h1{font-size:1.06rem;margin:0}h1 span{display:inline-flex;vertical-align:middle;margin-right:10px}aside{color:#ADB0B5;font-size:13px}main{display:grid;grid-template-columns:234px minmax(0,1fr);min-height:90vh}nav{padding:20px 12px 28px;border-right:1px solid #343539;max-height:calc(100vh - 60px);position:sticky;top:57px;overflow:auto}details+details{margin-top:5px}summary{cursor:pointer;padding:10px 8px;font-weight:650;font-size:13px;color:#D8FB55}nav a{display:block;padding:8px 9px;margin-left:10px;border-radius:7px;text-decoration:none;color:#ADB0B5;font-size:13px}nav a[aria-current=page]{color:#EEF0F3;background:#2A3120}article{padding:25px clamp(12px,3vw,48px) 48px;min-width:0}h2{font-size:17px;margin:0 0 12px}#screen svg{display:block;width:100%;height:auto;max-width:min(100%,var(--screen));border:1px solid #343539;border-radius:12px;margin:auto}#screen svg a:hover>rect,#screen svg a:focus>rect{stroke:#D8FB55;stroke-width:2}a:focus-visible,summary:focus-visible{outline:2px solid #D8FB55;outline-offset:2px}#screen{min-height:350px} @media(max-width:680px){header{padding:12px}main{display:block}nav{max-height:190px;position:static;border-right:0;border-bottom:1px solid #343539}article{padding:16px 8px 28px}} </style></head>
<body><header><h1><span aria-label="Flagg">${flaggLogoSvg({ size: 26 })}</span> Interactive design preview</h1><aside>${boards.length} screens · Sample data · Select a screen or use its buttons</aside></header>
<main><nav aria-label="Design screens"></nav><article><h2 id="title"></h2><div id="screen"></div></article></main>
<script>const views=${safeJson(views)};const nav=document.querySelector('nav');const screen=document.querySelector('#screen');const title=document.querySelector('#title');
const initial=views.find(v=>v.name==='Desktop / Play hub')||views[1]||views[0];
for(const section of [...new Set(views.map(v=>v.section))]){
  const details=document.createElement('details');const summary=document.createElement('summary');summary.textContent=section;details.append(summary);nav.append(details);
  for(const view of views.filter(v=>v.section===section)){const a=document.createElement('a');a.href='#'+view.id;a.textContent=view.name.replace(/^[^·]+· /,'');details.append(a);}
}
let transition;function show(){clearTimeout(transition);const view=views.find(v=>'#'+v.id===location.hash)||initial;title.textContent=view.name;screen.style.setProperty('--screen',view.w+'px');screen.innerHTML=view.markup;for(const a of nav.querySelectorAll('a')){const active=a.getAttribute('href')==='#'+view.id;if(active){a.setAttribute('aria-current','page');a.parentElement.open=true;}else a.removeAttribute('aria-current');}if(view.auto)transition=setTimeout(()=>{location.hash=view.auto.to;},view.auto.ms);}window.addEventListener('hashchange',show);show();</script></body></html>`;
write('preview/Flagg-Design-Preview.html', gallery);
console.log(`${boards.length} artboards, ${sections.length} sections, ${linkCount} valid prototype links.`);
