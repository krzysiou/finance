import { describe, expect, it } from 'vitest';

import { OTHER_COLOR, OTHER_LABEL, percentLabel, seriesColor, toArcs, toSlices } from '@/utils/charts';

const items = (count: number) =>
  Array.from({ length: count }, (_, index) => ({ category: `Category ${index + 1}`, cents: (count - index) * 1000 }));

describe('toSlices', () => {
  it('ranks by amount and colors in fixed order', () => {
    const slices = toSlices([
      { category: 'Small', cents: 100 },
      { category: 'Big', cents: 900 },
    ]);
    expect(slices.map(slice => slice.label)).toEqual(['Big', 'Small']);
    expect(slices.map(slice => slice.color)).toEqual([seriesColor(0), seriesColor(1)]);
  });

  it('keeps eight categories as they are', () => {
    const slices = toSlices(items(8));
    expect(slices).toHaveLength(8);
    expect(slices.some(slice => slice.label === OTHER_LABEL)).toBe(false);
  });

  it('folds the tail into Other so no more than eight colors are used', () => {
    const slices = toSlices(items(12));
    expect(slices).toHaveLength(8);

    const other = slices[7];
    expect(other?.label).toBe(OTHER_LABEL);
    expect(other?.color).toBe(OTHER_COLOR);
    expect(other?.value).toBe(5000 + 4000 + 3000 + 2000 + 1000);
    expect(slices.reduce((sum, slice) => sum + slice.value, 0)).toBe(
      items(12).reduce((sum, item) => sum + item.cents, 0),
    );
  });

  it('ignores empty categories', () => {
    expect(toSlices([{ category: 'Nothing', cents: 0 }])).toEqual([]);
    expect(toSlices([])).toEqual([]);
  });
});

describe('toArcs', () => {
  it('returns nothing without data', () => {
    expect(toArcs([], 100, 20)).toEqual([]);
    expect(toArcs([{ label: 'Zero', value: 0, color: 'red' }], 100, 20)).toEqual([]);
  });

  it('returns one arc per slice with shares that add up to one', () => {
    const arcs = toArcs(toSlices(items(3)), 160, 24);
    expect(arcs).toHaveLength(3);
    expect(arcs.reduce((sum, arc) => sum + arc.fraction, 0)).toBeCloseTo(1, 10);
    expect(arcs[0]?.fraction).toBeCloseTo(0.5, 10);
    for (const arc of arcs) {
      expect(arc.path.startsWith('M')).toBe(true);
      expect(arc.path).not.toContain('NaN');
    }
  });

  it('draws a single slice as a closed ring', () => {
    const [arc] = toArcs([{ label: 'All', value: 500, color: 'red' }], 100, 20);
    expect(arc?.fraction).toBe(1);
    expect(arc?.path.match(/M/g)).toHaveLength(2);
    expect(arc?.path).not.toContain('NaN');
  });

  it('uses the large-arc flag for slices over half', () => {
    const [big] = toArcs(
      [
        { label: 'Big', value: 80, color: 'a' },
        { label: 'Small', value: 20, color: 'b' },
      ],
      100,
      20,
    );
    expect(big?.path).toMatch(/A50 50 0 1 1/);
  });
});

describe('percentLabel', () => {
  it('rounds and marks tiny shares', () => {
    expect(percentLabel(0.336)).toBe('34%');
    expect(percentLabel(0.004)).toBe('<1%');
    expect(percentLabel(0)).toBe('0%');
    expect(percentLabel(1)).toBe('100%');
  });
});
