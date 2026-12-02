import { invoke } from '@tauri-apps/api/core';

import type {
  AppInfo,
  Category,
  ImportOutcome,
  ImportRecord,
  MonthSummary,
  NewTransaction,
  Settings,
  SharedMonth,
  SyncReport,
  TransactionFilter,
  TransactionPage,
  TransactionPatch,
  UpdateResult,
} from '@/services/tauri-bridge/types';

import { getLanguage } from '@/i18n/locale';
import { translate } from '@/i18n/translate';

/**
 * Typed wrappers around the Rust commands in `src-tauri/src/commands/`.
 */
const api = {
  appInfo: () => invoke<AppInfo>('app_info'),
  getSettings: () => invoke<Settings>('get_settings'),
  saveSettings: (settings: Settings) => invoke<Settings>('save_settings', { settings }),
  revealDataDir: () => invoke<void>('reveal_data_dir'),

  listCategories: () => invoke<Category[]>('list_categories'),

  importFiles: (paths: string[]) => invoke<ImportOutcome[]>('import_files', { paths }),
  listImports: () => invoke<ImportRecord[]>('list_imports'),
  renameImport: (id: number, name: string) => invoke<void>('rename_import', { id, name }),
  deleteImport: (id: number) => invoke<void>('delete_import', { id }),

  listTransactions: (filter: TransactionFilter) => invoke<TransactionPage>('list_transactions', { filter }),
  addTransaction: (entry: NewTransaction) => invoke<number>('add_transaction', { entry }),
  updateTransaction: (id: number, patch: TransactionPatch, remember: boolean) =>
    invoke<UpdateResult>('update_transaction', { id, patch, remember }),
  deleteTransaction: (id: number) => invoke<void>('delete_transaction', { id }),
  monthSummary: (year: number, month: number, includeInternal: boolean) =>
    invoke<MonthSummary>('month_summary', { year, month, includeInternal }),
  availableMonths: () => invoke<string[]>('available_months'),
  exportTransactions: (filter: TransactionFilter, destination: string) =>
    invoke<number>('export_transactions', { filter, destination }),

  syncNow: (background: boolean) => invoke<SyncReport>('sync_now', { background }),
  sharedMonths: () => invoke<string[]>('shared_months'),
  sharedMonth: (year: number, month: number, includeInternal: boolean) =>
    invoke<SharedMonth>('shared_month', { year, month, includeInternal }),
};

/**
 * Turns anything thrown by `invoke` into a readable message.
 */
const errorMessage = (error: unknown): string => {
  if (typeof error === 'string') {
    return error;
  }
  if (error instanceof Error) {
    return error.message;
  }
  return translate(getLanguage(), 'common.error');
};

export { api, errorMessage };
