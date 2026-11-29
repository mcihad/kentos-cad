// The portal's theme keeps KentOS's palette (docs/adr/9005): the chart order stepped for each surface and the brand
// navy are the ones the desktop reads from tokens.css; index.css writes them again for shadcn/ui's names, so a change
// to one without the other is caught here.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

// Read as files: the test runner hands a style sheet's import over empty.
const read = (name: string) => readFileSync(new URL(name, import.meta.url), 'utf8');
const tokens = read('./styles/tokens.css');
const theme = read('./index.css');

/** The declarations of the first block opened by `selector`. */
function block(css: string, selector: string): Record<string, string> {
  const start = css.indexOf(`${selector} {`);
  if (start < 0) throw new Error(`no block ${selector}`);
  const body = css.slice(css.indexOf('{', start) + 1, css.indexOf('}', start));
  const out: Record<string, string> = {};
  for (const m of body.matchAll(/(--[\w-]+)\s*:\s*([^;]+);/g)) out[m[1]] = m[2].trim().toLowerCase();
  return out;
}

/** sRGB hex to OKLCH (L 0–1, C, H degrees). */
function oklch(hex: string): [number, number, number] {
  const n = parseInt(hex.slice(1), 16);
  const lin = [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((v) => {
    const c = v / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  const [r, g, b] = lin;
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  const L = 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s;
  const A = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
  const B = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
  return [L, Math.hypot(A, B), ((Math.atan2(B, A) * 180) / Math.PI + 360) % 360];
}

function parseOklch(text: string): [number, number, number] {
  const m = /oklch\(\s*([\d.]+)\s+([\d.]+)\s+([\d.]+)\s*\)/.exec(text);
  if (!m) throw new Error(`not oklch: ${text}`);
  return [Number(m[1]), Number(m[2]), Number(m[3])];
}

describe('theme', () => {
  const light = block(theme, ':root');
  const dark = block(theme, '.dark');
  const desktopLight = block(tokens, ":root[data-theme='light']");
  const desktopDark = block(tokens, ":root[data-theme='dark']");

  it('keeps the chart order of each surface', () => {
    for (const i of [1, 2, 3, 4, 5]) {
      expect(light[`--chart-${i}`], `light --chart-${i}`).toBe(desktopLight[`--chart-${i}`]);
      expect(dark[`--chart-${i}`], `dark --chart-${i}`).toBe(desktopDark[`--chart-${i}`]);
    }
  });

  it('acts in the brand navy on the light surface', () => {
    const [L, C, H] = oklch(desktopLight['--c-brand']);
    const [l, c, h] = parseOklch(light['--primary']);
    expect(Math.abs(L - l)).toBeLessThan(0.005);
    expect(Math.abs(C - c)).toBeLessThan(0.005);
    expect(Math.abs(H - h)).toBeLessThan(0.5);
  });
});
