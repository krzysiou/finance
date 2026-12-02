import type { PersonTotal, Settlement } from '@/services/tauri-bridge/types';

import { Balance, Callout, Dot, People, PersonRow, Segment, SplitBar } from '@/components/shared/WhoPaid.styles';
import { Card, CardHead } from '@/components/ui-kit/Layout.styles';
import { useI18n } from '@/i18n/I18n';
import { percentLabel, seriesColor } from '@/utils/charts';
import { formatMoney } from '@/utils/money';

type Props = {
  people: PersonTotal[];
  settlement: Settlement | null;
};

/**
 * Who paid how much of the shared expenses and how to even it out: a headline
 * with the amount to hand over, the split as one bar, and a row per person with
 * what they paid, their share of the total and whether they are owed or owe.
 */
const WhoPaid = ({ people, settlement }: Props) => {
  const { t, tn } = useI18n();
  const total = people.reduce((sum, person) => sum + person.expenseCents, 0);
  const fair = people.length > 0 ? Math.round(total / people.length) : 0;

  // With two people the backend already worked out the hand-over; for more,
  // each person is compared with an equal share.
  const balanceOf = (person: PersonTotal): number => {
    if (settlement) {
      return person.person === settlement.to
        ? settlement.cents
        : person.person === settlement.from
          ? -settlement.cents
          : 0;
    }
    return people.length > 2 ? person.expenseCents - fair : 0;
  };

  return (
    <Card>
      <CardHead>
        <h2>{t('shared.whoPaid')}</h2>
      </CardHead>

      {people.length > 1 ? (
        settlement ? (
          <Callout>
            <span className="headline">{t('shared.settle', { from: settlement.from, to: settlement.to })}</span>
            <span className="amount">{formatMoney(settlement.cents)}</span>
            <span className="note">{t('shared.settleNote', { share: formatMoney(fair) })}</span>
          </Callout>
        ) : (
          <Callout $even>
            <span className="headline">{t('shared.evenNote')}</span>
          </Callout>
        )
      ) : null}

      <SplitBar role="img" aria-label={t('shared.whoPaid')}>
        {people.map((person, index) =>
          person.expenseCents > 0 ? (
            <Segment
              key={person.person}
              $color={seriesColor(index * 2)}
              style={{ width: `${(person.expenseCents / total) * 100}%` }}
              title={`${person.person}: ${formatMoney(person.expenseCents)}`}
            />
          ) : null,
        )}
      </SplitBar>

      <People>
        {people.map((person, index) => {
          const balance = balanceOf(person);
          const meta = [
            tn('transactions.count', person.count),
            person.incomeCents > 0 ? t('shared.incomeLabel', { amount: formatMoney(person.incomeCents) }) : '',
          ]
            .filter(Boolean)
            .join(' · ');
          return (
            <PersonRow key={person.person}>
              <Dot $color={seriesColor(index * 2)} />
              <span className="who">
                <span className="name">{person.person}</span>
                <span className="meta">{meta}</span>
              </span>
              <span className="paid">{formatMoney(person.expenseCents)}</span>
              <span className="share">{total > 0 ? percentLabel(person.expenseCents / total) : '–'}</span>
              {people.length > 1 ? (
                <Balance $tone={balance > 0 ? 'owed' : balance < 0 ? 'owes' : 'even'}>
                  {balance > 0 ? t('shared.isOwed') : balance < 0 ? t('shared.owes') : t('shared.settled')}
                </Balance>
              ) : (
                <span />
              )}
            </PersonRow>
          );
        })}
      </People>
    </Card>
  );
};

export { WhoPaid };
