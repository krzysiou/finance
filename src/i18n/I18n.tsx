import type { ReactNode } from 'react';

import { createContext, useCallback, useContext, useMemo } from 'react';

import type { Language, LanguagePreference } from '@/i18n/locale';
import type { MessageKey, Params } from '@/i18n/translate';

import { categoryLabel } from '@/i18n/categories';
import { resolveLanguage, setLanguage } from '@/i18n/locale';
import { translate, translatePlural } from '@/i18n/translate';

type I18nValue = {
  language: Language;
  /** Message by key. */
  t: (key: MessageKey, params?: Params) => string;
  /** Plural message: `base` needs `.one` and `.other` (and `.few`, `.many` in Polish). */
  tn: (base: string, count: number, params?: Params) => string;
  /** The name to show for a stored category name. */
  category: (name: string) => string;
};

const I18nContext = createContext<I18nValue | null>(null);

type Props = {
  preference: LanguagePreference;
  children: ReactNode;
};

/**
 * Provides translations for the chosen language ("system" follows the Mac).
 * The module-level language is set while rendering so date formatters used
 * outside components agree with the components below.
 */
const I18nProvider = ({ preference, children }: Props) => {
  const language = resolveLanguage(preference);
  setLanguage(language);

  const t = useCallback((key: MessageKey, params?: Params) => translate(language, key, params), [language]);
  const tn = useCallback(
    (base: string, count: number, params?: Params) => translatePlural(language, base, count, params),
    [language],
  );

  const category = useCallback((name: string) => categoryLabel(language, name), [language]);

  const value = useMemo(() => ({ language, t, tn, category }), [language, t, tn, category]);
  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
};

/**
 * Translation helpers for the current language.
 */
const useI18n = (): I18nValue => {
  const value = useContext(I18nContext);
  if (!value) {
    throw new Error('useI18n must be used inside I18nProvider');
  }
  return value;
};

export { I18nProvider, useI18n };
