import type { ReactNode } from 'react';

import { useEffect } from 'react';

import type { Charts } from '@/components/charts/CategoryBreakdown';
import type { MonthKey } from '@/utils/dates';

import { useNavigation } from '@/app/state/Navigation';
import { useSync } from '@/app/state/Sync';
import { CategoryBreakdown } from '@/components/charts/CategoryBreakdown';
import { SummaryBars } from '@/components/charts/SummaryBars';
import { WhoPaid } from '@/components/shared/WhoPaid';
import { Button } from '@/components/ui-kit/Button.styles';
import { ErrorBanner, InfoBanner, Spinner } from '@/components/ui-kit/Feedback';
import { Grid, Page, PageHeader, Row, Stack, Stat, StatLabel, StatValue } from '@/components/ui-kit/Layout.styles';
import { MonthPicker } from '@/components/ui-kit/MonthPicker';
import { useResource } from '@/hooks/UseResource';
import { useI18n } from '@/i18n/I18n';
import { api } from '@/services/tauri-bridge/commands';
import { monthKey, monthLabel, monthOf, parseMonth, relativeTime } from '@/utils/dates';
import { formatMoney } from '@/utils/money';

type Props = {
  chosen: MonthKey | null;
  onChoose: (month: MonthKey) => void;
  /** The Personal / Shared switch, shown in the header. */
  toggle: ReactNode;
  charts: Charts;
};

/**
 * What you share with the people you sync with: totals, who paid what, how to
 * even it out and the shared transactions of the month.
 */
const SharedOverview = ({ chosen, onChoose, toggle, charts }: Props) => {
  const { t, tn } = useI18n();
  const { navigate } = useNavigation();
  const sync = useSync();

  const enabled = sync.state !== 'off';
  const months = useResource(`shared-months-${sync.version}`, () =>
    enabled ? api.sharedMonths() : Promise.resolve([]),
  );
  const latest = months.data?.[0] ? parseMonth(months.data[0]) : null;
  const month = chosen ?? latest ?? monthOf();

  const openCategory = (category: string) =>
    navigate({ name: 'transactions', category, month: monthKey(month), mode: 'shared' });

  const view = useResource(`shared-${monthKey(month)}-${sync.version}`, () =>
    enabled ? api.sharedMonth(month.year, month.month, false) : Promise.reject(new Error('off')),
  );

  useEffect(() => {
    if (chosen === null && latest) {
      onChoose(latest);
    }
  }, [chosen, latest, onChoose]);

  const data = view.data;
  const problem = sync.error ?? view.error;

  return (
    <Page>
      <PageHeader>
        <div>
          <h1>{t('shared.title', { month: monthLabel(month) })}</h1>
          <p>
            {sync.state === 'syncing'
              ? t('sync.syncing')
              : sync.report
                ? t('shared.syncedWith', {
                    time: relativeTime(sync.report.syncedAt),
                    people: tn('people.count', sync.report.people),
                  })
                : t('sync.never')}
          </p>
        </div>
        <Row $gap={12}>
          {toggle}
          <MonthPicker value={month} months={months.data ?? []} onChange={onChoose} />
        </Row>
      </PageHeader>

      {problem && problem !== 'off' ? (
        <ErrorBanner
          action={
            <Button $size="sm" onClick={sync.syncNow}>
              {t('common.retry')}
            </Button>
          }
        >
          {problem}
        </ErrorBanner>
      ) : null}

      {data ? (
        <Stack $gap={20}>
          {months.data && months.data.length === 0 ? <InfoBanner>{t('shared.nothing')}</InfoBanner> : null}

          <Grid $columns={3}>
            <Stat>
              <StatLabel>{t('shared.income')}</StatLabel>
              <StatValue $tone="income">{formatMoney(data.summary.incomeCents)}</StatValue>
            </Stat>
            <Stat>
              <StatLabel>{t('shared.expenses')}</StatLabel>
              <StatValue $tone="expense">{formatMoney(data.summary.expenseCents)}</StatValue>
            </Stat>
            <Stat>
              <StatLabel>{t('shared.balance')}</StatLabel>
              <StatValue $tone={data.summary.balanceCents >= 0 ? 'income' : 'expense'}>
                {formatMoney(data.summary.balanceCents)}
              </StatValue>
            </Stat>
          </Grid>

          <Grid $min="440px">
            <CategoryBreakdown
              title={t('shared.expenses')}
              {...charts.expenses}
              items={data.summary.expenses}
              emptyText={t('shared.noExpenses')}
              onSelect={openCategory}
            />
            <CategoryBreakdown
              title={t('shared.income')}
              {...charts.income}
              items={data.summary.income}
              emptyText={t('shared.noIncome')}
              onSelect={openCategory}
            />
          </Grid>

          <SummaryBars incomeCents={data.summary.incomeCents} expenseCents={data.summary.expenseCents} />

          {data.people.length > 0 ? <WhoPaid people={data.people} settlement={data.settlement} /> : null}
        </Stack>
      ) : view.loading ? (
        <Spinner />
      ) : null}
    </Page>
  );
};

export { SharedOverview };
