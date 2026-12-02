import styled from 'styled-components';

import { color, radius, shadow } from '@/app/theme/theme';

const Picker = styled.div`
  display: inline-flex;
  align-items: center;
  background: ${color.surface};
  border: 1px solid ${color.borderStrong};
  border-radius: ${radius.sm};
  box-shadow: ${shadow.sm};

  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 32px;
    height: 32px;
    color: ${color.textMuted};
    background: transparent;
    border: 0;
  }

  button:first-child {
    border-radius: 7px 0 0 7px;
  }

  button:last-child {
    border-radius: 0 7px 7px 0;
  }

  button:hover:not(:disabled) {
    color: ${color.text};
    background: ${color.surfaceHover};
  }

  /* Fixed width, wide enough for the longest month name in either language,
     so picking another month never moves the controls around it. */
  [role="combobox"] {
    width: 15ch;
    color: ${color.text};
  }
`;

export { Picker };
