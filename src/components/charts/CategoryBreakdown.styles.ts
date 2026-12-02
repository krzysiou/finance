import styled from 'styled-components';

import { color, radius } from '@/app/theme/theme';

const Container = styled.div`
  container-type: inline-size;
`;

const Layout = styled.div`
  display: flex;
  flex-direction: column;
  gap: 18px;
  align-items: center;
  justify-content: center;

  @container (min-width: 600px) {
    flex-direction: row;
    gap: 28px;
  }
`;

/** The right end of the card head: the count and the collapse chevron. */
const HeadEnd = styled.div`
  display: flex;
  gap: 6px;
  align-items: center;

  /* The chevron must not make the head taller than its title. */
  margin: -6px -6px -6px 0;
`;

const Legend = styled.ul`
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 2px;
  width: 100%;
  min-width: 0;
  padding: 0;
  margin: 0;
  list-style: none;
`;

const LegendRow = styled.button.attrs({ type: 'button' })<{ $active: boolean }>`
  display: grid;
  grid-template-columns: 10px minmax(0, 1fr) auto 44px;
  gap: 10px;
  align-items: center;
  width: 100%;
  padding: 5px 8px;
  font: inherit;
  font-size: 13px;
  color: inherit;
  text-align: left;
  cursor: pointer;
  background: ${({ $active }) => ($active ? color.surfaceHover : 'transparent')};
  border: 0;
  border-radius: ${radius.sm};

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .amount {
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .share {
    font-size: 12px;
    font-variant-numeric: tabular-nums;
    color: ${color.textMuted};
    text-align: right;
  }
`;

const Empty = styled.p`
  flex: 1;
  padding: 24px 0;
  font-size: 13px;
  color: ${color.textFaint};
  text-align: center;
`;

export { Container, Empty, HeadEnd, Layout, Legend, LegendRow };
