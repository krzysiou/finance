import styled from 'styled-components';

import { color, radius } from '@/app/theme/theme';

const Callout = styled.div<{ $even?: boolean }>`
  display: flex;
  flex-wrap: wrap;
  gap: 4px 16px;
  align-items: baseline;
  justify-content: space-between;
  margin-bottom: 18px;
  color: ${({ $even }) => ($even ? color.textMuted : color.accentText)};

  .headline {
    font-size: 15px;
  }

  .amount {
    font-size: 22px;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    letter-spacing: -0.02em;
  }

  .note {
    flex-basis: 100%;
    font-size: 12.5px;
    color: ${color.textMuted};
  }
`;

const SplitBar = styled.div`
  display: flex;
  gap: 2px;
  height: 12px;
  margin-bottom: 8px;
  overflow: hidden;
  border-radius: 6px;
`;

const Segment = styled.div<{ $color: string }>`
  min-width: 3px;
  background: ${({ $color }) => $color};
  transition: width 0.4s cubic-bezier(0.2, 0.7, 0.2, 1);
`;

const People = styled.ul`
  display: flex;
  flex-direction: column;
  padding: 0;
  margin: 0;
  list-style: none;
`;

const PersonRow = styled.li`
  display: grid;
  grid-template-columns: 10px minmax(0, 1fr) auto 52px 148px;
  gap: 12px;
  align-items: center;
  padding: 10px 0;
  border-top: 1px solid ${color.border};

  &:first-child {
    border-top: 0;
  }

  .who {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    font-weight: 600;
    white-space: nowrap;
  }

  .meta {
    font-size: 12.5px;
    color: ${color.textMuted};
  }

  .paid {
    font-size: 17px;
    font-weight: 650;
    font-variant-numeric: tabular-nums;
    text-align: right;
    white-space: nowrap;
  }

  .share {
    font-size: 12.5px;
    font-variant-numeric: tabular-nums;
    color: ${color.textMuted};
    text-align: right;
  }
`;

const Dot = styled.span<{ $color: string }>`
  width: 10px;
  height: 10px;
  background: ${({ $color }) => $color};
  border-radius: 3px;
`;

const Balance = styled.span<{ $tone: 'owed' | 'owes' | 'even' }>`
  justify-self: end;
  padding: 3px 10px;
  font-size: 12.5px;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  color: ${({ $tone }) => ($tone === 'owed' ? color.accentText : $tone === 'owes' ? color.expense : color.textMuted)};
  white-space: nowrap;
  background: ${({ $tone }) => ($tone === 'owed' ? color.accentSoft : $tone === 'owes' ? color.dangerSoft : color.surfaceHover)};
  border-radius: ${radius.pill};
`;

export { Balance, Callout, Dot, People, PersonRow, Segment, SplitBar };
