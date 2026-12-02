type Slice = {
  label: string;
  value: number;
  color: string;
};

type Arc = Slice & {
  path: string;
  fraction: number;
};

type CategoryAmount = {
  category: string;
  cents: number;
};

const SERIES_COUNT = 8;
const OTHER_LABEL = 'Other';

/**
 * Colors of the chart slots in fixed order; the last slot is the neutral
 * "Other". They are CSS variables, so light and dark mode swap in one place.
 */
const seriesColor = (index: number): string => `var(--chart-${index + 1})`;
const OTHER_COLOR = 'var(--chart-other)';

/**
 * Ranks categories by amount, gives the biggest ones their own color and folds
 * the rest into "Other", so a chart never needs more colors than it can tell apart.
 */
const toSlices = (
  items: CategoryAmount[],
  maxSlices: number = SERIES_COUNT,
  otherLabel: string = OTHER_LABEL,
): Slice[] => {
  const ranked = items.filter(item => item.cents > 0).sort((a, b) => b.cents - a.cents);
  const named = ranked.length > maxSlices ? ranked.slice(0, maxSlices - 1) : ranked;
  const rest = ranked.slice(named.length);

  const slices: Slice[] = named.map((item, index) => ({
    label: item.category,
    value: item.cents,
    color: seriesColor(index),
  }));

  if (rest.length > 0) {
    slices.push({ label: otherLabel, value: rest.reduce((sum, item) => sum + item.cents, 0), color: OTHER_COLOR });
  }
  return slices;
};

const point = (cx: number, cy: number, radius: number, angle: number): [number, number] => [
  cx + radius * Math.cos(angle),
  cy + radius * Math.sin(angle),
];

/**
 * SVG path of one ring segment between two angles (radians, 0 at 3 o'clock).
 */
const ringSegment = (cx: number, cy: number, outer: number, inner: number, start: number, end: number): string => {
  const large = end - start > Math.PI ? 1 : 0;
  const [x1, y1] = point(cx, cy, outer, start);
  const [x2, y2] = point(cx, cy, outer, end);
  const [x3, y3] = point(cx, cy, inner, end);
  const [x4, y4] = point(cx, cy, inner, start);
  const f = (value: number) => value.toFixed(3);

  return `M${f(x1)} ${f(y1)} A${outer} ${outer} 0 ${large} 1 ${f(x2)} ${f(y2)} L${f(x3)} ${f(y3)} A${inner} ${inner} 0 ${large} 0 ${f(x4)} ${f(y4)} Z`;
};

/**
 * Ring segments for the slices, starting at 12 o'clock. A single slice
 * becomes a full ring (two half arcs, because one arc cannot close itself).
 */
const toArcs = (slices: Slice[], size: number, thickness: number): Arc[] => {
  const total = slices.reduce((sum, slice) => sum + slice.value, 0);
  if (total <= 0) {
    return [];
  }

  const center = size / 2;
  const outer = center;
  const inner = center - thickness;
  const gap = slices.length > 1 ? 0.012 : 0;
  let angle = -Math.PI / 2;

  return slices.map(slice => {
    const fraction = slice.value / total;
    const sweep = fraction * Math.PI * 2;
    const start = angle + gap;
    const end = Math.max(start, angle + sweep - gap);
    angle += sweep;

    const path =
      fraction >= 0.9999
        ? `${ringSegment(center, center, outer, inner, -Math.PI / 2, Math.PI / 2 - 0.0001)} ${ringSegment(center, center, outer, inner, Math.PI / 2, (3 * Math.PI) / 2 - 0.0001)}`
        : ringSegment(center, center, outer, inner, start, end);

    return { ...slice, path, fraction };
  });
};

/**
 * "34%" or "<1%" for a fraction between 0 and 1.
 */
const percentLabel = (fraction: number): string => {
  if (fraction > 0 && fraction < 0.01) {
    return '<1%';
  }
  return `${Math.round(fraction * 100)}%`;
};

export type { Arc, CategoryAmount, Slice };
export { OTHER_COLOR, OTHER_LABEL, percentLabel, SERIES_COUNT, seriesColor, toArcs, toSlices };
