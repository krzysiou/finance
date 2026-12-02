import { useEffect, useState } from 'react';

import type { Charts } from '@/components/charts/CategoryBreakdown';
import type { Scope } from '@/components/ui-kit/ScopeToggle';
import type { Settings } from '@/services/tauri-bridge/types';
import type { MonthKey } from '@/utils/dates';

import { useSync } from '@/app/state/Sync';
import { ScopeToggle } from '@/components/ui-kit/ScopeToggle';
import { PersonalOverview } from '@/screens/dashboard/PersonalOverview';
import { SharedOverview } from '@/screens/shared/SharedOverview';

type Props = {
  settings: Settings;
  onSettings: (settings: Settings) => void;
};

/**
 * The month at a glance, either yours or what you share with the people you
 * sync with. The switch only exists while sharing is set up in Settings.
 */
const OverviewScreen = ({ settings, onSettings }: Props) => {
  const sharingOn = useSync().state !== 'off';
  const [scope, setScope] = useState<Scope>('personal');
  const [chosen, setChosen] = useState<MonthKey | null>(null);

  useEffect(() => {
    if (!sharingOn) {
      setScope('personal');
    }
  }, [sharingOn]);

  // One state per chart, whatever the month or view, remembered in Settings.
  const charts: Charts = {
    expenses: {
      collapsed: settings.expenseCategoriesHidden,
      onToggle: () => onSettings({ ...settings, expenseCategoriesHidden: !settings.expenseCategoriesHidden }),
    },
    income: {
      collapsed: settings.incomeCategoriesHidden,
      onToggle: () => onSettings({ ...settings, incomeCategoriesHidden: !settings.incomeCategoriesHidden }),
    },
  };

  const toggle = sharingOn ? <ScopeToggle value={scope} onChange={setScope} /> : null;

  return scope === 'shared' && sharingOn ? (
    <SharedOverview chosen={chosen} onChoose={setChosen} toggle={toggle} charts={charts} />
  ) : (
    <PersonalOverview chosen={chosen} onChoose={setChosen} toggle={toggle} charts={charts} />
  );
};

export { OverviewScreen };
