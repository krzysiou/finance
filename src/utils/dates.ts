import { getLanguage, getLocale } from '@/i18n/locale';
import { translate } from '@/i18n/translate';

type MonthKey = { year: number; month: number };

const formatters = new Map<string, Intl.DateTimeFormat>();

/**
 * Date formatter for the current interface language, created once per language.
 */
const formatter = (name: string, options: Intl.DateTimeFormatOptions): Intl.DateTimeFormat => {
  const locale = getLocale();
  const key = `${locale}|${name}`;
  let found = formatters.get(key);
  if (!found) {
    found = new Intl.DateTimeFormat(locale, { ...options, timeZone: 'UTC' });
    formatters.set(key, found);
  }
  return found;
};

const monthName = () => formatter('month', { month: 'long', year: 'numeric' });
const longFormat = () => formatter('long', { day: 'numeric', month: 'short', year: 'numeric' });

/**
 * Parses "2026-10" into its year and month.
 */
const parseMonth = (key: string): MonthKey | null => {
  const match = /^(\d{4})-(\d{2})$/.exec(key);
  if (!match) {
    return null;
  }

  const year = Number(match[1]);
  const month = Number(match[2]);
  return month >= 1 && month <= 12 ? { year, month } : null;
};

/**
 * "2026-10" for a year and month.
 */
const monthKey = ({ year, month }: MonthKey): string => `${year}-${String(month).padStart(2, '0')}`;

/**
 * The month `delta` months away.
 */
const shiftMonth = ({ year, month }: MonthKey, delta: number): MonthKey => {
  const index = year * 12 + (month - 1) + delta;
  return { year: Math.floor(index / 12), month: (index % 12) + 1 };
};

/**
 * The month containing `date`.
 */
const monthOf = (date: Date = new Date()): MonthKey => ({ year: date.getFullYear(), month: date.getMonth() + 1 });

/**
 * "October 2026".
 */
const monthLabel = (key: MonthKey): string => monthName().format(new Date(Date.UTC(key.year, key.month - 1, 1)));

/**
 * First and last day of a month as "yyyy-mm-dd", for transaction filters.
 */
const monthRange = ({ year, month }: MonthKey): { from: string; to: string } => {
  const last = new Date(Date.UTC(year, month, 0)).getUTCDate();
  const prefix = monthKey({ year, month });
  return { from: `${prefix}-01`, to: `${prefix}-${String(last).padStart(2, '0')}` };
};

/**
 * Short weekday names from Monday to Sunday.
 */
const weekdayNames = (): string[] => {
  const format = formatter('weekday', { weekday: 'short' });
  // 5 January 2026 was a Monday.
  return Array.from({ length: 7 }, (_, day) => format.format(new Date(Date.UTC(2026, 0, 5 + day))));
};

/**
 * Today on this computer's clock, as "yyyy-mm-dd".
 */
const todayIso = (now: Date = new Date()): string =>
  `${monthKey(monthOf(now))}-${String(now.getDate()).padStart(2, '0')}`;

/**
 * "5 Oct 2026" for a "yyyy-mm-dd" date.
 */
const longDate = (iso: string): string => longFormat().format(new Date(`${iso}T00:00:00Z`));

/**
 * "5 Oct 2026 – 30 Nov 2026", or the single date when both ends match.
 */
const dateRange = (from: string | null, to: string | null): string => {
  if (!from || !to) {
    return '—';
  }
  return from === to ? longDate(from) : `${longDate(from)} – ${longDate(to)}`;
};

/**
 * "just now", "3 hours ago" or the date, for an ISO timestamp, in the
 * interface language.
 */
const relativeTime = (iso: string, now: Date = new Date()): string => {
  const date = new Date(iso);
  const seconds = Math.round((now.getTime() - date.getTime()) / 1000);
  if (Number.isNaN(seconds)) {
    return '';
  }
  if (seconds < 60) {
    return translate(getLanguage(), 'time.now');
  }

  const relative = new Intl.RelativeTimeFormat(getLocale(), { numeric: 'always', style: 'short' });
  const minutes = Math.round(seconds / 60);
  if (minutes < 60) {
    return relative.format(-minutes, 'minute');
  }

  const hours = Math.round(minutes / 60);
  if (hours < 24) {
    return relative.format(-hours, 'hour');
  }

  const days = Math.round(hours / 24);
  return days < 7 ? relative.format(-days, 'day') : longFormat().format(date);
};

export type { MonthKey };
export {
  dateRange,
  longDate,
  monthKey,
  monthLabel,
  monthOf,
  monthRange,
  parseMonth,
  relativeTime,
  shiftMonth,
  todayIso,
  weekdayNames,
};
