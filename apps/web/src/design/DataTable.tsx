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

export type Sort = { key: string; direction: 'ascending' | 'descending' };

/**
 * C-DATA-TABLE (staff): users, queue, word lists, domains, verification. Sticky header,
 * sortable columns with `aria-sort`, rows focusable with arrows or j / k and opened with Enter
 * (`onOpen`), a selected row, loading skeletons and an empty state. `currentKey` marks the row
 * just added or found (`aria-current`, the success highlight: a word list's new entry); a
 * sortable column without `onSort` shows its order without a button.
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
  empty,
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
  empty?: ReactNode;
  testId?: string;
  rowTestId?: (row: Row) => string;
}) {
  const body = useRef<HTMLTableSectionElement>(null);

  function onKeyDown(event: KeyboardEvent<HTMLTableSectionElement>) {
    const items = [...(body.current?.querySelectorAll<HTMLElement>('tr[tabindex]') ?? [])];
    const at = items.indexOf(document.activeElement as HTMLElement);
    const down = event.key === 'ArrowDown' || event.key === 'j';
    const up = event.key === 'ArrowUp' || event.key === 'k';
    if (!down && !up) return;
    event.preventDefault();
    items[Math.max(0, Math.min(items.length - 1, at + (down ? 1 : -1)))]?.focus();
  }

  return (
    <div className="min-w-0 overflow-x-auto rounded-l border border-outline-subtle">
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
                    'h-11 border-b border-outline-subtle px-4 type-mono-s whitespace-nowrap text-text-tertiary',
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
                        size={14}
                        className={sorted ? 'text-text-primary' : 'opacity-40'}
                      />
                    </button>
                  ) : (
                    <>
                      {column.header}
                      {sorted && (
                        <Icon
                          name={sorted === 'descending' ? 'arrow_downward' : 'arrow_upward'}
                          size={14}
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
            ? Array.from({ length: 6 }, (_, index) => (
                <tr key={index}>
                  {columns.map((column) => (
                    <td key={column.key} className="h-14 border-b border-outline-subtle px-4">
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
                    tabIndex={onOpen ? 0 : undefined}
                    aria-selected={selectedKey === undefined ? undefined : selectedKey === key}
                    aria-current={current ? 'true' : undefined}
                    data-testid={rowTestId?.(row)}
                    onClick={() => onOpen?.(row)}
                    onKeyDown={(event) => {
                      if (event.key === 'Enter' && event.target === event.currentTarget)
                        onOpen?.(row);
                    }}
                    className={cx(
                      'border-b border-outline-subtle type-body-m text-text-primary last:border-b-0',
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
                          'h-14 px-4 py-2',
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
    </div>
  );
}
