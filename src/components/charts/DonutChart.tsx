import type { Slice } from '@/utils/charts';

import { Center, CenterHint, CenterLabel, CenterValue, EmptyRing, Wrap } from '@/components/charts/DonutChart.styles';
import { percentLabel, toArcs } from '@/utils/charts';
import { formatMoney } from '@/utils/money';

type Props = {
  slices: Slice[];
  title: string;
  active: number | null;
  onActive: (index: number | null) => void;
  onSelect?: (index: number) => void;
  size?: number;
};

const THICKNESS = 26;

/**
 * Ring chart of slices. Hovering a slice (or its row in the legend, through
 * `active`) dims the rest and shows its amount and share in the middle; at
 * rest the middle shows the total.
 */
const DonutChart = ({ slices, title, active, onActive, onSelect, size = 176 }: Props) => {
  const arcs = toArcs(slices, size, THICKNESS);
  const total = slices.reduce((sum, slice) => sum + slice.value, 0);
  const current = active === null ? undefined : arcs[active];

  return (
    <Wrap $size={size}>
      <svg width={size} height={size} viewBox={`0 0 ${size} ${size}`} role="img" aria-label={title}>
        <title>{title}</title>
        {arcs.length === 0 ? (
          <EmptyRing cx={size / 2} cy={size / 2} r={size / 2 - THICKNESS / 2} strokeWidth={THICKNESS} />
        ) : (
          arcs.map((arc, index) => (
            // biome-ignore lint/a11y/noStaticElementInteractions: the legend rows are the keyboard path to the same action
            <path
              key={arc.label}
              d={arc.path}
              fill={arc.color}
              data-dim={active !== null && active !== index}
              onMouseEnter={() => onActive(index)}
              onMouseLeave={() => onActive(null)}
              onClick={() => onSelect?.(index)}
            >
              <title>{`${arc.label}: ${formatMoney(arc.value)} (${percentLabel(arc.fraction)})`}</title>
            </path>
          ))
        )}
      </svg>

      <Center>
        {current ? (
          <>
            <CenterLabel>{current.label}</CenterLabel>
            <CenterValue>{formatMoney(current.value)}</CenterValue>
            <CenterHint>{percentLabel(current.fraction)}</CenterHint>
          </>
        ) : (
          <>
            <CenterLabel>{title}</CenterLabel>
            <CenterValue>{formatMoney(total)}</CenterValue>
          </>
        )}
      </Center>
    </Wrap>
  );
};

export { DonutChart };
