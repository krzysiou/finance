import { useEffect, useState } from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import { FolderOpen, RefreshCw } from 'lucide-react';

import type { Settings } from '@/services/tauri-bridge/types';

import { useSync } from '@/app/state/Sync';
import { Button } from '@/components/ui-kit/Button.styles';
import { ErrorBanner, Spinner } from '@/components/ui-kit/Feedback';
import { Input } from '@/components/ui-kit/Form.styles';
import { Text } from '@/components/ui-kit/Text.styles';
import { useI18n } from '@/i18n/I18n';
import {
  Hint,
  SettingControl,
  SettingLabel,
  SettingRow,
  SettingsCard,
  SettingText,
} from '@/screens/settings/SettingsScreen.styles';
import { relativeTime } from '@/utils/dates';

type Props = {
  settings: Settings;
  onChange: (patch: Partial<Settings>) => Promise<void>;
};

/**
 * Where shared transactions are saved: one folder on the NAS. The NAS address
 * lets the app mount the share again when it is missing, for example after a
 * restart.
 */
const SharingSettings = ({ settings, onChange }: Props) => {
  const { t } = useI18n();
  const sync = useSync();
  const [host, setHost] = useState(settings.syncHost);
  const [folder, setFolder] = useState(settings.syncFolder);

  useEffect(() => {
    setHost(settings.syncHost);
    setFolder(settings.syncFolder);
  }, [settings.syncHost, settings.syncFolder]);

  const commit = () => {
    const patch: Partial<Settings> = {};
    if (host.trim() !== settings.syncHost) {
      patch.syncHost = host.trim();
    }
    if (folder.trim() !== settings.syncFolder) {
      patch.syncFolder = folder.trim();
    }
    if (Object.keys(patch).length > 0) {
      onChange(patch);
    }
  };

  const choose = async () => {
    const picked = await open({
      directory: true,
      multiple: false,
      title: t('sharing.folderDialog'),
      defaultPath: '/Volumes',
    });
    if (typeof picked === 'string') {
      setFolder(picked);
      onChange({ syncFolder: picked });
    }
  };

  const onEnter = (event: { key: string }) => event.key === 'Enter' && commit();

  return (
    <SettingsCard>
      <h2>{t('sharing.title')}</h2>
      <Hint>{t('sharing.intro')}</Hint>

      <SettingRow>
        <SettingText>
          <SettingLabel>{t('sharing.host')}</SettingLabel>
          <Text $tone="muted" $size="sm">
            {t('sharing.hostHint')}
          </Text>
        </SettingText>
        <SettingControl>
          <Input
            value={host}
            placeholder={t('sharing.hostPlaceholder')}
            spellCheck={false}
            autoCapitalize="off"
            autoCorrect="off"
            onChange={event => setHost(event.target.value)}
            onBlur={commit}
            onKeyDown={onEnter}
            aria-label={t('sharing.host')}
          />
        </SettingControl>
      </SettingRow>

      <SettingRow>
        <SettingText>
          <SettingLabel>{t('sharing.folder')}</SettingLabel>
        </SettingText>
        <SettingControl>
          <Input
            value={folder}
            placeholder={t('sharing.folderPlaceholder')}
            spellCheck={false}
            onChange={event => setFolder(event.target.value)}
            onBlur={commit}
            onKeyDown={onEnter}
            aria-label={t('sharing.folder')}
          />
          <Button onClick={choose}>
            <FolderOpen size={15} /> {t('common.choose')}
          </Button>
        </SettingControl>
      </SettingRow>

      {settings.syncFolder === '' ? null : (
        <SettingRow>
          <SettingText>
            <SettingLabel>{t('sharing.status')}</SettingLabel>
            <Text $tone="muted" $size="sm">
              {sync.state === 'syncing'
                ? t('sharing.syncing')
                : sync.report
                  ? t('sharing.lastSynced', { time: relativeTime(sync.report.syncedAt) })
                  : t('sharing.notSynced')}
            </Text>
          </SettingText>
          <SettingControl>
            <Button onClick={sync.syncNow} disabled={sync.state === 'syncing'}>
              {sync.state === 'syncing' ? <Spinner size={14} /> : <RefreshCw size={14} />} {t('common.syncNow')}
            </Button>
          </SettingControl>
        </SettingRow>
      )}

      {sync.error ? <ErrorBanner>{sync.error}</ErrorBanner> : null}
    </SettingsCard>
  );
};

export { SharingSettings };
