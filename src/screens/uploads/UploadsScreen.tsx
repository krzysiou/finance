import { useEffect, useRef, useState } from 'react';
import { Download, FileUp, ListOrdered, Pencil, Plus, Trash2 } from 'lucide-react';

import type { ImportRecord, Settings } from '@/services/tauri-bridge/types';

import { useImports } from '@/app/state/Imports';
import { useNavigation } from '@/app/state/Navigation';
import { ExportDialog } from '@/components/export/ExportDialog';
import { Button, IconButton } from '@/components/ui-kit/Button.styles';
import { ConfirmDialog } from '@/components/ui-kit/ConfirmDialog';
import {
  EmptyState,
  ErrorBanner,
  InfoBanner,
  Spinner,
  SuccessBanner,
  WarningBanner,
} from '@/components/ui-kit/Feedback';
import { Chip, Input } from '@/components/ui-kit/Form.styles';
import { Page, PageHeader, Row } from '@/components/ui-kit/Layout.styles';
import { Table, TableCard } from '@/components/ui-kit/Table.styles';
import { Text } from '@/components/ui-kit/Text.styles';
import { useLedgerChanged } from '@/hooks/UseLedgerChanged';
import { useResource } from '@/hooks/UseResource';
import { useI18n } from '@/i18n/I18n';
import { AddTransactionDialog } from '@/screens/uploads/AddTransactionDialog';
import { Actions, DropZone, FileCell, Results } from '@/screens/uploads/UploadsScreen.styles';
import { api, errorMessage } from '@/services/tauri-bridge/commands';
import { bankName } from '@/utils/banks';
import { dateRange, relativeTime } from '@/utils/dates';
import { exportFileName } from '@/utils/display-format';

type Props = {
  settings: Settings;
};

/**
 * Upload statements and see every file that was ever imported.
 */
const UploadsScreen = ({ settings }: Props) => {
  const { t, tn } = useI18n();
  const { importing, outcomes, failure, chooseFiles, dismiss } = useImports();
  const { navigate } = useNavigation();
  const history = useResource('imports', api.listImports);

  // The result of an upload is shown once: coming back to this screen later
  // starts clean, unless an upload is still running.
  const importingRef = useRef(importing);
  importingRef.current = importing;
  useEffect(() => {
    if (!importingRef.current) {
      dismiss();
    }
  }, [dismiss]);

  const [adding, setAdding] = useState(false);
  const [added, setAdded] = useState(false);
  const [exporting, setExporting] = useState<ImportRecord | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [renaming, setRenamingState] = useState<{ id: number; name: string } | null>(null);
  // Mirrors `renaming` so Enter, Escape and the blur that follows them never save twice or save a cancelled edit.
  const pending = useRef<{ id: number; name: string } | null>(null);
  const setRenaming = (edit: { id: number; name: string } | null) => {
    pending.current = edit;
    setRenamingState(edit);
  };

  const [deleting, setDeleting] = useState<ImportRecord | null>(null);

  // The upload holding hand-made entries has no file name of its own.
  const nameOf = (record: ImportRecord) => record.fileName || t('uploads.manualName');

  useLedgerChanged(() => history.reload());

  const remove = async (id: number) => {
    setError(null);
    try {
      await api.deleteImport(id);
      await history.reload();
    } catch (caught) {
      setError(errorMessage(caught));
    }
  };

  const saveName = async () => {
    const edit = pending.current;
    setRenaming(null);
    const current = history.data?.find(record => record.id === edit?.id);
    if (!edit || !current || edit.name.trim() === '' || edit.name.trim() === nameOf(current)) {
      return;
    }
    setError(null);
    try {
      await api.renameImport(edit.id, edit.name);
      await history.reload();
    } catch (caught) {
      setError(errorMessage(caught));
    }
  };

  const bank = bankName(settings.bank);

  return (
    <Page>
      <PageHeader>
        <div>
          <h1>{t('uploads.title')}</h1>
          <p>{t('uploads.subtitle')}</p>
        </div>
        <Row $gap={8}>
          <Button
            $variant="primary"
            onClick={() => {
              setAdded(false);
              setAdding(true);
            }}
          >
            <Plus size={15} /> {t('uploads.add')}
          </Button>
          <Button $variant="primary" onClick={chooseFiles} disabled={importing}>
            {importing ? <Spinner size={14} /> : <FileUp size={15} />} {t('uploads.upload')}
          </Button>
        </Row>
      </PageHeader>

      {failure || outcomes || error || added ? (
        <Results>
          {failure ? (
            <ErrorBanner
              action={
                <Button $size="sm" $variant="ghost" onClick={dismiss}>
                  {t('common.dismiss')}
                </Button>
              }
            >
              {failure}
            </ErrorBanner>
          ) : null}
          {error ? <ErrorBanner>{error}</ErrorBanner> : null}
          {added ? (
            <SuccessBanner
              action={
                <Button $size="sm" $variant="ghost" onClick={() => setAdded(false)}>
                  {t('common.dismiss')}
                </Button>
              }
            >
              {t('add.done')}
            </SuccessBanner>
          ) : null}
          {(outcomes ?? []).map(outcome => {
            if (outcome.error || !outcome.report) {
              return (
                <ErrorBanner key={outcome.fileName}>
                  <strong>{outcome.fileName}</strong>: {outcome.error}
                </ErrorBanner>
              );
            }

            const { report } = outcome;
            const text = (
              <>
                <strong>{report.fileName}</strong>:{' '}
                {report.newCount === 0
                  ? t('uploads.allDuplicates', { count: report.rowCount })
                  : t('uploads.added', {
                      count: tn('transactions.count', report.newCount),
                      duplicates:
                        report.duplicateCount > 0 ? t('uploads.alreadyImported', { count: report.duplicateCount }) : '',
                    })}
                {report.warnings.map(warning => (
                  <div key={warning}>{warning}</div>
                ))}
              </>
            );
            const close = (
              <Button key="dismiss" $size="sm" $variant="ghost" onClick={dismiss}>
                {t('common.dismiss')}
              </Button>
            );
            if (report.newCount === 0) {
              return (
                <InfoBanner key={report.fileName} action={close}>
                  {text}
                </InfoBanner>
              );
            }
            return report.warnings.length > 0 ? (
              <WarningBanner key={report.fileName} action={close}>
                {text}
              </WarningBanner>
            ) : (
              <SuccessBanner key={report.fileName} action={close}>
                {text}
              </SuccessBanner>
            );
          })}
        </Results>
      ) : null}

      <DropZone onClick={chooseFiles} disabled={importing}>
        <strong>{importing ? t('uploads.importing') : t('uploads.drop', { bank })}</strong>
        <span>{t('uploads.orClick')}</span>
        <small>{t('uploads.sheetHint')}</small>
      </DropZone>

      {history.data && history.data.length === 0 ? (
        <TableCard>
          <EmptyState icon={<FileUp size={24} />} title={t('uploads.empty.title')}>
            {t('uploads.empty.body', { bank })}
          </EmptyState>
        </TableCard>
      ) : (
        <TableCard>
          <Table>
            <thead>
              <tr>
                <th>{t('uploads.file')}</th>
                <th>{t('uploads.period')}</th>
                <th>{t('uploads.uploaded')}</th>
                <th className="num">{t('uploads.transactions')}</th>
                <th aria-label={t('uploads.actions')} />
              </tr>
            </thead>
            <tbody>
              {(history.data ?? []).map(record => (
                <tr key={record.id}>
                  <td className="wide">
                    {renaming?.id === record.id ? (
                      <Input
                        autoFocus
                        value={renaming.name}
                        maxLength={120}
                        aria-label={t('uploads.renameLabel')}
                        onChange={event => setRenaming({ id: record.id, name: event.target.value })}
                        onBlur={saveName}
                        onKeyDown={event => {
                          if (event.key === 'Enter') {
                            saveName();
                          } else if (event.key === 'Escape') {
                            event.stopPropagation();
                            setRenaming(null);
                          }
                        }}
                      />
                    ) : (
                      <FileCell>
                        <strong>{nameOf(record)}</strong>
                        <Chip>{record.bank === 'manual' ? t('uploads.manualChip') : bankName(record.bank)}</Chip>
                      </FileCell>
                    )}
                  </td>
                  <td className="muted nowrap">{dateRange(record.dateFrom, record.dateTo)}</td>
                  <td className="muted nowrap">{relativeTime(record.importedAt)}</td>
                  <td className="num">
                    {record.newCount}
                    {record.duplicateCount > 0 ? (
                      <Text $tone="faint" $size="sm">
                        {' '}
                        {t('uploads.skipped', { count: record.duplicateCount })}
                      </Text>
                    ) : null}
                  </td>
                  <td>
                    <Actions>
                      <IconButton
                        title={t('uploads.rename')}
                        aria-label={t('uploads.rename')}
                        onClick={() => setRenaming({ id: record.id, name: nameOf(record) })}
                      >
                        <Pencil size={16} />
                      </IconButton>
                      <IconButton
                        title={t('uploads.show')}
                        aria-label={t('uploads.show')}
                        onClick={() => navigate({ name: 'transactions', importId: record.id })}
                      >
                        <ListOrdered size={16} />
                      </IconButton>
                      <IconButton
                        title={t('common.export')}
                        aria-label={t('common.export')}
                        onClick={() => setExporting(record)}
                      >
                        <Download size={16} />
                      </IconButton>
                      <IconButton
                        $danger
                        title={t('uploads.deleteTitle')}
                        aria-label={t('uploads.deleteTitle')}
                        onClick={() => setDeleting(record)}
                      >
                        <Trash2 size={16} />
                      </IconButton>
                    </Actions>
                  </td>
                </tr>
              ))}
            </tbody>
          </Table>
        </TableCard>
      )}

      {adding ? (
        <AddTransactionDialog
          onClose={() => setAdding(false)}
          onAdded={() => {
            setAdding(false);
            setAdded(true);
            history.reload();
          }}
        />
      ) : null}

      {deleting ? (
        <ConfirmDialog
          title={t('uploads.deleteHeading')}
          message={t('uploads.deleteBody', { name: nameOf(deleting) })}
          confirmLabel={t('common.delete')}
          onClose={() => setDeleting(null)}
          onConfirm={() => {
            remove(deleting.id);
            setDeleting(null);
          }}
        />
      ) : null}

      {exporting ? (
        <ExportDialog
          filter={{ importId: exporting.id }}
          count={exporting.newCount}
          suggestedName={exportFileName(nameOf(exporting).replace(/\.csv$/i, ''))}
          onClose={() => setExporting(null)}
        />
      ) : null}
    </Page>
  );
};

export { UploadsScreen };
