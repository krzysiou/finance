import { ChevronLeft, ChevronRight } from 'lucide-react';

import type { MonthKey } from '@/utils/dates';

import { Dropdown } from '@/components/ui-kit/Dropdown';
import { Picker } from '@/components/ui-kit/MonthPicker.styles';
import { useI18n } from '@/i18n/I18n';
import { monthKey, monthLabel, parseMonth, shiftMonth } from '@/utils/dates';

type Props = {
  value: MonthKey;
  months: string[];
  onChange: (month: MonthKey) => void;
};

/**
 * Previous / next month buttons around a list of the months that have data.
 */
const MonthPicker = ({ value, months, onChange }: Props) => {
  const { t } = useI18n();
  const current = monthKey(value);
  const options = months.includes(current) ? months : [current, ...months].sort((a, b) => b.localeCompare(a));

  return (
    <Picker>
      <button type="button" aria-label={t('month.previous')} onClick={() => onChange(shiftMonth(value, -1))}>
        <ChevronLeft size={16} />
      </button>
      <Dropdown
        plain
        ariaLabel={t('month.label')}
        value={current}
        onChange={value => {
          const next = parseMonth(value);
          if (next) {
            onChange(next);
          }
        }}
        options={options.map(option => {
          const parsed = parseMonth(option);
          return { value: option, label: parsed ? monthLabel(parsed) : option };
        })}
      />
      <button type="button" aria-label={t('month.next')} onClick={() => onChange(shiftMonth(value, 1))}>
        <ChevronRight size={16} />
      </button>
    </Picker>
  );
};

export { MonthPicker };
