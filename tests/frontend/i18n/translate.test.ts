import { describe, expect, it } from 'vitest';

import { resolveLanguage } from '@/i18n/locale';
import { en } from '@/i18n/messages.en';
import { pl } from '@/i18n/messages.pl';
import { translate, translatePlural } from '@/i18n/translate';

const placeholders = (text: string): string[] => [...text.matchAll(/\{(\w+)\}/g)].map(match => String(match[1])).sort();

describe('messages', () => {
  it('has a Polish message for every English one, with the same values', () => {
    for (const [key, text] of Object.entries(en)) {
      expect(pl[key], key).toBeTypeOf('string');
      expect(placeholders(String(pl[key])), key).toEqual(placeholders(text));
    }
  });

  it('has no Polish messages without an English one', () => {
    const plural = /\.(one|few|many|other)$/;
    for (const key of Object.keys(pl)) {
      const known = key in en || (plural.test(key) && `${key.replace(plural, '')}.other` in en);
      expect(known, key).toBe(true);
    }
  });

  it('gives every plural message an "other" form in both languages', () => {
    for (const key of Object.keys(en).filter(item => item.endsWith('.one'))) {
      const base = key.replace(/\.one$/, '');
      expect(en[`${base}.other` as keyof typeof en], base).toBeTypeOf('string');
      for (const form of ['one', 'few', 'many', 'other']) {
        expect(pl[`${base}.${form}`], `${base}.${form}`).toBeTypeOf('string');
      }
    }
  });
});

describe('translate', () => {
  it('fills in values and falls back to the key', () => {
    expect(translate('en', 'nav.theme', { theme: 'Dark' })).toBe('Theme: Dark');
    expect(translate('pl', 'nav.theme', { theme: 'Ciemny' })).toBe('Motyw: Ciemny');
    expect(translate('en', 'no.such.key')).toBe('no.such.key');
  });

  it('pluralizes in English', () => {
    expect(translatePlural('en', 'transactions.count', 1)).toBe('1 transaction');
    expect(translatePlural('en', 'transactions.count', 3)).toBe('3 transactions');
  });

  it('pluralizes in Polish', () => {
    expect(translatePlural('pl', 'transactions.count', 1)).toBe('1 transakcja');
    expect(translatePlural('pl', 'transactions.count', 2)).toBe('2 transakcje');
    expect(translatePlural('pl', 'transactions.count', 5)).toBe('5 transakcji');
    expect(translatePlural('pl', 'transactions.count', 22)).toBe('22 transakcje');
    expect(translatePlural('pl', 'transactions.count', 12)).toBe('12 transakcji');
  });
});

describe('resolveLanguage', () => {
  it('follows the system only when asked to', () => {
    expect(resolveLanguage('system', 'pl-PL')).toBe('pl');
    expect(resolveLanguage('system', 'en-US')).toBe('en');
    expect(resolveLanguage('system', 'de-DE')).toBe('en');
    expect(resolveLanguage('en', 'pl-PL')).toBe('en');
    expect(resolveLanguage('pl', 'en-US')).toBe('pl');
  });
});
