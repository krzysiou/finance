const formatter = new Intl.NumberFormat('pl-PL', { style: 'currency', currency: 'PLN' });
const compactFormatter = new Intl.NumberFormat('pl-PL', {
  style: 'currency',
  currency: 'PLN',
  maximumFractionDigits: 0,
});

/**
 * Cents as złoty: "1 234,56 zł". Negative amounts keep their minus sign.
 */
const formatMoney = (cents: number): string => formatter.format(cents / 100);

/**
 * Whole złoty without grosze, for tight spaces: "1 235 zł".
 */
const formatMoneyCompact = (cents: number): string => compactFormatter.format(cents / 100);

/**
 * Signed amount for a list: "+1 200,00 zł" or "−35,50 zł" (a real minus sign).
 */
const formatSigned = (cents: number): string => {
  const text = formatter.format(Math.abs(cents) / 100);
  if (cents < 0) {
    return `−${text}`;
  }
  return cents > 0 ? `+${text}` : text;
};

/**
 * Cents from a typed amount such as "12", "12,50" or "1 097.10 zł". `null` for
 * anything else, including zero and negative numbers.
 */
const parseAmount = (input: string): number | null => {
  let text = input.replace(/\s|zł|pln/gi, '');
  // With both separators present, the one that comes last is the decimal one.
  if (text.includes(',') && text.includes('.')) {
    text = text.split(text.lastIndexOf(',') > text.lastIndexOf('.') ? '.' : ',').join('');
  }
  const match = /^(\d{1,9})(?:[.,](\d{0,2}))?$/.exec(text);
  if (!match) {
    return null;
  }
  const cents = Number(match[1]) * 100 + Number((match[2] ?? '').padEnd(2, '0'));
  return cents > 0 ? cents : null;
};

export { formatMoney, formatMoneyCompact, formatSigned, parseAmount };
