import { type KeyboardEvent, type ReactNode, useRef } from 'react';
import { cx } from './cx.ts';
import { Icon } from './Icon.tsx';
import { Skeleton } from './Skeleton.tsx';

export interface Column<Row> {
  key: string;
  header: string;
  render: (row: Row) => ReactNode;
  sortable?: boolean;
  /** Tailwind classes of the column's header and cells (`w-40`, `max-tablet:hidden`). */
  className?: string;
  align?: 'start' | 'end';
}

const ROW_HEIGHTS = { s: 'h-13', m: 'h-14', l: 'h-17' };

export type Sort = {
  key: string;
  direction: 'ascending' | 'descending';
  /** The arrow drawn, when a frame points it another way than the direction (W-MOD-06). */
  arrow?: 'up' | 'down';
};

/**
 * C-DATA-TABLE (staff): users, queue, word lists, domains, verification. Sticky header,
 * sortable columns with `aria-sort`, rows focusable with arrows or j / k and opened with Enter
 * (`onOpen`), a selected row, loading skeletons and an empty state. `currentKey` marks the row
 * just added or found (`aria-current`, the success highlight: a word list's new entry); a
 * sortable column without `onSort` shows its order without a button.
 *
 * The header row stays while the list is empty, and `footer` (the pager) is inside the box. A
 * page with its own j / k keys sets `letterKeys={false}` and hears of the arrows by `onMove`, so
 * the focused row and its open item stay the same one.
 */
export function DataTable<Row>({
  label,
  columns,
  rows,
  rowKey,
  sort,
  onSort,
  onOpen,
  selectedKey,
  currentKey,
  loading = false,
  loadingRows = 6,
  rowHeight = 'm',
  empty,
  footer,
  letterKeys = true,
  onMove,
  testId,
  rowTestId,
}: {
  label: string;
  columns: Column<Row>[];
  rows: Row[];
  rowKey: (row: Row) => string;
  sort?: Sort | null;
  onSort?: (sort: Sort) => void;
  onOpen?: (row: Row) => void;
  selectedKey?: string | null;
  /** The row just added or found, highlighted with `aria-current`. */
  currentKey?: string | null;
  loading?: boolean;
  /** How many grey rows show while loading. */
  loadingRows?: number;
  /** `s` 52 px (words, users), `m` 56 px, `l` 68 px (the queue). */
  rowHeight?: 's' | 'm' | 'l';
  empty?: ReactNode;
  /** The last line of the box: rows per page, the range, the arrows. */
  footer?: ReactNode;
  /** j and k move between the rows, as the arrows do. */
  letterKeys?: boolean;
  /** The arrows moved the focus to this row. */
  onMove?: (row: Row) => void;
  testId?: string;
  rowTestId?: (row: Row) => string;
}) {
  const body = useRef<HTMLTableSectionElement>(null);
  // With an item open, Tab reaches its row only: the focused row is always the open one.
  const roving = !!onMove && rows.some((row) => rowKey(row) === selectedKey);

  function onKeyDown(event: KeyboardEvent<HTMLTableSectionElement>) {
    const items = [...(body.current?.querySelectorAll<HTMLElement>('tr[tabindex]') ?? [])];
    const at = items.indexOf(document.activeElement?.closest('tr') as HTMLElement);
    const down = event.key === 'ArrowDown' || (letterKeys && event.key === 'j');
    const up = event.key === 'ArrowUp' || (letterKeys && event.key === 'k');
    if (!down && !up) return;
    event.preventDefault();
    const to = Math.max(0, Math.min(items.length - 1, at + (down ? 1 : -1)));
    items[to]?.focus();
    if (rows[to]) onMove?.(rows[to]);
  }

  return (
    <div className="min-w-0 overflow-x-auto rounded-m border border-surface-3">
      <table aria-label={label} data-testid={testId} className="w-full border-collapse text-left">
        <thead className="sticky top-0 z-10 bg-surface-1">
          <tr>
            {columns.map((column) => {
              const sorted = sort?.key === column.key ? sort.direction : undefined;
              return (
                <th
                  key={column.key}
                  scope="col"
                  aria-sort={column.sortable ? (sorted ?? 'none') : undefined}
                  className={cx(
                    'h-10 border-b border-surface-3 px-3 type-mono-s whitespace-nowrap',
                    sorted ? 'text-text-primary' : 'text-text-secondary',
                    column.align === 'end' && 'text-right',
                    column.className,
                  )}
                >
                  {column.sortable && onSort ? (
                    <button
                      type="button"
                      onClick={() =>
                        onSort({
                          key: column.key,
                          direction: sorted === 'ascending' ? 'descending' : 'ascending',
                        })
                      }
                      className="inline-flex h-9 items-center gap-1 rounded-xs uppercase hover:text-text-primary"
                    >
                      {column.header}
                      <Icon
                        name={sorted === 'descending' ? 'arrow_downward' : 'arrow_upward'}
                        size={16}
                        className={sorted ? 'text-text-primary' : 'opacity-40'}
                      />
                    </button>
                  ) : (
                    <>
                      {column.header}
                      {sorted && (
                        <Icon
                          name={
                            (sort?.arrow ?? (sorted === 'descending' ? 'down' : 'up')) === 'down'
                              ? 'arrow_downward'
                              : 'arrow_upward'
                          }
                          size={16}
                          className="ml-1 align-middle text-text-primary"
                        />
                      )}
                    </>
                  )}
                </th>
              );
            })}
          </tr>
        </thead>
        <tbody ref={body} onKeyDown={onKeyDown} aria-busy={loading || undefined}>
          {loading
            ? Array.from({ length: loadingRows }, (_, index) => (
                <tr key={index}>
                  {columns.map((column) => (
                    <td
                      key={column.key}
                      className={cx(
                        'border-b border-surface-2 px-3',
                        ROW_HEIGHTS[rowHeight],
                        column.className,
                      )}
                    >
                      <Skeleton />
                    </td>
                  ))}
                </tr>
              ))
            : rows.map((row) => {
                const key = rowKey(row);
                const current = currentKey != null && currentKey === key;
                return (
                  <tr
                    key={key}
                    tabIndex={onOpen ? (roving && selectedKey !== key ? -1 : 0) : undefined}
                    aria-selected={selectedKey === undefined ? undefined : selectedKey === key}
                    aria-current={current ? 'true' : undefined}
                    data-testid={rowTestId?.(row)}
                    onClick={() => onOpen?.(row)}
                    onKeyDown={(event) => {
                      if (event.key === 'Enter' && event.target === event.currentTarget)
                        onOpen?.(row);
                    }}
                    className={cx(
                      'border-b border-surface-2 type-body-m text-text-primary last:border-b-0',
                      onOpen &&
                        'cursor-pointer hover:bg-surface-2 focus-visible:bg-surface-2 focus-visible:-outline-offset-2',
                      selectedKey === key &&
                        'bg-surface-2 shadow-[inset_3px_0_0_var(--color-accent-text)]',
                      current &&
                        'bg-success-container shadow-[inset_3px_0_0_var(--color-success-text)]',
                    )}
                  >
                    {columns.map((column) => (
                      <td
                        key={column.key}
                        className={cx(
                          'px-3 py-2',
                          ROW_HEIGHTS[rowHeight],
                          column.align === 'end' && 'text-right',
                          column.className,
                        )}
                      >
                        {column.render(row)}
                      </td>
                    ))}
                  </tr>
                );
              })}
        </tbody>
      </table>
      {!loading && rows.length === 0 && empty}
      {footer}
    </div>
  );
}
