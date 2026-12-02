import type { ReactNode } from 'react';

import { useEffect } from 'react';
import { Upload } from 'lucide-react';

import type { Charts } from '@/components/charts/CategoryBreakdown';
import type { MonthKey } from '@/utils/dates';

import { useImports } from '@/app/state/Imports';
import { useNavigation } from '@/app/state/Navigation';
import { CategoryBreakdown } from '@/components/charts/CategoryBreakdown';
import { SummaryBars } from '@/components/charts/SummaryBars';
import { Button } from '@/components/ui-kit/Button.styles';
import { EmptyState, ErrorBanner, Spinner } from '@/components/ui-kit/Feedback';
import { Grid, Page, PageHeader, Row, Stack, Stat, StatLabel, StatValue } from '@/components/ui-kit/Layout.styles';
import { MonthPicker } from '@/components/ui-kit/MonthPicker';
import { useLedgerChanged } from '@/hooks/UseLedgerChanged';
import { useResource } from '@/hooks/UseResource';
import { useI18n } from '@/i18n/I18n';
import { api } from '@/services/tauri-bridge/commands';
import { monthKey, monthLabel, monthOf, parseMonth } from '@/utils/dates';
import { formatMoney } from '@/utils/money';

type Props = {
  chosen: MonthKey | null;
  onChoose: (month: MonthKey) => void;
  /** The Personal / Shared switch, shown in the header. */
  toggle: ReactNode;
  charts: Charts;
};

/**
 * Your own month at a glance: totals, where the money went and where it came
 * from. Includes what you marked as shared.
 */
const PersonalOverview = ({ chosen, onChoose, toggle, charts }: Props) => {
  const { t, tn } = useI18n();
  const { chooseFiles } = useImports();
  const { navigate } = useNavigation();
  const months = useResource('months', api.availableMonths);
  const latest = months.data?.[0] ? parseMonth(months.data[0]) : null;
  const month = chosen ?? latest ?? monthOf();

  const summary = useResource(`summary-${monthKey(month)}`, () => api.monthSummary(month.year, month.month, false));

  const openCategory = (category: string) => navigate({ name: 'transactions', category, month: monthKey(month) });

  useLedgerChanged(() => {
    months.reload();
    summary.reload();
  });

  useEffect(() => {
    if (chosen === null && latest) {
      onChoose(latest);
    }
  }, [chosen, latest, onChoose]);

  if (months.data && months.data.length === 0) {
    return (
      <Page $width="narrow">
        <EmptyState
          icon={<Upload size={26} />}
          title={t('overview.empty.title')}
          action={
            <Button $variant="primary" onClick={chooseFiles}>
              {t('overview.upload')}
            </Button>
          }
        >
          {t('overview.empty.body')}
        </EmptyState>
      </Page>
    );
  }

  const data = summary.data;

  return (
    <Page>
      <PageHeader>
        <div>
          <h1>{toggle ? t('overview.personalTitle', { month: monthLabel(month) }) : monthLabel(month)}</h1>
          <p>
            {data ? tn('transactions.count', data.transactionCount) : t('common.loading')}
            {data && data.internalCount > 0
              ? t('overview.internalLeftOut', { count: tn('internalTransfers.count', data.internalCount) })
              : ''}
          </p>
        </div>
        <Row $gap={12}>
          {toggle}
          <MonthPicker value={month} months={months.data ?? []} onChange={onChoose} />
        </Row>
      </PageHeader>

      {summary.error ? <ErrorBanner>{summary.error}</ErrorBanner> : null}

      {data ? (
        <Stack $gap={20}>
          <Grid $columns={3}>
            <Stat>
              <StatLabel>{t('overview.income')}</StatLabel>
              <StatValue $tone="income">{formatMoney(data.incomeCents)}</StatValue>
            </Stat>
            <Stat>
              <StatLabel>{t('overview.expenses')}</StatLabel>
              <StatValue $tone="expense">{formatMoney(data.expenseCents)}</StatValue>
            </Stat>
            <Stat>
              <StatLabel>{t('overview.balance')}</StatLabel>
              <StatValue $tone={data.balanceCents >= 0 ? 'income' : 'expense'}>
                {formatMoney(data.balanceCents)}
              </StatValue>
            </Stat>
          </Grid>

          <Grid $min="440px">
            <CategoryBreakdown
              title={t('overview.expenses')}
              {...charts.expenses}
              items={data.expenses}
              emptyText={t('overview.noExpenses')}
              onSelect={openCategory}
            />
            <CategoryBreakdown
              title={t('overview.income')}
              {...charts.income}
              items={data.income}
              emptyText={t('overview.noIncome')}
              onSelect={openCategory}
            />
          </Grid>

          <SummaryBars incomeCents={data.incomeCents} expenseCents={data.expenseCents} />
        </Stack>
      ) : summary.loading ? (
        <Spinner />
      ) : null}
    </Page>
  );
};

export { PersonalOverview };
