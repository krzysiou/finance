import { describe, expect, it } from 'vitest';

import { addDays, addMonths, monthGrid } from '@/utils/calendar';

describe('calendar', () => {
  it('moves by days across months and years', () => {
    expect(addDays('2026-12-31', 1)).toBe('2027-01-01');
    expect(addDays('2026-03-01', -1)).toBe('2026-02-28');
  });

  it('moves by months without overflowing a short month', () => {
    expect(addMonths('2026-01-31', 1)).toBe('2026-02-28');
    expect(addMonths('2026-01-15', -1)).toBe('2025-12-15');
    expect(addMonths('2028-02-29', 12)).toBe('2029-02-28');
  });

  it('shows six whole weeks starting on Monday', () => {
    const days = monthGrid({ year: 2026, month: 12 });
    expect(days).toHaveLength(42);
    expect(days[0]).toBe('2026-11-30');
    expect(days[1]).toBe('2026-12-01');
    expect(days[41]).toBe('2027-01-10');
  });
});
