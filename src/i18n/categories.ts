import type { Language } from '@/i18n/locale';

/**
 * Categories are stored, imported and exported under their Polish names, as in
 * the spreadsheet. These are the English names shown in the interface for the
 * built-in ones. Categories you add yourself are shown as you typed them.
 */
const ENGLISH_NAMES: Record<string, string> = {
  Żywność: 'Groceries',
  'Restauracje i kawiarnie': 'Restaurants & cafés',
  Mieszkanie: 'Housing',
  'Media i internet': 'Utilities & internet',
  Transport: 'Transport',
  Zdrowie: 'Health',
  'Uroda i higiena': 'Beauty & hygiene',
  Odzież: 'Clothing',
  Rozrywka: 'Entertainment',
  Wakacje: 'Holidays',
  Dzieci: 'Children',
  Edukacja: 'Education',
  'Prezenty i okazje': 'Gifts & occasions',
  'Rachunki i opłaty': 'Bills & fees',
  'Inne wydatki': 'Other expenses',
  Wynagrodzenie: 'Salary',
  'Inne wpływy': 'Other income',
  'Przelewy własne': 'Own transfers',
};

/**
 * The name to show for a stored category name. Only what is shown changes:
 * filters, rules, imports and exports keep using the stored name.
 */
const categoryLabel = (language: Language, name: string): string =>
  language === 'en' ? (ENGLISH_NAMES[name] ?? name) : name;

export { categoryLabel, ENGLISH_NAMES };
