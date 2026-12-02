import { useEffect, useState } from 'react';
import { FolderOpen } from 'lucide-react';

import type { LanguagePreference } from '@/i18n/locale';
import type { MessageKey } from '@/i18n/translate';
import type { BankId, Settings } from '@/services/tauri-bridge/types';

import { Button } from '@/components/ui-kit/Button.styles';
import { ErrorBanner } from '@/components/ui-kit/Feedback';
import { Input, Segmented } from '@/components/ui-kit/Form.styles';
import { Page, PageHeader } from '@/components/ui-kit/Layout.styles';
import { Text } from '@/components/ui-kit/Text.styles';
import { useResource } from '@/hooks/UseResource';
import { useI18n } from '@/i18n/I18n';
import { AppearanceSettings } from '@/screens/settings/AppearanceSettings';
import {
  SettingControl,
  SettingLabel,
  SettingRow,
  SettingsCard,
  SettingText,
} from '@/screens/settings/SettingsScreen.styles';
import { SharingSettings } from '@/screens/settings/SharingSettings';
import { api, errorMessage } from '@/services/tauri-bridge/commands';
import { BANKS } from '@/utils/banks';

const LANGUAGES: { value: LanguagePreference; label: MessageKey }[] = [
  { value: 'system', label: 'settings.language.system' },
  { value: 'en', label: 'settings.language.en' },
  { value: 'pl', label: 'settings.language.pl' },
];

type Props = {
  settings: Settings;
  onSettings: (settings: Settings) => Promise<void>;
};

/**
 * Bank and name, appearance, sharing, categories and where the data lives.
 */
const SettingsScreen = ({ settings, onSettings }: Props) => {
  const { t } = useI18n();
  const info = useResource('app-info', api.appInfo);
  const [error, setError] = useState<string | null>(null);
  const [name, setName] = useState(settings.personName);

  useEffect(() => setName(settings.personName), [settings.personName]);

  const update = async (patch: Partial<Settings>) => {
    setError(null);
    try {
      await onSettings({ ...settings, ...patch });
    } catch (caught) {
      setError(errorMessage(caught));
    }
  };

  const commitName = () => {
    if (name.trim() !== '' && name.trim() !== settings.personName) {
      update({ personName: name.trim() });
    } else {
      setName(settings.personName);
    }
  };

  return (
    <Page $width="narrow">
      <PageHeader>
        <div>
          <h1>{t('settings.title')}</h1>
        </div>
      </PageHeader>

      {error ? <ErrorBanner>{error}</ErrorBanner> : null}

      <SettingsCard>
        <h2>{t('settings.you')}</h2>
        <SettingRow>
          <SettingText>
            <SettingLabel>{t('settings.bank')}</SettingLabel>
            <Text $tone="muted" $size="sm">
              {t('settings.bankHint')}
            </Text>
          </SettingText>
          <SettingControl>
            <Segmented>
              {BANKS.map(bank => (
                <button
                  key={bank.id}
                  type="button"
                  aria-pressed={settings.bank === bank.id}
                  onClick={() => update({ bank: bank.id as BankId })}
                >
                  {bank.name}
                </button>
              ))}
            </Segmented>
          </SettingControl>
        </SettingRow>
        <SettingRow>
          <SettingText>
            <SettingLabel>{t('settings.name')}</SettingLabel>
            <Text $tone="muted" $size="sm">
              {t('settings.nameHint')}
            </Text>
          </SettingText>
          <SettingControl>
            <Input
              value={name}
              onChange={event => setName(event.target.value)}
              onBlur={commitName}
              onKeyDown={event => event.key === 'Enter' && commitName()}
              aria-label={t('settings.name')}
            />
          </SettingControl>
        </SettingRow>
        <SettingRow>
          <SettingText>
            <SettingLabel>{t('settings.language')}</SettingLabel>
            <Text $tone="muted" $size="sm">
              {t('settings.languageHint')}
            </Text>
          </SettingText>
          <SettingControl>
            <Segmented>
              {LANGUAGES.map(language => (
                <button
                  key={language.value}
                  type="button"
                  aria-pressed={settings.language === language.value}
                  onClick={() => update({ language: language.value })}
                >
                  {t(language.label)}
                </button>
              ))}
            </Segmented>
          </SettingControl>
        </SettingRow>
      </SettingsCard>

      <AppearanceSettings settings={settings} onChange={update} />
      <SharingSettings settings={settings} onChange={update} />

      <SettingsCard>
        <h2>{t('settings.data')}</h2>
        <SettingRow>
          <SettingText>
            <SettingLabel>{t('settings.location')}</SettingLabel>
            <Text $tone="muted" $size="sm">
              {info.data?.dataDir ?? '…'}
            </Text>
          </SettingText>
          <SettingControl>
            <Button onClick={() => api.revealDataDir()}>
              <FolderOpen size={15} /> {t('settings.showInFinder')}
            </Button>
          </SettingControl>
        </SettingRow>
        <SettingRow>
          <SettingText>
            <SettingLabel>{t('settings.version')}</SettingLabel>
          </SettingText>
          <SettingControl>
            <Text $tone="muted">{info.data?.version ?? ''}</Text>
          </SettingControl>
        </SettingRow>
      </SettingsCard>
    </Page>
  );
};

export { SettingsScreen };
