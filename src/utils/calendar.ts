import type { MonthKey } from '@/utils/dates';

/** Rows of a month view: enough for any month, so its height never changes. */
const WEEKS = 6;

const toDate = (iso: string): Date => new Date(`${iso}T00:00:00Z`);
const toIso = (date: Date): string => date.toISOString().slice(0, 10);

/**
 * The "yyyy-mm-dd" date `days` away.
 */
const addDays = (iso: string, days: number): string => {
  const date = toDate(iso);
  date.setUTCDate(date.getUTCDate() + days);
  return toIso(date);
};

/**
 * The same day `months` away, or the last day of that month when it is shorter.
 */
const addMonths = (iso: string, months: number): string => {
  const date = toDate(iso);
  const day = date.getUTCDate();
  date.setUTCDate(1);
  date.setUTCMonth(date.getUTCMonth() + months);
  const last = new Date(Date.UTC(date.getUTCFullYear(), date.getUTCMonth() + 1, 0)).getUTCDate();
  date.setUTCDate(Math.min(day, last));
  return toIso(date);
};

/**
 * The days shown for a month: whole weeks from Monday, including the days of
 * the neighboring months that fill them up.
 */
const monthGrid = ({ year, month }: MonthKey): string[] => {
  const first = new Date(Date.UTC(year, month - 1, 1));
  const lead = (first.getUTCDay() + 6) % 7;
  const start = addDays(toIso(first), -lead);
  return Array.from({ length: WEEKS * 7 }, (_, index) => addDays(start, index));
};

export { addDays, addMonths, monthGrid };
