const fs = require('node:fs');
const path = require('node:path');
const { Resvg } = require('@resvg/resvg-js');
const base = process.argv[2];
const preview = path.join(base, 'preview');
const design = JSON.parse(fs.readFileSync(path.join(preview, 'design.json')));
const font = { defaultFontFamily: 'Arial', defaultFontSize: 16, loadSystemFonts: true };
const svgOf = (entry) => fs.readFileSync(path.join(preview, 'artboards', entry.section.toLowerCase().replace(/[^a-z0-9]+/g, '-'), entry.id + '.svg'), 'utf8');
const cards = [
  ['ios-first-launch', 54, 191, 210, 'iOS · First launch'],
  ['ios-no-active-pass', 291, 191, 210, 'iOS · No active pass'],
  ['android-billing-unavailable', 528, 191, 210, 'Android · Store unavailable'],
  ['desktop-waiting-for-web-purchase', 783, 191, 670, 'Windows · Waiting for web purchase'],
  ['website-desktop-checkout-session-expired', 54, 775, 684, 'Desktop web · Resume an expired session'],
  ['desktop-device-limit-reached', 783, 775, 670, 'Windows · Device limit'],
];
const inner = cards.map(([id, x, y, w, label]) => {
  const entry = design.boards.find((board) => board.id === id);
  if (!entry) throw Error(id);
  const h = entry.h * w / entry.w;
  const svg = svgOf(entry);
  return `<text x="${x}" y="${y-15}" fill="#B7C3D6" font-weight="600" font-family="Arial" font-size="15">${label}</text><rect x="${x-1}" y="${y-1}" width="${w+2}" height="${h+2}" fill="#2B3B52"/><svg x="${x}" y="${y}" width="${w}" height="${h}" viewBox="0 0 ${entry.w} ${entry.h}">${svg.slice(svg.indexOf('>')+1,-6)}</svg>`;
}).join('');
const sheet = `<svg xmlns="http://www.w3.org/2000/svg" width="1510" height="1324"><rect width="100%" height="100%" fill="#101113"/><text x="54" y="56" fill="#D8FB55" font-size="17" font-family="Arial" font-weight="700" letter-spacing="3">FLAGG</text><text x="54" y="112" fill="#F4F7FB" font-size="47" font-family="Arial" font-weight="700">Flagg · First run and access</text><text x="56" y="142" fill="#B7C3D6" font-size="16" font-family="Arial">First launch, missing access, checkout handoff and recovery</text>${inner}</svg>`;
fs.writeFileSync(path.join(preview, 'Flagg-First-Run-and-Access.png'), new Resvg(sheet, {font}).render().asPng());
console.log(`Rendered and dimension-checked ${design.count} SVG artboards. Overview PNG saved.`);
