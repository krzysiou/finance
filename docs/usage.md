# Using the app

## First start

Choose your bank (Pekao or mBank) and enter your name. The name is written next to the transactions you share and in exports. Both can be changed later in Settings.

## Importing

Open **Uploads** and drop a CSV file or click to choose files. The app reads the file for your selected bank. If you pick the wrong bank's file, it says which bank it looks like.

Uploads can overlap freely: a November–December file followed by a whole-year file adds only the transactions you don't already have, and the same file twice adds nothing. Each transaction is stored once; two identical rows within one file (say, two coffees at the same price on one day) are both kept, and are matched up one-to-one when a later file contains them again. Every upload remembers all the rows its file held, so *Show transactions* on the year file lists the whole year, and deleting an upload only removes transactions that no other upload contains.

Rename an upload with the pencil on the Uploads screen (Enter saves, Esc cancels). Only the label changes.

How each bank's data is read:

- **mBank**: `;` separated, Windows-1250 or UTF-8. Card purchases are cleaned up (city suffix removed).
- **Pekao**: header-based, `dd.mm.yyyy` dates. Rows in currencies other than PLN are skipped with a warning.

The booking date is used as the transaction date.

## Categories

Each transaction is categorized in this order:

1. A rule you created by editing a transaction (remembered by description).
2. Transfers between your own accounts.
3. Salary keywords.
4. Known merchants.
5. The bank's own category, mapped to this app's categories.
6. A fallback: "Inne wydatki" or "Inne wpływy".

The category list is fixed and can't be extended. The categories are shown in the language you picked (for example *Żywność* appears as *Groceries* in English), but they are always stored, imported and exported under their Polish names.

## Shared or personal

Nothing is shared automatically. Every transaction starts out personal, and you share the ones you want: click the Personal / Shared badge in the Transactions list, or open a transaction and choose Shared. Sharing is never copied to other transactions, not even similar ones, and no category implies it.

## Language

Settings has a language switch (System, English, Polski). It changes the app's text and date formats only. Reading bank CSV files and writing exports always use the Polish formats, so a file imported or exported with the app in English is identical to one made with the app in Polish. Messages that come from reading a file, such as skipped rows, are in English.

## Export

Use **Export** on the Transactions screen. The CSV uses `;`, a UTF-8 BOM, CRLF, decimal commas and `dd.mm.yyyy` dates, with columns `DATA;TYP;KATEGORIA;ILOŚĆ;OSOBA;WSPÓLNE;OPIS`. The first row holds the column names. If you paste it into a spreadsheet with a category dropdown, update the dropdown to this app's category list.

## Adding a transaction by hand

For cash and anything else no statement holds, use **Add transaction** on the Uploads screen. Each row of the transaction list says where it came from: a file (hover to see which), a manual entry, or another person through the shared folder. Hand-made entries also appear together on the Uploads screen as "Added by hand"; deleting that row deletes them all. They are not matched against bank statements, so do not add by hand what a statement will bring in later.

## Importing an old spreadsheet

A spreadsheet saved as CSV with the columns `DATA;TYP;KATEGORIA;ILOŚĆ;OSOBA;WSPÓLNE;OPIS` (the layout Export writes) can be uploaded like a bank file. Comma-separated files and tables that start further right than column A work too. Every row is imported: the `OSOBA` column is ignored, so remove other people's rows from the file first. `Tak` in `WSPÓLNE` keeps a row shared, and the spreadsheet's categories are mapped to the app's. Categories without a match are placed by merchant name, otherwise under "Other", and the upload banner lists them. Uploading the same file twice is safe.
