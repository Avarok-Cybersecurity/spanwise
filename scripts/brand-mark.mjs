// Generates assets/mark.svg and assets/mark-ondark.svg: two overlapping spans and, below them,
// their union, each drawn as a bar between two bracket ends. Colours from assets/palette.json.
// Usage: node scripts/brand-mark.mjs
import { readFileSync, writeFileSync } from 'node:fs';

export function loadPalette() {
  return JSON.parse(readFileSync(new URL('../assets/palette.json', import.meta.url), 'utf8'));
}

// [y, from, to, colourKey] on a 64 x 64 grid; the last row is the union of the first two.
const SPANS = [
  [12, 6, 40, 'a'],
  [29, 24, 58, 'b'],
  [46, 6, 58, 'a'],
];
const BAR = 6;
const CAP = { width: 4, height: 14 };

function span([y, from, to, key], colours) {
  const fill = colours[key];
  const capY = y + BAR / 2 - CAP.height / 2;
  return [
    `<rect x="${from}" y="${y}" width="${to - from}" height="${BAR}" rx="1" fill="${fill}"/>`,
    `<rect x="${from}" y="${capY}" width="${CAP.width}" height="${CAP.height}" rx="1" fill="${fill}"/>`,
    `<rect x="${to - CAP.width}" y="${capY}" width="${CAP.width}" height="${CAP.height}" rx="1" fill="${fill}"/>`,
  ].join('\n  ');
}

export function markBody(colours) {
  return SPANS.map((s) => span(s, colours)).join('\n  ');
}

function markSvg(name, colours) {
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="64" height="64" role="img" aria-label="${name}">
  <title>${name}</title>
  ${markBody(colours)}
</svg>
`;
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const p = loadPalette();
  writeFileSync(new URL('../assets/mark.svg', import.meta.url), markSvg(p.name, p.mark.light));
  writeFileSync(new URL('../assets/mark-ondark.svg', import.meta.url), markSvg(p.name, p.mark.dark));
  console.log('wrote assets/mark.svg and assets/mark-ondark.svg');
}
