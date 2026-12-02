import type { ReactNode } from 'react';

import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState } from 'react';

import type { Settings, SyncReport } from '@/services/tauri-bridge/types';

import { useLedgerChanged } from '@/hooks/UseLedgerChanged';
import { api, errorMessage } from '@/services/tauri-bridge/commands';

type SyncState = 'off' | 'idle' | 'syncing' | 'ok' | 'error';

type SyncValue = {
  state: SyncState;
  report: SyncReport | null;
  error: string | null;
  version: number;
  syncNow: () => Promise<void>;
};

const SyncContext = createContext<SyncValue | null>(null);

const AUTO_SYNC_DELAY_MS = 2000;
const PERIODIC_SYNC_MS = 60_000;

/**
 * Keeps this person's shared transactions in the sync folder up to date: once
 * at startup, whenever transactions change, every minute and on demand. A
 * failing sync (NAS offline) never blocks the app; it is reported and retried.
 * The every-minute sync is quiet and never mounts the share. `version`
 * increases after a sync that may have changed what screens show.
 */
const SyncProvider = ({ settings, children }: { settings: Settings; children: ReactNode }) => {
  const configured = settings.syncFolder !== '' && settings.personName !== '';
  const [state, setState] = useState<SyncState>(configured ? 'idle' : 'off');
  const [report, setReport] = useState<SyncReport | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [version, setVersion] = useState(0);
  const running = useRef<Promise<void> | null>(null);
  const revision = useRef<string | null>(null);
  const timer = useRef<number | undefined>(undefined);

  const run = useCallback(async (background: boolean) => {
    if (!background) {
      setState('syncing');
    }
    try {
      const result = await api.syncNow(background);
      setReport(result);
      setError(null);
      setState('ok');
      // A sync you asked for always reloads; the quiet one only on news.
      if (!background || result.revision !== revision.current) {
        setVersion(current => current + 1);
      }
      revision.current = result.revision;
    } catch (caught) {
      revision.current = null;
      setError(errorMessage(caught));
      setState('error');
    }
  }, []);

  const start = useCallback(
    async (background: boolean) => {
      if (!configured || (background && running.current)) {
        return;
      }
      // Wait for a sync in progress, so a change made meanwhile is not missed.
      if (running.current) {
        setState('syncing');
        while (running.current) {
          await running.current;
        }
      }
      running.current = run(background).finally(() => {
        running.current = null;
      });
      await running.current;
    },
    [configured, run],
  );

  const syncNow = useCallback(() => start(false), [start]);

  useEffect(() => {
    if (!configured) {
      return;
    }
    const interval = window.setInterval(() => start(true), PERIODIC_SYNC_MS);
    return () => window.clearInterval(interval);
  }, [configured, start]);

  const configKey = `${settings.syncFolder}|${settings.syncHost}|${settings.personName}`;

  useEffect(() => {
    void configKey;
    if (!configured) {
      setState('off');
      setError(null);
      return;
    }
    syncNow();
  }, [configured, configKey, syncNow]);

  useLedgerChanged(() => {
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(syncNow, AUTO_SYNC_DELAY_MS);
  });

  useEffect(() => () => window.clearTimeout(timer.current), []);

  const value = useMemo(() => ({ state, report, error, version, syncNow }), [state, report, error, version, syncNow]);
  return <SyncContext.Provider value={value}>{children}</SyncContext.Provider>;
};

/**
 * Sync status and `syncNow()`.
 */
const useSync = (): SyncValue => {
  const value = useContext(SyncContext);
  if (!value) {
    throw new Error('useSync must be used inside SyncProvider');
  }
  return value;
};

export type { SyncState };
export { SyncProvider, useSync };
