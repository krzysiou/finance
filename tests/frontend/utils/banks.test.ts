import { describe, expect, it } from 'vitest';

import { BANKS, bankName } from '@/utils/banks';

describe('banks', () => {
  it('offers Pekao and mBank', () => {
    expect(BANKS.map(bank => bank.id)).toEqual(['pekao', 'mbank']);
  });

  it('names banks and passes unknown ids through', () => {
    expect(bankName('mbank')).toBe('mBank');
    expect(bankName('pekao')).toBe('Pekao');
    expect(bankName('other')).toBe('other');
  });
});
