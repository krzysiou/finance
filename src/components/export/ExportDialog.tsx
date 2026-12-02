import { useState } from 'react';
import { save } from '@tauri-apps/plugin-dialog';

import type { TransactionFilter } from '@/services/tauri-bridge/types';

import { Button } from '@/components/ui-kit/Button.styles';
import { Dialog } from '@/components/ui-kit/Dialog';
import { DialogActions } from '@/components/ui-kit/Dialog.styles';
import { ErrorBanner, SuccessBanner } from '@/components/ui-kit/Feedback';
import { Stack } from '@/components/ui-kit/Layout.styles';
import { useI18n } from '@/i18n/I18n';
import { api, errorMessage } from '@/services/tauri-bridge/commands';

type Props = {
  filter: TransactionFilter;
  count: number;
  suggestedName: string;
  onClose: () => void;
};

/**
 * Exports transactions as a CSV laid out like the shared spreadsheet:
 * date, type, category, amount, person, shared, description.
 */
const ExportDialog = ({ filter, count, suggestedName, onClose }: Props) => {
  const { t, tn } = useI18n();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [written, setWritten] = useState<number | null>(null);

  const run = async () => {
    setError(null);
    const destination = await save({
      defaultPath: suggestedName,
      filters: [{ name: 'CSV', extensions: ['csv'] }],
    });
    if (!destination) {
      return;
    }

    setBusy(true);
    try {
      setWritten(await api.exportTransactions({ ...filter, limit: undefined, offset: undefined }, destination));
    } catch (caught) {
      setError(errorMessage(caught));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Dialog
      title={t('export.title')}
      subtitle={t('export.subtitle', { count: tn('transactions.count', count) })}
      onClose={onClose}
    >
      {error || written !== null ? (
        <Stack $gap={10}>
          {error ? <ErrorBanner>{error}</ErrorBanner> : null}
          {written !== null ? (
            <SuccessBanner>{t('export.done', { count: tn('transactions.count', written) })}</SuccessBanner>
          ) : null}
        </Stack>
      ) : null}
      <DialogActions>
        <Button $variant="ghost" onClick={onClose}>
          {written === null ? t('common.cancel') : t('common.done')}
        </Button>
        <Button $variant="primary" disabled={busy || count === 0} onClick={run}>
          {t('export.run')}
        </Button>
      </DialogActions>
    </Dialog>
  );
};

export { ExportDialog };
