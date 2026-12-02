import { describe, expect, it } from 'vitest';

import { setLanguage } from '@/i18n/locale';
import {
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
} from '@/utils/dates';

describe('months', () => {
  it('parses and formats month keys', () => {
    expect(parseMonth('2026-10')).toEqual({ year: 2026, month: 10 });
    expect(parseMonth('2026-13')).toBeNull();
    expect(parseMonth('')).toBeNull();
    expect(parseMonth('October')).toBeNull();
    expect(monthKey({ year: 2026, month: 3 })).toBe('2026-03');
  });

  it('shifts across year boundaries', () => {
    expect(shiftMonth({ year: 2026, month: 12 }, 1)).toEqual({ year: 2027, month: 1 });
    expect(shiftMonth({ year: 2026, month: 1 }, -1)).toEqual({ year: 2025, month: 12 });
    expect(shiftMonth({ year: 2026, month: 5 }, 14)).toEqual({ year: 2027, month: 7 });
    expect(shiftMonth({ year: 2026, month: 5 }, 0)).toEqual({ year: 2026, month: 5 });
  });

  it('labels and ranges a month', () => {
    expect(monthLabel({ year: 2026, month: 10 })).toBe('October 2026');
    expect(monthRange({ year: 2026, month: 2 })).toEqual({ from: '2026-02-01', to: '2026-02-28' });
    expect(monthRange({ year: 2028, month: 2 })).toEqual({ from: '2028-02-01', to: '2028-02-29' });
    expect(monthRange({ year: 2026, month: 12 })).toEqual({ from: '2026-12-01', to: '2026-12-31' });
  });

  it('finds the month of a date', () => {
    expect(monthOf(new Date(2026, 9, 15))).toEqual({ year: 2026, month: 10 });
  });
});

describe('dates', () => {
  it('formats dates', () => {
    expect(todayIso(new Date(2026, 0, 5, 23, 30))).toBe('2026-01-05');
    expect(longDate('2026-10-05')).toBe('5 Oct 2026');
  });

  it('formats ranges', () => {
    expect(dateRange('2026-10-01', '2026-10-31')).toBe('1 Oct 2026 – 31 Oct 2026');
    expect(dateRange('2026-10-01', '2026-10-01')).toBe('1 Oct 2026');
    expect(dateRange(null, null)).toBe('—');
  });

  it('formats relative times', () => {
    const now = new Date('2026-11-26T12:00:00Z');
    expect(relativeTime('2026-11-26T11:59:40Z', now)).toBe('just now');
    expect(relativeTime('2026-11-26T11:30:00Z', now)).toBe('30 min ago');
    expect(relativeTime('2026-11-26T09:00:00Z', now)).toBe('3 hr ago');
    expect(relativeTime('2026-11-24T12:00:00Z', now)).toBe('2 days ago');
    expect(relativeTime('2026-01-02T12:00:00Z', now)).toBe('2 Jan 2026');
    expect(relativeTime('garbage', now)).toBe('');
  });
});

describe('dates in Polish', () => {
  const inPolish = (run: () => void) => {
    setLanguage('pl');
    try {
      run();
    } finally {
      setLanguage('en');
    }
  };

  it('follows the interface language', () => {
    inPolish(() => {
      expect(monthLabel({ year: 2026, month: 10 })).toBe('październik 2026');
      expect(longDate('2026-10-05')).toBe('5 paź 2026');
      expect(relativeTime('2026-11-26T11:59:40Z', new Date('2026-11-26T12:00:00Z'))).toBe('przed chwilą');
      expect(relativeTime('2026-11-26T09:00:00Z', new Date('2026-11-26T12:00:00Z'))).toContain('3');
    });
  });

  it('keeps month keys and ranges the same in every language', () => {
    inPolish(() => {
      expect(monthKey({ year: 2026, month: 10 })).toBe('2026-10');
      expect(monthRange({ year: 2026, month: 2 })).toEqual({ from: '2026-02-01', to: '2026-02-28' });
    });
  });
});
