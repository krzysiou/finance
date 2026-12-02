import { useMemo, useState } from 'react';
import { ChevronDown, ChevronUp } from 'lucide-react';

import type { CategoryTotal } from '@/services/tauri-bridge/types';

import { Container, Empty, HeadEnd, Layout, Legend, LegendRow } from '@/components/charts/CategoryBreakdown.styles';
import { DonutChart } from '@/components/charts/DonutChart';
import { IconButton } from '@/components/ui-kit/Button.styles';
import { Card, CardHead } from '@/components/ui-kit/Layout.styles';
import { Swatch } from '@/components/ui-kit/Table.styles';
import { Text } from '@/components/ui-kit/Text.styles';
import { useI18n } from '@/i18n/I18n';
import { OTHER_COLOR, percentLabel, SERIES_COUNT, toSlices } from '@/utils/charts';
import { formatMoney } from '@/utils/money';

/** Open or closed state of the two category charts of an overview. */
type Charts = Record<'expenses' | 'income', { collapsed: boolean; onToggle: () => void }>;

type Props = {
  title: string;
  items: CategoryTotal[];
  emptyText: string;
  /** Whether the category list under the chart is closed. */
  collapsed: boolean;
  onToggle: () => void;
  /** Called with the stored category name when a category is clicked. */
  onSelect?: (category: string) => void;
};

/**
 * A donut with a ranked legend: every category with its amount and share. The
 * biggest categories get their own color, the long tail shares one gray. The
 * chevron closes the list and leaves the donut.
 */
const CategoryBreakdown = ({ title, items, emptyText, collapsed, onToggle, onSelect }: Props) => {
  const { t, tn, category: categoryName } = useI18n();
  const [active, setActive] = useState<number | null>(null);
  const other = t('chart.other');
  const slices = useMemo(
    () =>
      toSlices(
        items.map(item => ({ category: categoryName(item.category), cents: item.cents })),
        SERIES_COUNT,
        other,
      ),
    [items, categoryName, other],
  );
  const total = items.reduce((sum, item) => sum + item.cents, 0);

  const indexOf = (category: string): number => {
    const own = slices.findIndex(slice => slice.label === categoryName(category));
    return own >= 0 ? own : slices.findIndex(slice => slice.label === other);
  };

  return (
    // A closed card keeps its own height instead of stretching to its neighbor's.
    <Card style={collapsed ? { alignSelf: 'start' } : undefined}>
      <CardHead>
        <h2>{title}</h2>
        <HeadEnd>
          <Text $tone="muted" $size="sm">
            {tn('categories.count', items.length)}
          </Text>
          {items.length === 0 ? null : (
            <IconButton
              aria-expanded={!collapsed}
              aria-label={t(collapsed ? 'chart.showCategories' : 'chart.hideCategories')}
              title={t(collapsed ? 'chart.showCategories' : 'chart.hideCategories')}
              onClick={onToggle}
            >
              {collapsed ? <ChevronDown size={16} /> : <ChevronUp size={16} />}
            </IconButton>
          )}
        </HeadEnd>
      </CardHead>

      {items.length === 0 ? (
        <Empty>{emptyText}</Empty>
      ) : (
        <Container>
          <Layout>
            <DonutChart
              slices={slices}
              title={title}
              active={active}
              onActive={setActive}
              onSelect={index => {
                // The folded "Other" slice has no single category to open.
                const item = items.find(candidate => categoryName(candidate.category) === slices[index]?.label);
                if (item) {
                  onSelect?.(item.category);
                }
              }}
            />
            {collapsed ? null : (
              <Legend>
                {items.map(item => {
                  const index = indexOf(item.category);
                  return (
                    <li key={item.category}>
                      <LegendRow
                        title={categoryName(item.category)}
                        onClick={() => onSelect?.(item.category)}
                        $active={active !== null && active === index}
                        onMouseEnter={() => setActive(index)}
                        onMouseLeave={() => setActive(null)}
                      >
                        <Swatch $color={slices[index]?.color ?? OTHER_COLOR} />
                        <span className="name" title={categoryName(item.category)}>
                          {categoryName(item.category)}
                        </span>
                        <span className="amount">{formatMoney(item.cents)}</span>
                        <span className="share">{percentLabel(item.cents / total)}</span>
                      </LegendRow>
                    </li>
                  );
                })}
              </Legend>
            )}
          </Layout>
        </Container>
      )}
    </Card>
  );
};

export type { Charts };
export { CategoryBreakdown };
