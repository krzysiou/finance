import type { ReactNode } from 'react';

import { createContext, useCallback, useContext, useMemo, useState } from 'react';
import { open } from '@tauri-apps/plugin-dialog';

import type { ImportOutcome } from '@/services/tauri-bridge/types';

import { useI18n } from '@/i18n/I18n';
import { api, errorMessage } from '@/services/tauri-bridge/commands';

type ImportsValue = {
  importing: boolean;
  outcomes: ImportOutcome[] | null;
  failure: string | null;
  importFiles: (paths: string[]) => Promise<void>;
  chooseFiles: () => Promise<void>;
  dismiss: () => void;
};

const ImportsContext = createContext<ImportsValue | null>(null);

const isCsv = (path: string): boolean => path.toLowerCase().endsWith('.csv');

/**
 * Uploads statement files and keeps the result of the last upload so the
 * screens can show what happened.
 */
const ImportsProvider = ({ children }: { children: ReactNode }) => {
  const { t } = useI18n();
  const [importing, setImporting] = useState(false);
  const [outcomes, setOutcomes] = useState<ImportOutcome[] | null>(null);
  const [failure, setFailure] = useState<string | null>(null);

  const importFiles = useCallback(
    async (paths: string[]) => {
      const files = paths.filter(isCsv);
      setFailure(null);
      if (files.length === 0) {
        setOutcomes(null);
        setFailure(t('uploads.onlyCsv'));
        return;
      }

      setImporting(true);
      try {
        setOutcomes(await api.importFiles(files));
      } catch (caught) {
        setOutcomes(null);
        setFailure(errorMessage(caught));
      } finally {
        setImporting(false);
      }
    },
    [t],
  );

  const chooseFiles = useCallback(async () => {
    const picked = await open({
      multiple: true,
      directory: false,
      filters: [{ name: t('uploads.dialogFilter'), extensions: ['csv', 'CSV'] }],
    });
    if (picked) {
      await importFiles(Array.isArray(picked) ? picked : [picked]);
    }
  }, [importFiles, t]);

  const dismiss = useCallback(() => {
    setOutcomes(null);
    setFailure(null);
  }, []);

  const value = useMemo(
    () => ({ importing, outcomes, failure, importFiles, chooseFiles, dismiss }),
    [importing, outcomes, failure, importFiles, chooseFiles, dismiss],
  );
  return <ImportsContext.Provider value={value}>{children}</ImportsContext.Provider>;
};

/**
 * Upload state and actions.
 */
const useImports = (): ImportsValue => {
  const value = useContext(ImportsContext);
  if (!value) {
    throw new Error('useImports must be used inside ImportsProvider');
  }
  return value;
};

export { ImportsProvider, useImports };
