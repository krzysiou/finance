import styled from 'styled-components';

import { color, ease, radius } from '@/app/theme/theme';

const DropZone = styled.button.attrs({ type: 'button' })`
  display: flex;
  flex-direction: column;
  gap: 6px;
  align-items: center;
  justify-content: center;
  width: 100%;
  padding: 34px 20px;
  margin-bottom: 20px;
  color: ${color.textMuted};
  background: ${color.surface};
  border: 1.5px dashed ${color.borderStrong};
  border-radius: ${radius.lg};
  transition:
    border-color 0.15s ${ease},
    background-color 0.15s ${ease};

  &:hover:not(:disabled) {
    color: ${color.accentText};
    background: ${color.accentSoft};
    border-color: ${color.accent};
  }

  strong {
    font-size: 15px;
    color: ${color.text};
  }

  small {
    margin-top: 6px;
    font-size: 12px;
    opacity: 0.8;
  }
`;

const Results = styled.div`
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin-bottom: 20px;
`;

const Actions = styled.div`
  display: flex;
  gap: 2px;
  justify-content: flex-end;
`;

/** File name and bank badge on one centered line; the name shrinks first. */
const FileCell = styled.div`
  display: flex;
  gap: 8px;
  align-items: center;
  min-width: 0;

  strong {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  > span {
    flex-shrink: 0;
    line-height: 1.4;
  }
`;

export { Actions, DropZone, FileCell, Results };
