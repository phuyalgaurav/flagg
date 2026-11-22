import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { cpSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { resolve, join } from 'node:path';
import { runInNewContext } from 'node:vm';
import { Resvg } from '@resvg/resvg-js';

const output = process.argv[2] ? resolve(process.argv[2]) : fileURLToPath(new URL('../../artifacts/design/Flagg-Brand-Kit', import.meta.url));
const { flaggLogoSvg, flaggBrand } = runInNewContext(
  readFileSync(new URL('../src/brand.js', import.meta.url), 'utf8') + '\n({ flaggLogoSvg, flaggBrand })',
);
for (const folder of ['vector', 'raster', 'icons', 'social']) {
  mkdirSync(join(output, folder), { recursive: true });
}

function saveSvg(folder, name, svg) {
  writeFileSync(join(output, folder, name + '.svg'), svg + '\n');
}
function savePng(folder, name, svg, width) {
  const png = new Resvg(svg, width ? { fitTo: { mode: 'width', value: width } } : {}).render().asPng();
  writeFileSync(join(output, folder, name + '.png'), png);
}

for (const variant of ['dark', 'light', 'white', 'black']) {
  for (const kind of ['lockup', 'mark', 'wordmark']) {
    const name = `flagg-${kind}-${variant}`;
    const svg = flaggLogoSvg({ kind, variant });
    saveSvg('vector', name, svg);
    savePng('raster', name, svg, kind === 'mark' ? 512 : 1200);
  }
}
for (const size of [16, 24, 32, 48, 64, 128, 180, 192, 256, 512, 1024]) {
  savePng('icons', `flagg-${size}`, flaggLogoSvg({ kind: 'mark', size }));
}
const icon = flaggLogoSvg({ kind: 'mark', square: true, size: 1024 });
savePng('icons', 'flagg-app-store-1024', icon);
savePng('icons', 'flagg-apple-touch-180', flaggLogoSvg({ kind: 'mark', square: true, size: 180 }));
const squareCanvas = (size, content) => `<svg xmlns="http://www.w3.org/2000/svg" width="${size}" height="${size}" viewBox="0 0 108 108">${content}</svg>`;
const background = `<rect width="108" height="108" fill="${flaggBrand.lime}"/>`;
const insetMark = `<path transform="translate(22 22)" d="${flaggBrand.mark}" fill="${flaggBrand.ink}"/>`;
saveSvg('icons', 'android-adaptive-background', squareCanvas(108, background));
saveSvg('icons', 'android-adaptive-foreground', squareCanvas(108, insetMark));
savePng('icons', 'android-adaptive-background-432', squareCanvas(432, background));
savePng('icons', 'android-adaptive-foreground-432', squareCanvas(432, insetMark));
for (const size of [192, 512]) {
  savePng('icons', `flagg-maskable-${size}`, squareCanvas(size, background + insetMark));
}
const social = `<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="630" viewBox="0 0 1200 630">
  <rect width="1200" height="630" fill="${flaggBrand.ink}"/>
  <path d="M1015 0H1200V630H631Z" fill="#181A1E"/>
  <path d="M1157 0H1200L814 630H771Z" fill="#242920"/>
  <g transform="translate(278 226)">${flaggLogoSvg({ size: 180 })}</g>
</svg>`;
saveSvg('social', 'flagg-social-1200x630', social);
savePng('social', 'flagg-social-1200x630', social);

cpSync(new URL('../brand/README.md', import.meta.url), join(output, 'README.md'));
cpSync(new URL('../figma-plugin', import.meta.url), join(output, 'figma-plugin'), { recursive: true });
execFileSync('python3', [new URL('./export-brand-formats.py', import.meta.url).pathname, output], { stdio: 'inherit' });
console.log('Flagg brand kit exported to ' + output);
