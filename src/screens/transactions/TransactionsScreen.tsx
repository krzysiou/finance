import { useMemo, useState } from 'react';
import { ChevronLeft, ChevronRight, Download, FilterX, Search } from 'lucide-react';

import type { Transaction, TransactionFilter, TransactionKind } from '@/services/tauri-bridge/types';

import { useNavigation } from '@/app/state/Navigation';
import { useSync } from '@/app/state/Sync';
import { ExportDialog } from '@/components/export/ExportDialog';
import { Button } from '@/components/ui-kit/Button.styles';
import { Dropdown } from '@/components/ui-kit/Dropdown';
import { EmptyState, ErrorBanner, InfoBanner } from '@/components/ui-kit/Feedback';
import { Input } from '@/components/ui-kit/Form.styles';
import { Page, PageHeader, Row } from '@/components/ui-kit/Layout.styles';
import { ScopeToggle } from '@/components/ui-kit/ScopeToggle';
import { ClickableRow, Table, TableCard } from '@/components/ui-kit/Table.styles';
import { Money } from '@/components/ui-kit/Text.styles';
import { useDebouncedValue } from '@/hooks/UseDebouncedValue';
import { useLedgerChanged } from '@/hooks/UseLedgerChanged';
import { useResource } from '@/hooks/UseResource';
import { useI18n } from '@/i18n/I18n';
import { EditDialog } from '@/screens/transactions/EditDialog';
import {
  Description,
  Notice,
  Pager,
  PersonTag,
  ScopeDot,
  Source,
  Toolbar,
} from '@/screens/transactions/TransactionsScreen.styles';
import { api, errorMessage } from '@/services/tauri-bridge/commands';
import { longDate, monthKey, monthLabel, monthRange, parseMonth } from '@/utils/dates';
import { exportFileName } from '@/utils/display-format';
import { formatSigned } from '@/utils/money';

const PAGE_SIZE = 100;

/** Filters to start with, e.g. when arriving from a chart. */
type Initial = {
  category?: string;
  month?: string;
  mode?: 'shared';
};

type Props = {
  importId?: number;
  /** Your name from Settings, shown on your rows next to other people's. */
  personName?: string;
  initial?: Initial;
};

type Scope = '' | 'shared' | 'personal';
type ViewMode = 'personal' | 'shared';

/**
 * Every transaction from every upload in one list, with search, filters,
 * editing and export.
 */
const TransactionsScreen = ({ importId, initial, personName = '' }: Props) => {
  const { t, tn, category: categoryName } = useI18n();
  const { navigate } = useNavigation();
  const sync = useSync();
  const sharingOn = sync.state !== 'off';

  const [search, setSearch] = useState('');
  const [month, setMonth] = useState(initial?.month ?? '');
  const [kind, setKind] = useState<TransactionKind | ''>('');
  const [category, setCategory] = useState(initial?.category ?? '');
  const [scope, setScope] = useState<Scope>('');
  const [view, setView] = useState<ViewMode>(initial?.mode ?? 'personal');
  const [person, setPerson] = useState('');
  const shared = sharingOn && importId === undefined && view === 'shared';
  const [offset, setOffset] = useState(0);
  const [editing, setEditing] = useState<Transaction | null>(null);
  const [exporting, setExporting] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const debouncedSearch = useDebouncedValue(search);

  const filter = useMemo<TransactionFilter>(() => {
    const parsed = parseMonth(month);
    const range = parsed ? monthRange(parsed) : {};
    return {
      ...range,
      kind: kind || undefined,
      category: category || undefined,
      search: debouncedSearch.trim() || undefined,
      importId,
      // The shared view lists what everybody shared; the personal one lists
      // your own transactions, shared or not.
      shared: shared ? true : scope === '' ? undefined : scope === 'shared',
      includeOthers: shared ? true : undefined,
      person: shared && person ? person : undefined,
    };
  }, [month, kind, category, debouncedSearch, scope, importId, shared, person]);

  const key = JSON.stringify({ filter, offset });
  // What others shared changes with every sync, so it is part of the key.
  const page = useResource(`transactions-${key}-${filter.includeOthers ? sync.version : ''}`, () =>
    api.listTransactions({ ...filter, limit: PAGE_SIZE, offset }),
  );
  const categories = useResource('categories', api.listCategories);
  const months = useResource('months', api.availableMonths);
  const uploads = useResource('imports', api.listImports);
  const upload = importId === undefined ? undefined : uploads.data?.find(record => record.id === importId);

  useLedgerChanged(() => {
    page.reload();
    categories.reload();
    months.reload();
  });

  const change =
    <T,>(set: (value: T) => void) =>
    (value: T) => {
      set(value);
      setOffset(0);
    };

  const data = page.data;
  const showWho = shared;
  const people = data?.people ?? [];
  // Keep the person you chose even while the list reloads.
  const peopleOptions = [
    { value: '', label: t('transactions.allPeople') },
    ...people.map(name => ({ value: name, label: name })),
  ];
  const total = data?.total ?? 0;
  const parsedMonth = parseMonth(month);
  const label = parsedMonth ? monthKey(parsedMonth) : 'all';

  // The Personal / Shared view and "only this upload" are not filters: they
  // have their own controls.
  const filtered = [search, month, kind, category, scope, person].some(value => value !== '');
  const clearFilters = () => {
    setSearch('');
    setMonth('');
    setKind('');
    setCategory('');
    setScope('');
    setPerson('');
    setOffset(0);
  };

  /** Where a transaction came from, short for its row. */
  const source = (item: Transaction) => {
    if (item.person !== null) {
      return { label: t('source.synced'), detail: t('source.syncedDetail', { name: item.person }) };
    }
    return item.manual
      ? { label: t('source.manual'), detail: t('source.byHand') }
      : { label: t('source.file'), detail: t('source.fromFile', { name: item.fileName }) };
  };

  const toggleShared = async (item: Transaction) => {
    try {
      await api.updateTransaction(item.id, { shared: !item.shared }, false);
      await page.reload();
    } catch (caught) {
      setNotice(errorMessage(caught));
    }
  };

  return (
    <Page>
      <PageHeader>
        <div>
          <h1>{t('transactions.title')}</h1>
          <p>
            {data ? tn('transactions.count', total) : t('common.loading')}
            {importId === undefined ? '' : t('transactions.fromUpload')}
          </p>
        </div>
        <Row $gap={12}>
          {sharingOn && importId === undefined ? (
            <ScopeToggle
              value={view}
              onChange={next => {
                setOffset(0);
                setView(next);
              }}
            />
          ) : null}
          <Button onClick={() => setExporting(true)} disabled={total === 0}>
            <Download size={15} /> {t('common.export')}
          </Button>
        </Row>
      </PageHeader>

      {importId === undefined ? null : (
        <Notice>
          <InfoBanner
            action={
              <Button $size="sm" $variant="ghost" onClick={() => navigate({ name: 'transactions' })}>
                {t('transactions.showAll')}
              </Button>
            }
          >
            {t('transactions.onlyUpload', { name: upload ? upload.fileName || t('uploads.manualName') : '…' })}
          </InfoBanner>
        </Notice>
      )}

      {data?.warning ? (
        <Notice>
          <InfoBanner>{t('transactions.othersUnavailable', { error: data.warning })}</InfoBanner>
        </Notice>
      ) : null}

      {notice ? (
        <Notice>
          <InfoBanner
            action={
              <Button $size="sm" $variant="ghost" onClick={() => setNotice(null)}>
                {t('common.dismiss')}
              </Button>
            }
          >
            {notice}
          </InfoBanner>
        </Notice>
      ) : null}

      <Toolbar>
        <Input
          type="search"
          placeholder={t('transactions.search')}
          value={search}
          onChange={event => change(setSearch)(event.target.value)}
          aria-label={t('transactions.search')}
        />
        <Dropdown
          value={month}
          onChange={change(setMonth)}
          ariaLabel={t('month.label')}
          options={[
            { value: '', label: t('transactions.allTime') },
            ...(months.data ?? []).map(option => {
              const parsed = parseMonth(option);
              return { value: option, label: parsed ? monthLabel(parsed) : option };
            }),
          ]}
        />
        <Dropdown
          value={kind}
          onChange={value => change(setKind)(value as TransactionKind | '')}
          ariaLabel={t('transactions.type')}
          options={[
            { value: '', label: t('transactions.allTypes') },
            { value: 'expense', label: t('transactions.expenses') },
            { value: 'income', label: t('transactions.income') },
          ]}
        />
        <Dropdown
          value={category}
          onChange={change(setCategory)}
          ariaLabel={t('transactions.category')}
          options={[
            { value: '', label: t('transactions.allCategories') },
            ...(categories.data ?? []).map(item => ({ value: item.name, label: categoryName(item.name) })),
          ]}
        />
        {shared ? (
          <Dropdown
            value={person}
            onChange={change(setPerson)}
            ariaLabel={t('transactions.who')}
            options={peopleOptions}
          />
        ) : (
          <Dropdown
            value={scope}
            onChange={value => change(setScope)(value as Scope)}
            ariaLabel={t('transactions.sharing')}
            options={[
              { value: '', label: t('transactions.allSharing') },
              { value: 'shared', label: t('transactions.shared') },
              { value: 'personal', label: t('transactions.personal') },
            ]}
          />
        )}
        {/* Always there, so the other filters never move when it becomes useful. */}
        <Button
          onClick={clearFilters}
          disabled={!filtered}
          title={t('transactions.clearFilters')}
          aria-label={t('transactions.clearFilters')}
        >
          <FilterX size={16} />
        </Button>
      </Toolbar>

      {page.error ? <ErrorBanner>{page.error}</ErrorBanner> : null}

      {data && data.items.length === 0 ? (
        <TableCard>
          <EmptyState icon={<Search size={24} />} title={t('transactions.nothing')}>
            {total === 0 && !filtered ? t('transactions.nothingYet') : t('transactions.noMatch')}
          </EmptyState>
        </TableCard>
      ) : (
        <TableCard>
          <Table $fixed>
            <colgroup>
              <col style={{ width: 116 }} />
              <col />
              <col style={{ width: 172 }} />
              <col style={{ width: 108 }} />
              <col style={{ width: 112 }} />
              <col style={{ width: 124 }} />
            </colgroup>
            <thead>
              <tr>
                <th>{t('transactions.date')}</th>
                <th>{t('transactions.description')}</th>
                <th>{t('transactions.category')}</th>
                <th>{t('transactions.source')}</th>
                <th>{showWho ? t('transactions.who') : t('transactions.sharing')}</th>
                <th className="num">{t('transactions.amount')}</th>
              </tr>
            </thead>
            <tbody>
              {(data?.items ?? []).map(item => (
                <ClickableRow
                  key={item.id}
                  $readonly={item.person !== null}
                  onClick={() => (item.person === null ? setEditing(item) : undefined)}
                >
                  <td className="muted nowrap">{longDate(item.date)}</td>
                  <td className="wide">
                    <Description title={item.rawDescription}>{item.description}</Description>
                  </td>
                  <td className="nowrap">{categoryName(item.category)}</td>
                  <td className="nowrap">
                    <Source title={source(item).detail}>{source(item).label}</Source>
                  </td>
                  <td>
                    {showWho ? (
                      <PersonTag>{item.person ?? (personName || t('transactions.me'))}</PersonTag>
                    ) : (
                      <ScopeDot
                        type="button"
                        $shared={item.shared}
                        title={item.shared ? t('transactions.unshare') : t('transactions.share')}
                        onClick={event => {
                          event.stopPropagation();
                          toggleShared(item);
                        }}
                      >
                        {item.shared ? t('transactions.shared') : t('transactions.personal')}
                      </ScopeDot>
                    )}
                  </td>
                  <td className="num">
                    <Money $tone={item.amountCents > 0 ? 'income' : 'expense'}>{formatSigned(item.amountCents)}</Money>
                  </td>
                </ClickableRow>
              ))}
            </tbody>
          </Table>
        </TableCard>
      )}

      {total > PAGE_SIZE ? (
        <Pager>
          <span>
            {t('transactions.pageRange', {
              from: (offset + 1).toLocaleString(),
              to: (offset + (data?.items.length ?? 0)).toLocaleString(),
              total: total.toLocaleString(),
            })}
          </span>
          <Row $gap={4}>
            <Button $size="sm" disabled={offset === 0} onClick={() => setOffset(Math.max(0, offset - PAGE_SIZE))}>
              <ChevronLeft size={14} /> {t('common.previous')}
            </Button>
            <Button $size="sm" disabled={offset + PAGE_SIZE >= total} onClick={() => setOffset(offset + PAGE_SIZE)}>
              {t('common.next')} <ChevronRight size={14} />
            </Button>
          </Row>
        </Pager>
      ) : null}

      {editing ? (
        <EditDialog
          transaction={editing}
          categories={categories.data ?? []}
          source={source(editing).detail}
          onClose={() => setEditing(null)}
          onSaved={result => {
            setEditing(null);
            setNotice(result.similarUpdated > 0 ? tn('transactions.alsoUpdated', result.similarUpdated) : null);
            page.reload();
          }}
          onDeleted={() => {
            setEditing(null);
            page.reload();
          }}
        />
      ) : null}

      {exporting ? (
        <ExportDialog
          filter={filter}
          count={total}
          suggestedName={exportFileName(importId === undefined ? label : 'upload')}
          onClose={() => setExporting(false)}
        />
      ) : null}
    </Page>
  );
};

export { TransactionsScreen };
