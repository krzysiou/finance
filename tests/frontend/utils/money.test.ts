import { describe, expect, it } from 'vitest';

import { formatMoney, formatMoneyCompact, formatSigned, parseAmount } from '@/utils/money';

const plain = (text: string): string => text.replace(/\s/g, ' ');

describe('money', () => {
  it('formats cents as złoty', () => {
    expect(plain(formatMoney(123_456))).toBe('1234,56 zł');
    expect(plain(formatMoney(1_234_567))).toBe('12 345,67 zł');
    expect(plain(formatMoney(5))).toBe('0,05 zł');
    expect(plain(formatMoney(0))).toBe('0,00 zł');
  });

  it('formats whole złoty for tight spaces', () => {
    expect(plain(formatMoneyCompact(123_456))).toBe('1235 zł');
  });

  it('signs amounts with a real minus', () => {
    expect(plain(formatSigned(-3_550))).toBe('−35,50 zł');
    expect(plain(formatSigned(120_000))).toBe('+1200,00 zł');
    expect(plain(formatSigned(0))).toBe('0,00 zł');
  });

  it('reads typed amounts', () => {
    expect(parseAmount('12')).toBe(1200);
    expect(parseAmount('12,5')).toBe(1250);
    expect(parseAmount(' 1 234.56 zł ')).toBe(123_456);
    expect(parseAmount('1.097,10')).toBe(109_710);
    for (const bad of ['', '0', '-5', 'abc', '1,234', '154,99335,2']) {
      expect(parseAmount(bad)).toBeNull();
    }
  });
});
