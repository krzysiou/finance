import styled from 'styled-components';

import { color, radius } from '@/app/theme/theme';

/** Always one row: the fields give up width rather than wrap. */
const Toolbar = styled.div`
  display: flex;
  gap: 10px;
  align-items: center;
  margin-bottom: 16px;

  > input {
    flex: 1 1 0;
    min-width: 130px;
  }

  /* Sized by the row, not by the text, so choosing a longer or shorter option
     never moves the other filters. */
  > [role="combobox"] {
    flex: 0 1 176px;
    min-width: 0;
  }

  /* Clear filters: an icon, as wide as the fields are tall. */
  > button:not([role="combobox"]) {
    flex: none;
    width: 34px;
    padding: 0;
  }
`;

const Pager = styled.div`
  display: flex;
  gap: 12px;
  align-items: center;
  justify-content: flex-end;
  margin-top: 14px;
  font-size: 12.5px;
  color: ${color.textMuted};

  /* Previous and Next are one width, wide enough for the Polish labels too. */
  button {
    width: 116px;
  }
`;

/** One line only, so every row has the same height. */
const Description = styled.div`
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  font-weight: 560;
  white-space: nowrap;
`;

/** One click shares or unshares a transaction: nothing is shared automatically. */
const ScopeDot = styled.button<{ $shared: boolean; $static?: boolean }>`
  display: inline-flex;
  gap: 6px;
  align-items: center;
  padding: 3px 8px 3px 6px;
  margin: -3px -6px;
  font: inherit;
  font-size: 12.5px;
  color: ${({ $shared }) => ($shared ? color.accentText : color.textMuted)};
  cursor: ${({ $static }) => ($static ? 'default' : 'pointer')};
  background: transparent;
  border: 0;
  border-radius: ${radius.pill};

  &:hover {
    background: ${({ $static }) => ($static ? 'transparent' : color.surfaceHover)};
  }

  &::before {
    width: 8px;
    height: 8px;
    content: "";
    background: ${({ $shared }) => ($shared ? color.accent : 'transparent')};
    border: 1.5px solid ${({ $shared }) => ($shared ? color.accent : color.textFaint)};
    border-radius: ${radius.pill};
  }
`;

const Notice = styled.div`
  margin-bottom: 14px;
`;

/** Who shared a transaction that is not yours: shown, never editable. */
const PersonTag = styled.span`
  display: block;
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
  font-size: 12.5px;
  font-weight: 600;
  white-space: nowrap;
`;

/** Where a row came from, quiet like the sharing status beside it. */
const Source = styled.span`
  font-size: 12.5px;
  color: ${color.textMuted};
`;

export { Description, Notice, Pager, PersonTag, ScopeDot, Source, Toolbar };
