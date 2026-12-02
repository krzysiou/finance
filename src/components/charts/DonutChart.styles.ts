import styled from 'styled-components';

import { color } from '@/app/theme/theme';

const Wrap = styled.div<{ $size: number }>`
  position: relative;
  flex-shrink: 0;
  width: ${({ $size }) => $size}px;
  height: ${({ $size }) => $size}px;

  svg {
    display: block;
    overflow: visible;
  }

  path {
    cursor: pointer;
    transform-origin: center;
    transition:
      opacity 0.15s ease,
      transform 0.15s ease;
  }

  path[data-dim="true"] {
    opacity: 0.35;
  }
`;

const Center = styled.div`
  position: absolute;
  inset: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
  align-items: center;
  justify-content: center;
  padding: 0 28px;
  text-align: center;
  pointer-events: none;
`;

const CenterLabel = styled.span`
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
  font-size: 11.5px;
  font-weight: 600;
  color: ${color.textMuted};
  white-space: nowrap;
`;

const CenterValue = styled.span`
  font-size: 17px;
  font-weight: 650;
  font-variant-numeric: tabular-nums;
  letter-spacing: -0.01em;
`;

const CenterHint = styled.span`
  font-size: 11.5px;
  color: ${color.textFaint};
`;

const EmptyRing = styled.circle`
  fill: none;
  stroke: ${color.border};
`;

export { Center, CenterHint, CenterLabel, CenterValue, EmptyRing, Wrap };
