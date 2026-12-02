import styled from 'styled-components';

import { color, ease, radius, rise, shadow } from '@/app/theme/theme';

const Wrap = styled.div`
  display: flex;
  align-items: center;
  justify-content: center;
  height: 100%;
  padding: 32px;
`;

const Panel = styled.div`
  display: flex;
  flex-direction: column;
  gap: 24px;
  width: min(520px, 100%);
  padding: 36px;
  background: ${color.surface};
  border: 1px solid ${color.border};
  border-radius: 20px;
  box-shadow: ${shadow.md};
  animation: ${rise} 0.3s ${ease};

  header {
    display: flex;
    flex-direction: column;
    gap: 8px;
    align-items: flex-start;
  }

  header img {
    width: 52px;
    height: 52px;
  }

  header p {
    color: ${color.textMuted};
  }
`;

const BankGrid = styled.div`
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 10px;
`;

const BankCard = styled.button.attrs({ type: 'button' })<{ $selected: boolean }>`
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 14px 16px;
  text-align: left;
  background: ${({ $selected }) => ($selected ? color.accentSoft : color.surface)};
  border: 1.5px solid ${({ $selected }) => ($selected ? color.accent : color.borderStrong)};
  border-radius: ${radius.md};

  strong {
    font-size: 15px;
  }

  span {
    font-size: 12.5px;
    color: ${color.textMuted};
  }
`;

export { BankCard, BankGrid, Panel, Wrap };
