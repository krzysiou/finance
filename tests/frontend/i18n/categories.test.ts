import { readFileSync } from 'node:fs';

import { describe, expect, it } from 'vitest';

import { categoryLabel, ENGLISH_NAMES } from '@/i18n/categories';

describe('categoryLabel', () => {
  it('keeps the stored Polish name in Polish', () => {
    expect(categoryLabel('pl', 'Żywność')).toBe('Żywność');
  });

  it('translates built-in categories to English', () => {
    expect(categoryLabel('en', 'Żywność')).toBe('Groceries');
    expect(categoryLabel('en', 'Przelewy własne')).toBe('Own transfers');
  });

  it('leaves categories you added untouched', () => {
    expect(categoryLabel('en', 'Zwierzaki')).toBe('Zwierzaki');
  });

  it('has an English name for every built-in category in the database seed', () => {
    const source = readFileSync('src-tauri/src/storage/db.rs', 'utf8');
    const seeded = [...source.matchAll(/\('([^']+)', '(?:expense|income|internal)', 1, \d+\)/g)].map(
      match => match[1] ?? '',
    );
    expect(seeded.length).toBe(18);
    for (const name of seeded) {
      expect(ENGLISH_NAMES[name], name).toBeTruthy();
    }
  });
});
