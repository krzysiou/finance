import { describe, expect, it } from 'vitest';

import { exportFileName } from '@/utils/display-format';

describe('display format', () => {
  it('builds export file names from language-independent labels', () => {
    expect(exportFileName('2026-10')).toBe('transactions-2026-10.csv');
    expect(exportFileName('all')).toBe('transactions-all.csv');
    expect(exportFileName('mbank (1).csv')).toBe('transactions-mbank-1-csv.csv');
    expect(exportFileName('upload')).toBe('transactions-upload.csv');
  });
});
