import { useState } from 'react';

import type { TransactionKind } from '@/services/tauri-bridge/types';

import { Button } from '@/components/ui-kit/Button.styles';
import { DatePicker } from '@/components/ui-kit/DatePicker';
import { Dialog } from '@/components/ui-kit/Dialog';
import { DialogActions } from '@/components/ui-kit/Dialog.styles';
import { Dropdown } from '@/components/ui-kit/Dropdown';
import { ErrorBanner } from '@/components/ui-kit/Feedback';
import { CheckRow, Field, FieldLabel, Input, Segmented } from '@/components/ui-kit/Form.styles';
import { Stack } from '@/components/ui-kit/Layout.styles';
import { useResource } from '@/hooks/UseResource';
import { useI18n } from '@/i18n/I18n';
import { api, errorMessage } from '@/services/tauri-bridge/commands';
import { todayIso } from '@/utils/dates';
import { parseAmount } from '@/utils/money';

type Props = {
  onClose: () => void;
  onAdded: () => void;
};

const FALLBACK = { expense: 'Inne wydatki', income: 'Inne wpływy' } as const;

/**
 * Types in one transaction that no statement holds, such as a cash payment.
 */
const AddTransactionDialog = ({ onClose, onAdded }: Props) => {
  const { t, category: categoryName } = useI18n();
  const categories = useResource('categories', api.listCategories);
  const [kind, setKind] = useState<TransactionKind>('expense');
  const [date, setDate] = useState(todayIso);
  const [amount, setAmount] = useState('');
  const [category, setCategory] = useState<string>(FALLBACK.expense);
  const [description, setDescription] = useState('');
  const [shared, setShared] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const cents = parseAmount(amount);
  const options = (categories.data ?? []).filter(item => item.kind === kind || item.kind === 'internal');
  const ready = cents !== null && description.trim() !== '';

  const chooseKind = (next: TransactionKind) => {
    if (next !== kind) {
      setKind(next);
      setCategory(FALLBACK[next]);
    }
  };

  const add = async () => {
    if (!ready || busy) {
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await api.addTransaction({
        date,
        amountCents: kind === 'expense' ? -cents : cents,
        description,
        category,
        shared,
      });
      onAdded();
    } catch (caught) {
      setError(errorMessage(caught));
      setBusy(false);
    }
  };

  return (
    <Dialog title={t('add.title')} onClose={onClose}>
      <form
        onSubmit={event => {
          event.preventDefault();
          add();
        }}
      >
        <Stack $gap={16}>
          <Segmented>
            <button type="button" aria-pressed={kind === 'expense'} onClick={() => chooseKind('expense')}>
              {t('add.expense')}
            </button>
            <button type="button" aria-pressed={kind === 'income'} onClick={() => chooseKind('income')}>
              {t('add.income')}
            </button>
          </Segmented>

          <Field>
            <FieldLabel>{t('add.amount')}</FieldLabel>
            <Input
              autoFocus
              inputMode="decimal"
              placeholder="0,00"
              aria-label={t('add.amount')}
              value={amount}
              onChange={event => setAmount(event.target.value)}
            />
          </Field>

          <Field>
            <FieldLabel>{t('transactions.date')}</FieldLabel>
            <DatePicker value={date} onChange={setDate} ariaLabel={t('transactions.date')} />
          </Field>

          <Field>
            <FieldLabel>{t('edit.category')}</FieldLabel>
            <Dropdown
              value={category}
              onChange={setCategory}
              ariaLabel={t('edit.category')}
              options={options.map(item => ({ value: item.name, label: categoryName(item.name) }))}
            />
          </Field>

          <Field>
            <FieldLabel>{t('edit.description')}</FieldLabel>
            <Input
              maxLength={200}
              aria-label={t('edit.description')}
              value={description}
              onChange={event => setDescription(event.target.value)}
            />
          </Field>

          <CheckRow>
            <input type="checkbox" checked={shared} onChange={event => setShared(event.target.checked)} />
            {t('add.shared')}
          </CheckRow>

          {error ? <ErrorBanner>{error}</ErrorBanner> : null}

          <DialogActions>
            <Button type="button" $variant="ghost" onClick={onClose}>
              {t('common.cancel')}
            </Button>
            <Button type="submit" $variant="primary" disabled={busy || !ready}>
              {t('common.add')}
            </Button>
          </DialogActions>
        </Stack>
      </form>
    </Dialog>
  );
};

export { AddTransactionDialog };
