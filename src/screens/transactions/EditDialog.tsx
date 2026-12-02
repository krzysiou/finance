import { useState } from 'react';

import type { Category, Transaction, TransactionPatch, UpdateResult } from '@/services/tauri-bridge/types';

import { Button } from '@/components/ui-kit/Button.styles';
import { ConfirmDialog } from '@/components/ui-kit/ConfirmDialog';
import { Dialog } from '@/components/ui-kit/Dialog';
import { DialogActions, Spread } from '@/components/ui-kit/Dialog.styles';
import { Dropdown } from '@/components/ui-kit/Dropdown';
import { ErrorBanner } from '@/components/ui-kit/Feedback';
import { Field, FieldLabel, Input } from '@/components/ui-kit/Form.styles';
import { Stack } from '@/components/ui-kit/Layout.styles';
import { Text } from '@/components/ui-kit/Text.styles';
import { useI18n } from '@/i18n/I18n';
import { api, errorMessage } from '@/services/tauri-bridge/commands';
import { longDate } from '@/utils/dates';
import { formatSigned } from '@/utils/money';

type Props = {
  transaction: Transaction;
  categories: Category[];
  /** Where the transaction came from, as a sentence. */
  source: string;
  onClose: () => void;
  onSaved: (result: UpdateResult) => void;
  onDeleted: () => void;
};

/**
 * Edits one transaction: description, category and whether it is shared.
 * A new category can be applied to every similar transaction at once. Sharing
 * is always chosen per transaction.
 */
const EditDialog = ({ transaction, categories, source, onClose, onSaved, onDeleted }: Props) => {
  const { t, category: categoryName } = useI18n();
  const [description, setDescription] = useState(transaction.description);
  const [category, setCategory] = useState(transaction.category);
  const [busy, setBusy] = useState(false);
  const [confirming, setConfirming] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const kind = transaction.amountCents < 0 ? 'expense' : 'income';
  const options = categories.filter(item => item.kind === kind || item.kind === 'internal');
  const categoryChanged = category !== transaction.category;
  const changed = categoryChanged || description.trim() !== transaction.description;

  const save = async () => {
    const patch: TransactionPatch = {};
    if (description.trim() !== transaction.description) {
      patch.description = description;
    }
    if (category !== transaction.category) {
      patch.category = category;
    }

    setBusy(true);
    setError(null);
    try {
      onSaved(await api.updateTransaction(transaction.id, patch, patch.category !== undefined));
    } catch (caught) {
      setError(errorMessage(caught));
      setBusy(false);
    }
  };

  const remove = async () => {
    try {
      await api.deleteTransaction(transaction.id);
      onDeleted();
    } catch (caught) {
      setError(errorMessage(caught));
      setConfirming(false);
    }
  };

  // Shown instead of the editor, not on top of it, so Escape and Cancel go back
  // one step and keep what was typed.
  if (confirming) {
    return (
      <ConfirmDialog
        title={t('edit.deleteHeading')}
        message={`${transaction.description} · ${formatSigned(transaction.amountCents)} · ${longDate(transaction.date)}`}
        confirmLabel={t('common.delete')}
        onConfirm={remove}
        onClose={() => setConfirming(false)}
      />
    );
  }

  return (
    <Dialog
      title={formatSigned(transaction.amountCents)}
      subtitle={`${longDate(transaction.date)} · ${source}`}
      onClose={onClose}
    >
      <Stack $gap={16}>
        <Field>
          <FieldLabel>{t('edit.description')}</FieldLabel>
          <Input value={description} onChange={event => setDescription(event.target.value)} />
          {!transaction.manual && transaction.rawDescription !== transaction.description ? (
            <Text $tone="faint" $size="sm" title={transaction.rawDescription}>
              {t('edit.bankText', { text: transaction.rawDescription })}
            </Text>
          ) : null}
        </Field>

        <Field>
          <FieldLabel>{t('edit.category')}</FieldLabel>
          <Dropdown
            value={category}
            onChange={setCategory}
            ariaLabel={t('edit.category')}
            options={options.map(item => ({ value: item.name, label: categoryName(item.name) }))}
          />
          {categoryChanged ? (
            <Text $tone="faint" $size="sm">
              {t('edit.similarNote')}
            </Text>
          ) : null}
        </Field>

        {error ? <ErrorBanner>{error}</ErrorBanner> : null}
      </Stack>

      <DialogActions>
        <Spread>
          <Button $variant="danger" $size="sm" onClick={() => setConfirming(true)}>
            {t('common.delete')}
          </Button>
        </Spread>
        <Button $variant="ghost" onClick={onClose}>
          {t('common.cancel')}
        </Button>
        <Button $variant="primary" disabled={busy || description.trim() === '' || !changed} onClick={save}>
          {t('common.save')}
        </Button>
      </DialogActions>
    </Dialog>
  );
};

export { EditDialog };
