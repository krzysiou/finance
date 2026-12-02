import styled from 'styled-components';

import { color, density, radius, shadow } from '@/app/theme/theme';

const TableCard = styled.div`
  overflow: hidden;
  background: ${color.surface};
  border: 1px solid ${color.border};
  border-radius: ${radius.lg};
  box-shadow: ${shadow.sm};
`;

/**
 * `$fixed` keeps the column widths set by a `<colgroup>`, so the columns stay
 * put whatever the rows contain (a search with few results, a short category).
 */
const Table = styled.table<{ $fixed?: boolean }>`
  width: 100%;
  font-size: 13.5px;
  table-layout: ${({ $fixed }) => ($fixed ? 'fixed' : 'auto')};
  border-collapse: collapse;

  th {
    padding: 10px 16px;
    font-size: 11.5px;
    font-weight: 650;
    color: ${color.textMuted};
    text-align: left;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    background: ${color.surface2};
    border-bottom: 1px solid ${color.border};
  }

  td {
    padding: ${density.rowY} 16px;
    vertical-align: middle;
    border-bottom: 1px solid ${color.border};
  }

  tbody tr:last-child td {
    border-bottom: 0;
  }

  .num {
    font-variant-numeric: tabular-nums;
    text-align: right;
    white-space: nowrap;
  }

  .nowrap {
    white-space: nowrap;
  }

  .muted {
    color: ${color.textMuted};
  }

  .wide {
    width: 100%;
    max-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
`;

const ClickableRow = styled.tr<{ $readonly?: boolean }>`
  cursor: ${({ $readonly }) => ($readonly ? 'default' : 'pointer')};
  transition: background-color 0.12s ease;

  &:hover {
    background: ${color.surfaceHover};
  }
`;

const Swatch = styled.span<{ $color: string }>`
  display: inline-block;
  flex-shrink: 0;
  width: 10px;
  height: 10px;
  background: ${({ $color }) => $color};
  border-radius: 3px;
`;

export { ClickableRow, Swatch, Table, TableCard };
