import type { ReactNode } from 'react';

import {
  LayoutDashboard,
  ListOrdered,
  Monitor,
  Moon,
  PanelLeftClose,
  RefreshCw,
  Settings as SettingsIcon,
  Sun,
  Upload,
} from 'lucide-react';

import type { Route } from '@/app/state/Navigation';
import type { MessageKey } from '@/i18n/translate';
import type { ThemePreference } from '@/services/tauri-bridge/types';

import { useNavigation } from '@/app/state/Navigation';
import { useSync } from '@/app/state/Sync';
import {
  Aside,
  Brand,
  BrandName,
  Footer,
  FooterRow,
  NavItem,
  NavList,
  SyncPill,
} from '@/components/sidebar/Sidebar.styles';
import { IconButton } from '@/components/ui-kit/Button.styles';
import { Spinner } from '@/components/ui-kit/Feedback';
import { useI18n } from '@/i18n/I18n';
import logo from '@/resources/icon.svg';
import { relativeTime } from '@/utils/dates';

const NEXT_THEME: Record<ThemePreference, ThemePreference> = {
  system: 'light',
  light: 'dark',
  dark: 'system',
};

const THEME_ICON = {
  system: <Monitor size={16} />,
  light: <Sun size={16} />,
  dark: <Moon size={16} />,
};

const ITEMS: { route: Route; label: MessageKey; icon: ReactNode }[] = [
  { route: { name: 'overview' }, label: 'nav.overview', icon: <LayoutDashboard size={17} /> },
  { route: { name: 'transactions' }, label: 'nav.transactions', icon: <ListOrdered size={17} /> },
  { route: { name: 'uploads' }, label: 'nav.uploads', icon: <Upload size={17} /> },
];

type Props = {
  theme: ThemePreference;
  onTheme: (theme: ThemePreference) => void;
  onHide: () => void;
};

/**
 * Left navigation with the sync status, the theme switch and the hide button.
 * The brand strip doubles as the window drag area.
 */
const Sidebar = ({ theme, onTheme, onHide }: Props) => {
  const { route, navigate } = useNavigation();
  const sync = useSync();
  const { t } = useI18n();

  const syncLabel = {
    off: '',
    idle: t('sync.waiting'),
    syncing: t('sync.syncing'),
    ok: sync.report ? t('sync.syncedAgo', { time: relativeTime(sync.report.syncedAt) }) : t('sync.synced'),
    error: t('sync.failed'),
  }[sync.state];
  const themeLabel = t('nav.theme', { theme: t(`theme.${theme}`) });
  const syncTone =
    sync.state === 'ok' ? 'ok' : sync.state === 'error' ? 'error' : sync.state === 'syncing' ? 'busy' : 'idle';

  return (
    <Aside>
      <Brand data-tauri-drag-region>
        <img src={logo} alt="" data-tauri-drag-region />
        <BrandName data-tauri-drag-region>Finance</BrandName>
      </Brand>

      <NavList>
        {ITEMS.map(item => (
          <NavItem key={item.label} $active={route.name === item.route.name} onClick={() => navigate(item.route)}>
            {item.icon} {t(item.label)}
          </NavItem>
        ))}
      </NavList>

      <Footer>
        {sync.state === 'off' ? null : (
          <SyncPill
            $tone={syncTone}
            disabled={sync.state === 'syncing'}
            onClick={sync.syncNow}
            title={sync.error ?? t('common.syncNow')}
            aria-label={`${syncLabel}. ${t('common.syncNow')}`}
          >
            {sync.state === 'syncing' ? (
              <Spinner size={14} />
            ) : (
              <RefreshCw className="icon" size={14} aria-hidden="true" />
            )}
            <span className="label">
              <span className="status">{syncLabel}</span>
              <span className="action">{sync.state === 'error' ? t('common.retry') : t('common.syncNow')}</span>
            </span>
          </SyncPill>
        )}
        <FooterRow>
          <NavItem $active={route.name === 'settings'} onClick={() => navigate({ name: 'settings' })}>
            <SettingsIcon size={17} /> {t('nav.settings')}
          </NavItem>
          <IconButton onClick={() => onTheme(NEXT_THEME[theme])} title={themeLabel} aria-label={themeLabel}>
            {THEME_ICON[theme]}
          </IconButton>
          <IconButton onClick={onHide} title={t('nav.hideSidebar')} aria-label={t('nav.hideSidebar')}>
            <PanelLeftClose size={17} />
          </IconButton>
        </FooterRow>
      </Footer>
    </Aside>
  );
};

export { Sidebar };
