import { useState } from 'react';

import type { BankId, Settings } from '@/services/tauri-bridge/types';

import { Button } from '@/components/ui-kit/Button.styles';
import { Field, FieldLabel, Input } from '@/components/ui-kit/Form.styles';
import { Text } from '@/components/ui-kit/Text.styles';
import { useI18n } from '@/i18n/I18n';
import logo from '@/resources/icon.svg';
import { BankCard, BankGrid, Panel, Wrap } from '@/screens/setup/SetupScreen.styles';
import { BANKS } from '@/utils/banks';

type Props = {
  settings: Settings;
  onSettings: (settings: Settings) => Promise<void>;
};

/**
 * First run: pick your bank and enter your name. Both can be changed later in Settings.
 */
const SetupScreen = ({ settings, onSettings }: Props) => {
  const { t } = useI18n();
  const [bank, setBank] = useState<BankId>(settings.bank);
  const [name, setName] = useState(settings.personName);
  const [saving, setSaving] = useState(false);

  const ready = bank !== '' && name.trim() !== '';

  const start = async () => {
    setSaving(true);
    try {
      await onSettings({ ...settings, bank, personName: name.trim() });
    } finally {
      setSaving(false);
    }
  };

  return (
    <Wrap data-tauri-drag-region>
      <Panel>
        <header>
          <img src={logo} alt="" />
          <h1>{t('setup.title')}</h1>
          <p>{t('setup.intro')}</p>
        </header>

        <Field>
          <FieldLabel>{t('setup.bank')}</FieldLabel>
          <BankGrid>
            {BANKS.map(option => (
              <BankCard key={option.id} $selected={bank === option.id} onClick={() => setBank(option.id)}>
                <strong>{option.name}</strong>
                <span>{t(option.hint)}</span>
              </BankCard>
            ))}
          </BankGrid>
        </Field>

        <Field>
          <FieldLabel>{t('setup.name')}</FieldLabel>
          <Input
            value={name}
            placeholder={t('setup.namePlaceholder')}
            onChange={event => setName(event.target.value)}
            onKeyDown={event => event.key === 'Enter' && ready && start()}
          />
        </Field>

        <Button $variant="primary" $size="lg" disabled={!ready || saving} onClick={start}>
          {t('setup.start')}
        </Button>
        <Text $tone="faint" $size="sm">
          {t('setup.privacy')}
        </Text>
      </Panel>
    </Wrap>
  );
};

export { SetupScreen };
