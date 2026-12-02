import { useEffect, useRef } from 'react';
import { FileUp, PanelLeftOpen } from 'lucide-react';

import type { Settings } from '@/services/tauri-bridge/types';

import {
  DragStrip,
  DropCard,
  DropOverlay,
  Main,
  MainScroll,
  Shell,
  ShowSidebarButton,
  SidebarSlot,
} from '@/app/AppShell.styles';
import { useImports } from '@/app/state/Imports';
import { useNavigation } from '@/app/state/Navigation';
import { Sidebar } from '@/components/sidebar/Sidebar';
import { Text } from '@/components/ui-kit/Text.styles';
import { useFileDrop } from '@/hooks/UseFileDrop';
import { useI18n } from '@/i18n/I18n';
import { OverviewScreen } from '@/screens/dashboard/OverviewScreen';
import { SettingsScreen } from '@/screens/settings/SettingsScreen';
import { TransactionsScreen } from '@/screens/transactions/TransactionsScreen';
import { UploadsScreen } from '@/screens/uploads/UploadsScreen';

type Props = {
  settings: Settings;
  onSettings: (settings: Settings) => Promise<void>;
};

/**
 * The screen matching the current route.
 */
const CurrentScreen = ({ settings, onSettings }: Props) => {
  const { route } = useNavigation();

  switch (route.name) {
    case 'overview':
      return <OverviewScreen settings={settings} onSettings={onSettings} />;
    case 'transactions':
      return (
        <TransactionsScreen
          key={JSON.stringify([route.importId, route.category, route.month, route.mode])}
          importId={route.importId}
          personName={settings.personName}
          initial={{ category: route.category, month: route.month, mode: route.mode }}
        />
      );
    case 'uploads':
      return <UploadsScreen settings={settings} />;
    case 'settings':
      return <SettingsScreen settings={settings} onSettings={onSettings} />;
  }
};

/**
 * Main window: sidebar, current screen and the overlay shown while statement
 * files are dragged over the window.
 */
const AppShell = ({ settings, onSettings }: Props) => {
  const { t } = useI18n();
  const { importFiles } = useImports();
  const { route, navigate } = useNavigation();
  const scroller = useRef<HTMLDivElement>(null);
  const dragging = useFileDrop(paths => {
    navigate({ name: 'uploads' });
    importFiles(paths);
  });
  const hidden = settings.sidebarHidden;

  // Every screen starts at the top rather than at the previous screen's offset.
  const screen = route.name;
  useEffect(() => {
    void screen;
    scroller.current?.scrollTo({ top: 0 });
  }, [screen]);

  const toggleSidebar = () => onSettings({ ...settings, sidebarHidden: !hidden });

  return (
    <Shell $sidebarHidden={hidden}>
      <SidebarSlot aria-hidden={hidden}>
        <Sidebar theme={settings.theme} onTheme={theme => onSettings({ ...settings, theme })} onHide={toggleSidebar} />
      </SidebarSlot>

      <Main>
        <DragStrip data-tauri-drag-region />
        <MainScroll ref={scroller}>
          <CurrentScreen settings={settings} onSettings={onSettings} />
        </MainScroll>
      </Main>

      {hidden ? (
        <ShowSidebarButton onClick={toggleSidebar} title={t('nav.showSidebar')} aria-label={t('nav.showSidebar')}>
          <PanelLeftOpen size={17} />
        </ShowSidebarButton>
      ) : null}

      {dragging ? (
        <DropOverlay>
          <DropCard>
            <FileUp size={36} />
            <h2>{t('drop.title')}</h2>
            <Text $tone="muted">{t('drop.hint')}</Text>
          </DropCard>
        </DropOverlay>
      ) : null}
    </Shell>
  );
};

export { AppShell };
