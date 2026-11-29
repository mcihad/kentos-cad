// The portal's tables (docs/adr/9005): ReUI's data grid on TanStack Table 9, in Turkish. A list the server pages
// (dossiers) is given its total and the page in the address; a short list is paged and sorted here.
import { type ColumnDef, type PaginationState, type SortingState, useTable } from '@tanstack/react-table';
import { type ReactNode, useMemo, useState } from 'react';
import { DataGrid, DataGridContainer, dataGridFeatures, type DataGridFeatures } from '@/components/reui/data-grid/data-grid';
import { DataGridPagination } from '@/components/reui/data-grid/data-grid-pagination';
import { DataGridScrollArea } from '@/components/reui/data-grid/data-grid-scroll-area';
import { DataGridTable } from '@/components/reui/data-grid/data-grid-table';
import type { DataGridI18nOverrides } from '@/components/reui/data-grid/data-grid-i18n';
import { cn } from '@/lib/utils';

/** A column of a portal table. */
export type Column<T extends object> = ColumnDef<DataGridFeatures, T, any>;

const TR: DataGridI18nOverrides = {
  labels: {
    sortAscending: 'Artan',
    sortDescending: 'Azalan',
    pinColumnStart: 'Sola sabitle',
    pinColumnEnd: 'Sağa sabitle',
    moveColumnStart: 'Sola taşı',
    moveColumnEnd: 'Sağa taşı',
    columnsMenu: 'Sütunlar',
    unpinColumn: (title) => `${title} sütununu serbest bırak`,
    toggleColumns: 'Sütunları göster',
    rowCreate: 'Satır ekle',
    selectRow: 'Satırı seç',
    selectAll: 'Hepsini seç',
    expandRow: 'Satırı aç',
    collapseRow: 'Satırı kapat',
    loading: 'Yükleniyor…',
    empty: 'Kayıt yok',
    allRowsLoaded: 'Bütün kayıtlar yüklendi',
    rowsPerPage: 'Sayfada',
    paginationInfo: ({ from, to, count }) => `${count} kayıttan ${from}–${to}`,
    previousPage: 'Önceki sayfa',
    nextPage: 'Sonraki sayfa',
    goToPage: (page) => `${page}. sayfa`,
    filterSelectedCount: (count) => `${count} seçili`,
    filterNoResults: 'Sonuç yok.',
    filterClear: 'Süzgeci temizle',
  },
};

const NO_ROWS: never[] = [];

export function DataTable<T extends object>({
  columns,
  data,
  total,
  pagination,
  onPaginationChange,
  onRowClick,
  getRowId,
  isLoading,
  emptyMessage = 'Kayıt yok',
  pageSizes = [10, 25, 50, 100],
  initialPageSize = 25,
  initialSorting,
  paged = true,
  className,
}: {
  columns: Column<T>[];
  data: T[] | undefined;
  /** The server's total: the list is paged by the server, `pagination` is its page. */
  total?: number;
  pagination?: PaginationState;
  onPaginationChange?: (p: PaginationState) => void;
  onRowClick?: (row: T) => void;
  getRowId?: (row: T) => string;
  isLoading?: boolean;
  emptyMessage?: ReactNode;
  pageSizes?: number[];
  initialPageSize?: number;
  initialSorting?: SortingState;
  /** Without pagination: every row at once (a short list). */
  paged?: boolean;
  className?: string;
}) {
  const server = total !== undefined;
  const [localPage, setLocalPage] = useState<PaginationState>({ pageIndex: 0, pageSize: paged ? initialPageSize : 10_000 });
  const [sorting, setSorting] = useState<SortingState>(initialSorting ?? []);
  const page = server && pagination ? pagination : localPage;
  const rows = data ?? NO_ROWS;
  // Headings stay on one line; a column may still ask for its own classes.
  const stableColumns = useMemo(
    () => columns.map((c) => ({ ...c, meta: { headerClassName: 'whitespace-nowrap', ...c.meta } })),
    [columns],
  );

  const table = useTable({
    features: dataGridFeatures,
    columns: stableColumns,
    data: rows,
    getRowId: getRowId ? (row) => getRowId(row) : undefined,
    state: { pagination: page, sorting },
    onPaginationChange: (u) => {
      const next = typeof u === 'function' ? u(page) : u;
      if (server && onPaginationChange) onPaginationChange(next);
      else setLocalPage(next);
    },
    onSortingChange: setSorting,
    manualPagination: server,
    rowCount: server ? total : undefined,
  });

  const count = server ? total : rows.length;
  return (
    <DataGrid
      table={table}
      recordCount={count}
      isLoading={isLoading}
      loadingMode="skeleton"
      emptyMessage={emptyMessage}
      onRowClick={onRowClick}
      i18n={TR}
      tableLayout={{ headerBackground: true, headerSticky: true, rowBorder: true, cellBorder: false, width: 'auto' }}
    >
      <div className={cn('flex w-full flex-col', className)}>
        <DataGridContainer>
          <DataGridScrollArea>
            <DataGridTable />
          </DataGridScrollArea>
        </DataGridContainer>
        {paged && count > Math.min(...pageSizes) && (
          <div className="border-t px-4 py-2.5">
            <DataGridPagination sizes={pageSizes} />
          </div>
        )}
      </div>
    </DataGrid>
  );
}
