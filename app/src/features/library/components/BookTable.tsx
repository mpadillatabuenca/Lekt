import { ArrowDown, ArrowUp } from "lucide-react";
import { useResizableColumns } from "../../../shared/hooks/useResizable";
import { formatSeriesLabel } from "../../../shared/lib/format";
import {
  DEFAULT_TABLE_COLUMNS,
  TABLE_COLUMN_BOUNDS,
  type LibraryTableColumn,
} from "../../../shared/lib/layout";
import type { Book, SortField } from "../types";

interface BookTableProps {
  books: Book[];
  selectedBookId: string | null;
  checkedIds: Set<string>;
  allVisibleChecked: boolean;
  sortField: SortField;
  sortDir: "asc" | "desc";
  onToggleSort: (field: SortField) => void;
  onToggleCheck: (id: string) => void;
  onToggleCheckAll: () => void;
  onSelectBook: (id: string) => void;
}

const COLUMNS: { key: LibraryTableColumn; label: string; align?: "right" }[] = [
  { key: "title", label: "Title" },
  { key: "authors", label: "Author" },
  { key: "collection", label: "Collection" },
  { key: "percentRead", label: "Progress", align: "right" },
];

export function BookTable({
  books,
  selectedBookId,
  checkedIds,
  allVisibleChecked,
  sortField,
  sortDir,
  onToggleSort,
  onToggleCheck,
  onToggleCheckAll,
  onSelectBook,
}: BookTableProps) {
  const { widths, activeColumn, startColumnResize, resetColumn } = useResizableColumns(
    "lekt-library-cols",
    DEFAULT_TABLE_COLUMNS,
    TABLE_COLUMN_BOUNDS,
  );

  const renderSortIcon = (field: SortField) => {
    if (sortField !== field) return null;
    return sortDir === "asc" ? (
      <ArrowUp className="inline ml-1 h-3 w-3 shrink-0" />
    ) : (
      <ArrowDown className="inline ml-1 h-3 w-3 shrink-0" />
    );
  };

  return (
    <table className="w-full min-w-max table-fixed border-collapse text-left">
      <colgroup>
        <col style={{ width: 40 }} />
        <col style={{ width: widths.title }} />
        <col style={{ width: widths.authors }} />
        <col style={{ width: widths.collection }} />
        <col style={{ width: widths.percentRead }} />
      </colgroup>
      <thead className="sticky top-0 z-10 border-b border-[var(--line-row)] bg-[var(--surface)]">
        <tr>
          <th className="py-2.5 pl-4 pr-1">
            <input
              type="checkbox"
              aria-label="Select all"
              checked={allVisibleChecked}
              onChange={onToggleCheckAll}
              className="cursor-pointer accent-[var(--accent)]"
            />
          </th>
          {COLUMNS.map((col, idx) => {
            const isRight = col.align === "right";
            const isActive = activeColumn === col.key;
            return (
              <th
                key={col.key}
                className={`group/th relative py-2.5 select-none ${
                  idx === 0 ? "pl-2 pr-3" : isRight ? "pl-3 pr-5 text-right" : "px-3"
                }`}
              >
                <button
                  type="button"
                  onClick={() => onToggleSort(col.key)}
                  className="inline-flex max-w-full items-center truncate text-[11px] font-medium text-[var(--ink-muted)] hover:text-[var(--ink)] cursor-pointer"
                >
                  <span className="truncate">{col.label}</span>
                  {renderSortIcon(col.key)}
                </button>
                <span
                  role="separator"
                  aria-orientation="vertical"
                  aria-label={`Resize ${col.label} column`}
                  title="Drag to resize · Double-click to reset"
                  onPointerDown={(e) => startColumnResize(col.key, e)}
                  onClick={(e) => e.stopPropagation()}
                  onDoubleClick={(e) => {
                    e.stopPropagation();
                    resetColumn(col.key);
                  }}
                  className="absolute inset-y-0 right-0 z-20 flex w-[7px] cursor-col-resize items-stretch justify-end touch-none"
                >
                  <span
                    aria-hidden="true"
                    className={`my-1.5 block transition-colors ${
                      isActive
                        ? "w-[2px] bg-[var(--accent)]"
                        : "w-px bg-transparent group-hover/th:bg-[var(--line-soft)] hover:w-[2px] hover:bg-[var(--accent)]"
                    }`}
                  />
                </span>
              </th>
            );
          })}
        </tr>
      </thead>
      <tbody>
        {books.map((book) => {
          const active = selectedBookId === book.id;
          const checked = checkedIds.has(book.id);
          const seriesLabel = formatSeriesLabel(book.series, book.seriesIndex);
          const titleTooltip = seriesLabel ? `${book.title} (${seriesLabel})` : book.title;
          return (
            <tr
              key={book.id}
              onClick={() => onSelectBook(book.id)}
              className={`border-b border-[var(--line-row)] cursor-pointer ${
                active
                  ? "bg-[var(--row-active)]"
                  : "bg-[var(--surface)] hover:bg-[var(--row-hover)]"
              }`}
            >
              <td
                className={`border-l-2 py-2.5 pl-[14px] pr-1 ${
                  active ? "border-l-[var(--accent)]" : "border-l-transparent"
                }`}
                onClick={(e) => e.stopPropagation()}
              >
                <input
                  type="checkbox"
                  aria-label={`Select ${book.title}`}
                  checked={checked}
                  onChange={() => onToggleCheck(book.id)}
                  className="cursor-pointer accent-[var(--accent)]"
                />
              </td>
              <td
                title={titleTooltip}
                className="truncate py-2.5 pl-2 pr-3 text-[13px] font-medium"
              >
                {book.title}
                {seriesLabel && (
                  <span className="mono ml-2 text-[10px] font-normal text-[var(--ink-muted)]">
                    {seriesLabel}
                  </span>
                )}
              </td>
              <td title={book.authors} className="truncate px-3 py-2.5 text-[12px] text-[var(--ink-2)]">
                {book.authors}
              </td>
              <td
                title={book.collection}
                className="truncate px-3 py-2.5 text-[12px] text-[var(--ink-2)]"
              >
                {book.collection}
              </td>
              <td className="mono tabular py-2.5 pl-3 pr-5 text-right text-[12px] text-[var(--ink-2)]">
                {book.percentRead}%
              </td>
            </tr>
          );
        })}
      </tbody>
    </table>
  );
}
