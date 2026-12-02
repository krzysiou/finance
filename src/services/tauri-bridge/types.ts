import type { LanguagePreference } from '@/i18n/locale';

type ThemePreference = 'system' | 'light' | 'dark';
type BankId = 'pekao' | 'mbank' | '';
type Density = 'comfortable' | 'compact';

type Settings = {
  theme: ThemePreference;
  bank: BankId;
  personName: string;
  language: LanguagePreference;
  syncFolder: string;
  /** The NAS the shared folder is on, used to mount the share when it is missing. */
  syncHost: string;
  sidebarHidden: boolean;
  expenseCategoriesHidden: boolean;
  incomeCategoriesHidden: boolean;
  palette: string;
  font: string;
  density: Density;
};

type AppInfo = {
  version: string;
  dataDir: string;
  databasePath: string;
};

type CategoryKind = 'expense' | 'income' | 'internal';

type Category = {
  name: string;
  kind: CategoryKind;
  builtin: boolean;
};

type Transaction = {
  id: number;
  importId: number;
  fileName: string;
  /** Typed in by hand rather than read from a file. */
  manual: boolean;
  date: string;
  amountCents: number;
  description: string;
  rawDescription: string;
  category: string;
  shared: boolean;
  /** Who shared it, when it belongs to somebody else. */
  person: string | null;
};

type TransactionKind = 'expense' | 'income';

type TransactionFilter = {
  from?: string;
  to?: string;
  kind?: TransactionKind;
  category?: string;
  search?: string;
  importId?: number;
  shared?: boolean;
  includeOthers?: boolean;
  person?: string;
  limit?: number;
  offset?: number;
};

type TransactionPage = {
  items: Transaction[];
  total: number;
  incomeCents: number;
  expenseCents: number;
  warning: string | null;
  people: string[];
};

type TransactionPatch = {
  description?: string;
  category?: string;
  shared?: boolean;
};

type UpdateResult = {
  transaction: Transaction;
  similarUpdated: number;
};

type CategoryTotal = {
  category: string;
  cents: number;
  count: number;
};

type MonthSummary = {
  year: number;
  month: number;
  incomeCents: number;
  expenseCents: number;
  balanceCents: number;
  transactionCount: number;
  internalCount: number;
  income: CategoryTotal[];
  expenses: CategoryTotal[];
};

type ImportRecord = {
  id: number;
  fileName: string;
  bank: string;
  importedAt: string;
  rowCount: number;
  newCount: number;
  duplicateCount: number;
  dateFrom: string | null;
  dateTo: string | null;
};

type ImportReport = {
  importId: number | null;
  fileName: string;
  rowCount: number;
  newCount: number;
  duplicateCount: number;
  warnings: string[];
};

type ImportOutcome = {
  fileName: string;
  report: ImportReport | null;
  error: string | null;
};

type SyncReport = {
  pushed: number;
  people: number;
  merged: number;
  syncedAt: string;
  revision: string;
};

type PersonTotal = {
  person: string;
  incomeCents: number;
  expenseCents: number;
  count: number;
};

type Settlement = {
  from: string;
  to: string;
  cents: number;
};

type SharedTransaction = {
  date: string;
  person: string;
  category: string;
  description: string;
  amountCents: number;
};

type SharedMonth = {
  summary: MonthSummary;
  people: PersonTotal[];
  settlement: Settlement | null;
  transactions: SharedTransaction[];
};

/** A transaction typed in by hand. Expenses have negative amounts. */
type NewTransaction = {
  date: string;
  amountCents: number;
  description: string;
  category: string;
  shared: boolean;
};

export type {
  AppInfo,
  BankId,
  Category,
  CategoryKind,
  CategoryTotal,
  Density,
  ImportOutcome,
  ImportRecord,
  ImportReport,
  MonthSummary,
  NewTransaction,
  PersonTotal,
  Settings,
  Settlement,
  SharedMonth,
  SharedTransaction,
  SyncReport,
  ThemePreference,
  Transaction,
  TransactionFilter,
  TransactionKind,
  TransactionPage,
  TransactionPatch,
  UpdateResult,
};
