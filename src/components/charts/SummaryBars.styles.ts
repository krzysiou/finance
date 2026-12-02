import styled from 'styled-components';

import { color } from '@/app/theme/theme';

const Bars = styled.div`
  display: flex;
  flex-direction: column;
  gap: 14px;
`;

const BarRow = styled.div`
  display: grid;
  grid-template-columns: 84px minmax(0, 1fr) 118px;
  gap: 14px;
  align-items: center;
  font-size: 13px;

  .label {
    font-weight: 600;
    color: ${color.textMuted};
  }

  .value {
    font-weight: 650;
    font-variant-numeric: tabular-nums;
    text-align: right;
    white-space: nowrap;
  }
`;

const Track = styled.div`
  height: 14px;
  overflow: hidden;
  background: ${color.surfaceHover};
  border-radius: 7px;
`;

const Fill = styled.div<{ $color: string }>`
  min-width: 2px;
  height: 100%;
  background: ${({ $color }) => $color};
  border-radius: 0 7px 7px 0;
  transition: width 0.4s cubic-bezier(0.2, 0.7, 0.2, 1);
`;

export { BarRow, Bars, Fill, Track };
