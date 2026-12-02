import { describe, expect, it } from 'vitest';

import { DEFAULT_FONT, FONTS, findFont } from '@/app/theme/fonts';
import { accentDeclarations, DEFAULT_PALETTE, findPalette, PALETTES } from '@/app/theme/palettes';

const channel = (value: number): number => {
  const unit = value / 255;
  return unit <= 0.03928 ? unit / 12.92 : ((unit + 0.055) / 1.055) ** 2.4;
};

const luminance = (hex: string): number => {
  const digits = hex.length === 4 ? [...hex.slice(1)].map(digit => digit + digit).join('') : hex.slice(1);
  const value = Number.parseInt(digits, 16);
  return (
    0.2126 * channel(Math.floor(value / 65536) % 256) +
    0.7152 * channel(Math.floor(value / 256) % 256) +
    0.0722 * channel(value % 256)
  );
};

const contrast = (a: string, b: string): number => {
  const [light, dark] = [luminance(a), luminance(b)].sort((x, y) => y - x) as [number, number];
  return (light + 0.05) / (dark + 0.05);
};

describe('palettes', () => {
  it('has unique ids and a green default', () => {
    const ids = PALETTES.map(palette => palette.id);
    expect(new Set(ids).size).toBe(ids.length);
    expect(DEFAULT_PALETTE).toBe('emerald');
    expect(findPalette(DEFAULT_PALETTE).name).toBe('Emerald');
  });

  it('falls back to the default for an unknown id', () => {
    expect(findPalette('nope').id).toBe(DEFAULT_PALETTE);
  });

  it.each(PALETTES.map(palette => [palette.id, palette] as const))(
    '%s: text on the accent is readable in both modes',
    (_, palette) => {
      expect(contrast(palette.light.accent, palette.light.onAccent)).toBeGreaterThanOrEqual(4.5);
      expect(contrast(palette.dark.accent, palette.dark.onAccent)).toBeGreaterThanOrEqual(4.5);
    },
  );

  it('declares every accent variable', () => {
    const css = accentDeclarations(findPalette('emerald').light);
    for (const name of ['--accent', '--accent-hover', '--accent-soft', '--accent-text', '--on-accent']) {
      expect(css).toContain(name);
    }
  });
});

describe('fonts', () => {
  it('only bundles Inter and falls back to it', () => {
    expect(DEFAULT_FONT).toBe('inter');
    expect(findFont('missing').id).toBe('inter');
    expect(FONTS.map(font => font.id)).toEqual(['inter', 'system', 'rounded', 'serif', 'mono']);
  });
});
