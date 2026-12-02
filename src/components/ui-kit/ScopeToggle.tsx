import { Segmented } from '@/components/ui-kit/Form.styles';
import { useI18n } from '@/i18n/I18n';

type Scope = 'personal' | 'shared';

type Props = {
  value: Scope;
  onChange: (scope: Scope) => void;
};

/**
 * The Personal / Shared switch at the top of the Overview and Transactions.
 */
const ScopeToggle = ({ value, onChange }: Props) => {
  const { t } = useI18n();
  return (
    <Segmented>
      <button type="button" aria-pressed={value === 'personal'} onClick={() => onChange('personal')}>
        {t('overview.scope.personal')}
      </button>
      <button type="button" aria-pressed={value === 'shared'} onClick={() => onChange('shared')}>
        {t('overview.scope.shared')}
      </button>
    </Segmented>
  );
};

export type { Scope };
export { ScopeToggle };
