/**
 * File name suggested for an export: "transactions-2026-10.csv". The label
 * must not depend on the interface language.
 */
const exportFileName = (label: string): string =>
  `transactions-${label
    .replace(/[^a-z0-9]+/gi, '-')
    .replace(/^-|-$/g, '')
    .toLowerCase()}.csv`;

export { exportFileName };
