import type { MessageKey } from '@/i18n/translate';
import type { BankId } from '@/services/tauri-bridge/types';

type BankOption = {
  id: Exclude<BankId, ''>;
  name: string;
  hint: MessageKey;
};

const BANKS: BankOption[] = [
  { id: 'pekao', name: 'Pekao', hint: 'bank.pekao.hint' },
  { id: 'mbank', name: 'mBank', hint: 'bank.mbank.hint' },
];

/**
 * Display name of a bank id; unknown ids are returned as they are.
 */
const bankName = (id: string): string => BANKS.find(bank => bank.id === id)?.name ?? id;

export type { BankOption };
export { BANKS, bankName };
