import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const directory = path.dirname(fileURLToPath(import.meta.url));
const read = name => fs.readFileSync(path.join(directory, name));
const { frames, sections, logicalWidth, flowStarts, artwork, websiteDestinations, palette } = JSON.parse(read('manifest.json'));
const boards = new Map(sections.flatMap(({ id }) => (
  JSON.parse(read(`frames/${id}.json`)).map(board => [board.key, board])
)));
const frameKeys = new Set(frames.map(frame => frame.key));
const assets = new Map();
for (const name of artwork) assets.set(name, `data:image/jpeg;base64,${read(`art/${name}`).toString('base64')}`);
const mark = `data:image/png;base64,${read('../../artifacts/design/Flagg-Brand-Kit/icons/flagg-64.png').toString('base64')}`;
const font = read('../../../web/public/fonts/inter.woff2').toString('base64');

const output = process.argv[2];
assert(output, 'Provide an output directory or --check');
assert.equal(frameKeys.size, frames.length, 'Duplicate frame key');
assert.equal(new Set(frames.map(frame => frame.node)).size, frames.length, 'Duplicate Figma frame ID');
assert.equal(boards.size, frames.length, 'Missing or duplicate board');
assert(flowStarts.every(flow => frameKeys.has(flow.frame)), 'Unknown prototype start');
for (const address of Object.values(websiteDestinations)) {
  const destination = new URL(address);
  assert.equal(destination.origin, 'https://flagg.dankey.tech');
  assert(['/pricing', '/account'].includes(destination.pathname));
}

const escape = value => String(value).replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;');
const fill = value => value || 'none';
let actions = 0;
let timed = 0;
const external = {};

function render(frame, board) {
  const width = board.logical?.w ?? logicalWidth;
  const height = board.logical?.h ?? frame.h / frame.w * width;
  let counter = 0;

  function draw(node) {
    const id = `layer-${++counter}`;
    const { x, y, w, h, r = 0 } = node;
    const geometry = `x="${x}" y="${y}" width="${w}" height="${h}"`;
    const title = node.name ? `<title>${escape(node.name)}</title>` : '';
    if (node.to) {
      assert(frameKeys.has(node.to) || websiteDestinations[node.to], `Unknown destination ${node.to} in ${board.key}`);
      actions++;
      if (websiteDestinations[node.to]) external[node.to] = (external[node.to] || 0) + 1;
    }

    switch (node.type) {
      case 'group': {
        const extra = node.name === 'Window shell' ? Math.max(0, height - y - h) : 0;
        const children = node.nodes.map(child => {
          if (extra && child.type === 'rect' && Math.abs(child.y + child.h - h) < 0.1) {
            return { ...child, h: child.h + extra };
          }
          if (extra && child.name === 'This PC status') return { ...child, y: child.y + extra };
          return child;
        });
        return `<g transform="translate(${x} ${y})">${title}${children.map(draw).join('')}</g>`;
      }
      case 'rect': {
        const hasBorder = node.stroke && !['none', 'transparent'].includes(node.stroke);
        const shapes = `<rect ${geometry} rx="${r}" fill="${fill(node.fill)}"/>`;
        if (!hasBorder) return shapes;
        const border = `<rect x="${x + 0.5}" y="${y + 0.5}" width="${Math.max(0, w - 1)}" height="${Math.max(0, h - 1)}" rx="${Math.max(0, r - 0.5)}" fill="none" stroke="${node.stroke}"/>`;
        return shapes + border;
      }
      case 'text': {
        const weight = node.weight >= 700 ? 700 : node.weight >= 590 ? 600 : node.weight >= 490 ? 500 : 400;
        return `<text x="${x}" y="${y + node.size * 0.95}" font-size="${node.size}" font-weight="${weight}" letter-spacing="${node.tracking || 0}" fill="${node.fill}" xml:space="preserve">${escape(node.text)}</text>`;
      }
      case 'icon':
        return `<svg x="${x}" y="${y}" width="${node.size}" height="${node.size}" viewBox="0 0 24 24">${title}<path d="${node.d}" fill="none" stroke="${node.stroke}" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>`;
      case 'path':
        return `<path d="${node.d}" fill="${fill(node.fill)}" stroke="${fill(node.stroke)}" stroke-width="${node.strokeWidth ?? 1}" stroke-dasharray="${node.dash?.join(' ') || 'none'}" stroke-linecap="round" stroke-linejoin="round"/>`;
      case 'gradient': {
        const stops = node.stops.map(([offset, color, opacity = 1]) => `<stop offset="${offset}" stop-color="${color}" stop-opacity="${opacity}"/>`).join('');
        return `<defs><linearGradient id="${id}">${stops}</linearGradient></defs><rect ${geometry} rx="${r}" fill="url(#${id})"/>`;
      }
      case 'image':
      case 'logo': {
        const ref = node.type === 'logo' ? mark : assets.get(`${node.key}-${w}x${h}.jpg`);
        assert(ref, `Missing artwork ${node.key} in ${board.key}`);
        return `<defs><clipPath id="${id}"><rect ${geometry} rx="${r}"/></clipPath></defs><image ${geometry} href="${ref}" preserveAspectRatio="xMidYMid ${node.type === 'logo' ? 'meet' : 'slice'}" clip-path="url(#${id})">${title}</image>`;
      }
      default:
        throw new Error(`Unexpected ${node.type} layer in ${board.key}`);
    }
  }

  return `<svg xmlns="http://www.w3.org/2000/svg" width="${frame.w}" height="${frame.h}" viewBox="0 0 ${width} ${height}">
<title>${escape(frame.title)}</title>
<style>@font-face{font-family:Inter;src:url(data:font/woff2;base64,${font});font-weight:100 900} text{font-family:Inter,Arial,sans-serif}</style>
<rect width="${width}" height="${height}" fill="${palette.body}"/>
${board.nodes.map(draw).join('\n')}
</svg>\n`;
}

if (output !== '--check') fs.mkdirSync(output, { recursive: true });
for (const frame of frames) {
  const board = boards.get(frame.key);
  assert(board, `Unknown frame ${frame.key}`);
  assert.match(frame.node, /^\d+:\d+$/);
  if (board.after) {
    assert(frameKeys.has(board.after) && board.delay > 0, `Unknown timed destination in ${frame.key}`);
    timed++;
  }
  const svg = render(frame, board);
  if (output === '--check') {
    const preview = read(`previews/${frame.key}.png`);
    assert.equal(preview.subarray(12, 16).toString(), 'IHDR', `Invalid PNG for ${frame.key}`);
    assert.equal(preview.readUInt32BE(16), frame.w, `Wrong preview width for ${frame.key}`);
    assert.equal(preview.readUInt32BE(20), frame.h, `Wrong preview height for ${frame.key}`);
  } else {
    fs.writeFileSync(path.join(output, `${frame.key}.svg`), svg);
  }
}
console.log(`Checked ${frames.length} frames, ${flowStarts.length} starts, ${actions} authored actions, ${timed} timers and ${artwork.length} crops. Website actions: ${JSON.stringify(external)}`);
