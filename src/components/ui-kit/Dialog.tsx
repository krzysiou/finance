import type { ReactNode } from 'react';

import { useEffect } from 'react';

import { Backdrop, DialogHead, Panel } from '@/components/ui-kit/Dialog.styles';

type Props = {
  title: string;
  subtitle?: string;
  onClose: () => void;
  children: ReactNode;
};

/**
 * Centered modal. Clicking the backdrop or pressing Escape closes it.
 */
const Dialog = ({ title, subtitle, onClose, children }: Props) => {
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        onClose();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onClose]);

  return (
    <Backdrop onMouseDown={event => event.target === event.currentTarget && onClose()}>
      <Panel role="dialog" aria-modal="true" aria-label={title}>
        <DialogHead>
          <h2>{title}</h2>
          {subtitle ? <p>{subtitle}</p> : null}
        </DialogHead>
        {children}
      </Panel>
    </Backdrop>
  );
};

export { Dialog };
