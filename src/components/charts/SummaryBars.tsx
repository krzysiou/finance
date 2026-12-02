import { BarRow, Bars, Fill, Track } from '@/components/charts/SummaryBars.styles';
import { Card, CardHead } from '@/components/ui-kit/Layout.styles';
import { useI18n } from '@/i18n/I18n';
import { formatMoney } from '@/utils/money';

type Props = {
  incomeCents: number;
  expenseCents: number;
};

/**
 * Income and expenses side by side on one shared scale.
 */
const SummaryBars = ({ incomeCents, expenseCents }: Props) => {
  const { t } = useI18n();
  const max = Math.max(incomeCents, expenseCents, 1);

  return (
    <Card>
      <CardHead>
        <h2>{t('overview.summary')}</h2>
      </CardHead>
      <Bars>
        <BarRow>
          <span className="label">{t('overview.income')}</span>
          <Track>
            <Fill $color="var(--chart-1)" style={{ width: `${(incomeCents / max) * 100}%` }} />
          </Track>
          <span className="value">{formatMoney(incomeCents)}</span>
        </BarRow>
        <BarRow>
          <span className="label">{t('overview.expenses')}</span>
          <Track>
            <Fill $color="var(--expense)" style={{ width: `${(expenseCents / max) * 100}%` }} />
          </Track>
          <span className="value">{formatMoney(expenseCents)}</span>
        </BarRow>
      </Bars>
    </Card>
  );
};

export { SummaryBars };
