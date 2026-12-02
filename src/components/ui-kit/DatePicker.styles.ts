import styled from 'styled-components';

import { color, ease, radius, rise, shadow } from '@/app/theme/theme';

const DateTrigger = styled.button.attrs({ type: 'button' })`
  display: flex;
  gap: 8px;
  align-items: center;
  justify-content: space-between;
  width: 100%;
  height: 34px;
  padding: 0 10px;
  font-variant-numeric: tabular-nums;
  color: ${color.text};
  text-align: left;
  cursor: pointer;
  background: ${color.surface};
  border: 1px solid ${color.borderStrong};
  border-radius: ${radius.sm};
  transition: border-color 0.12s ${ease}, background-color 0.12s ${ease}, box-shadow 0.12s ${ease};

  &:hover {
    background: ${color.surfaceHover};
  }

  &:focus-visible {
    outline: none;
    border-color: ${color.accent};
    box-shadow: 0 0 0 3px ${color.accentSoft};
  }

  &[aria-expanded="true"] {
    border-color: ${color.accent};
  }

  svg {
    flex-shrink: 0;
    color: ${color.textFaint};
  }
`;

const Calendar = styled.div`
  position: fixed;
  z-index: 100;
  display: flex;
  flex-direction: column;
  gap: 8px;
  width: 276px;
  padding: 10px;
  background: ${color.surface};
  border: 1px solid ${color.borderStrong};
  border-radius: ${radius.md};
  box-shadow: ${shadow.lg};
  animation: ${rise} 0.12s ${ease};
`;

const Head = styled.div`
  display: flex;
  align-items: center;

  strong {
    flex: 1;
    font-size: 13.5px;
    font-weight: 600;
    text-align: center;
  }

  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    color: ${color.textMuted};
    background: transparent;
    border: 0;
    border-radius: ${radius.sm};
  }

  button:hover {
    color: ${color.text};
    background: ${color.surfaceHover};
  }
`;

const Days = styled.div`
  display: grid;
  grid-template-columns: repeat(7, 1fr);
  gap: 2px;
  text-align: center;
`;

const Weekday = styled.span`
  padding: 2px 0;
  font-size: 11.5px;
  font-weight: 600;
  color: ${color.textFaint};
`;

const Day = styled.button.attrs({ type: 'button' })<{ $outside: boolean; $today: boolean }>`
  height: 32px;
  padding: 0;
  font-size: 13px;
  font-weight: ${({ $today }) => ($today ? 700 : 'inherit')};
  font-variant-numeric: tabular-nums;
  color: ${({ $outside, $today }) => ($today ? color.accentText : $outside ? color.textFaint : color.text)};
  cursor: pointer;
  background: transparent;
  border: 1px solid transparent;
  border-radius: ${radius.sm};

  &:hover,
  &[data-active="true"] {
    background: ${color.surfaceHover};
  }

  &[data-active="true"] {
    border-color: ${color.borderStrong};
  }

  &[aria-selected="true"] {
    font-weight: 600;
    color: ${color.onAccent};
    background: ${color.accent};
    border-color: ${color.accent};
  }
`;

const TodayButton = styled.button.attrs({ type: 'button' })`
  align-self: center;
  padding: 4px 12px;
  font-size: 12.5px;
  font-weight: 600;
  color: ${color.accentText};
  background: transparent;
  border: 0;
  border-radius: ${radius.sm};

  &:hover {
    background: ${color.accentSoft};
  }
`;

export { Calendar, DateTrigger, Day, Days, Head, TodayButton, Weekday };
