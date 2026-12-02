import { useEffect, useRef } from 'react';
import { listen } from '@tauri-apps/api/event';

import { LEDGER_CHANGED } from '@/services/tauri-bridge/events';

/**
 * Calls `handler` whenever the backend reports that transactions, uploads or
 * categories changed.
 */
const useLedgerChanged = (handler: () => void): void => {
  const handlerRef = useRef(handler);
  handlerRef.current = handler;

  useEffect(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;
    listen(LEDGER_CHANGED, () => handlerRef.current()).then(stop => {
      if (disposed) {
        stop();
      } else {
        unlisten = stop;
      }
    });
    return () => {
      disposed = true;
      unlisten?.();
    };
  }, []);
};

export { useLedgerChanged };
