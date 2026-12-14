import { useEffect, useRef, useState, type KeyboardEvent } from 'react';
import { Link, useNavigate, useSearchParams } from 'react-router';
import type { Schemas } from '@solaris/api-types';
import { api } from '../../api/client.ts';
import { useCurrentUser } from '../../api/session.ts';
import NotFoundPage from '../../app/NotFoundPage.tsx';
import { useCrumbs } from './crumbs.ts';
import {
  failedLoad,
  formatCount,
  formatDay,
  PAGE_SIZES,
  paths,
  queryParams,
  readQuery,
  ROLE_LABELS,
  ROLES,
  statusLabel,
  type AdminUser,
  type Load,
  type UserQuery,
} from './data.ts';
import {
  Badge,
  LoadError,
  PageTitle,
  RoleBadge,
  selectStyle,
  smallButton,
  Tick,
} from './parts.tsx';

const id = 'W-ADMIN-02';
const COLUMNS = ['User', 'E-mail', 'Role', 'Verified', 'Status'];

/**
 * W-ADMIN-02: every verified account, with search on username or e-mail, filters (role, blue
 * tick, status), the registration sort and paging (FR-04.2). The filters live in the address,
 * so Back, reload and a shared link keep them. Pending registrations are never listed (the API).
 */
export default function UsersPage() {
  useCrumbs('Users');
  const [params, setParams] = useSearchParams();
  const query = readQuery(params);
  const path = paths.users(query);
  const [state, setState] = useState<{ path: string; load: Load<Schemas['UserPage']> }>({
    path: '',
    load: { kind: 'loading' },
  });
  const [version, setVersion] = useState(0);
  const search = useRef<HTMLInputElement>(null);
  const load = state.path === path ? state.load : { kind: 'loading' as const };

  useEffect(() => {
    const controller = new AbortController();
    api<Schemas['UserPage']>(path, { signal: controller.signal })
      .then((data) => setState({ path, load: { kind: 'ready', data } }))
      .catch((error: unknown) => {
        if (!controller.signal.aborted) setState({ path, load: failedLoad(error) });
      });
    return () => controller.abort();
  }, [path, version]);

  // "/" moves to the search, unless the user is typing somewhere.
  useEffect(() => {
    function onKey(event: globalThis.KeyboardEvent) {
      const target = event.target as HTMLElement | null;
      if (event.key !== '/' || target?.closest('input, textarea, select')) return;
      event.preventDefault();
      search.current?.focus();
    }
    document.addEventListener('keydown', onKey);
    return () => document.removeEventListener('keydown', onKey);
  }, []);

  function go(change: Partial<UserQuery>) {
    // A new search, filter, sort or size starts at page 1.
    const next = { ...query, page: 1, ...change };
    setParams(queryParams(next));
  }

  if (load.kind === 'not-found') return <NotFoundPage />;
  const filtered = query.role !== null || query.verified !== null || query.status !== null;
  const total = load.kind === 'ready' ? load.data.total : null;

  return (
    <section data-testid={id} className="flex flex-col gap-4">
      <PageTitle>Users</PageTitle>
      <div role="search" className="flex flex-wrap items-center gap-2">
        <form
          className="flex h-10 w-80 items-center gap-2 rounded-lg border border-neutral-600 bg-neutral-950 px-2 focus-within:border-rose-400"
          onSubmit={(event) => {
            event.preventDefault();
            const value = new FormData(event.currentTarget).get('q');
            go({ q: typeof value === 'string' ? value.trim() : '' });
          }}
        >
          <input
            ref={search}
            key={query.q}
            type="search"
            name="q"
            defaultValue={query.q}
            maxLength={254}
            aria-label="Search username or e-mail"
            placeholder="Search username or e-mail"
            data-testid={`${id}.search`}
            className="min-w-0 flex-1 bg-transparent text-sm outline-none placeholder:text-neutral-400"
          />
          {query.q && (
            <button
              type="button"
              aria-label="Clear search"
              onClick={() => go({ q: '' })}
              className="px-1 text-neutral-300 hover:text-neutral-100"
            >
              ×
            </button>
          )}
        </form>
        <Filter
          label="Role"
          testId={`${id}.role`}
          value={query.role ?? ''}
          options={ROLES.map((role) => [role, ROLE_LABELS[role]])}
          onChange={(value) => go({ role: (value || null) as UserQuery['role'] })}
        />
        <Filter
          label="Verified"
          testId={`${id}.verified`}
          value={query.verified === null ? '' : String(query.verified)}
          options={[
            ['true', 'Verified'],
            ['false', 'Not verified'],
          ]}
          onChange={(value) => go({ verified: value === '' ? null : value === 'true' })}
        />
        <Filter
          label="Status"
          testId={`${id}.status`}
          value={query.status ?? ''}
          options={[
            ['active', 'Active'],
            ['suspended', 'Suspended'],
          ]}
          onChange={(value) => go({ status: (value || null) as UserQuery['status'] })}
        />
        {filtered && (
          <button
            type="button"
            onClick={() => go({ role: null, verified: null, status: null })}
            className="h-10 px-2 text-sm font-semibold text-rose-300 hover:underline"
          >
            Clear filters
          </button>
        )}
        <span className="flex-1" />
        {total !== null && (
          <span className="font-mono text-[11px] text-neutral-400">
            {formatCount(total)} {total === 1 ? 'USER' : 'USERS'}
          </span>
        )}
      </div>
      {load.kind === 'failed' ? (
        <LoadError
          testId={`${id}.error`}
          title="Users couldn't be loaded"
          onReload={() => {
            setState({ path: '', load: { kind: 'loading' } });
            setVersion((v) => v + 1);
          }}
        />
      ) : (
        <UserTable
          query={query}
          page={load.kind === 'ready' ? load.data : null}
          onSort={() => go({ sort: query.sort === 'newest' ? 'oldest' : 'newest' })}
          onPage={(page) => setParams(queryParams({ ...query, page }))}
          onPageSize={(perPage) => go({ perPage })}
          onClear={() =>
            query.q ? go({ q: '' }) : go({ role: null, verified: null, status: null })
          }
        />
      )}
    </section>
  );
}

function Filter({
  label,
  testId,
  value,
  options,
  onChange,
}: {
  label: string;
  testId: string;
  value: string;
  options: [string, string][];
  onChange: (value: string) => void;
}) {
  return (
    <label className="flex items-center gap-1 text-sm">
      <span className="text-neutral-400">{label}:</span>
      <select
        data-testid={testId}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        className={`${selectStyle} ${value ? 'border-rose-400 bg-rose-950' : ''}`}
      >
        <option value="">Any</option>
        {options.map(([optionValue, text]) => (
          <option key={optionValue} value={optionValue}>
            {text}
          </option>
        ))}
      </select>
    </label>
  );
}

function UserTable({
  query,
  page,
  onSort,
  onPage,
  onPageSize,
  onClear,
}: {
  query: UserQuery;
  page: Schemas['UserPage'] | null;
  onSort: () => void;
  onPage: (page: number) => void;
  onPageSize: (perPage: number) => void;
  onClear: () => void;
}) {
  const me = useCurrentUser();
  const navigate = useNavigate();
  const body = useRef<HTMLTableSectionElement>(null);
  const sort = query.sort === 'newest' ? 'descending' : 'ascending';

  function onRowKey(event: KeyboardEvent<HTMLTableRowElement>, user: AdminUser) {
    if (event.target !== event.currentTarget) return;
    const rows = [...(body.current?.querySelectorAll<HTMLElement>('tr[tabindex]') ?? [])];
    const index = rows.indexOf(event.currentTarget);
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      rows[index + (event.key === 'ArrowDown' ? 1 : -1)]?.focus();
    } else if (event.key === 'Enter') {
      navigate(`/admin/users/${user.id}`);
    }
  }

  const first = page ? (page.page - 1) * page.per_page + 1 : 0;
  const last = page ? Math.min(page.page * page.per_page, page.total) : 0;
  const empty = page !== null && page.users.length === 0;
  // An old link or a shrunk list: the page is past the end, though users exist.
  const pastEnd = empty && page.total > 0;

  return (
    <div className="overflow-hidden rounded-xl border border-neutral-800 bg-neutral-950">
      <table className="w-full border-collapse text-sm">
        <caption className="sr-only">Users</caption>
        <thead>
          <tr className="bg-neutral-900 text-left font-mono text-[11px] tracking-wider text-neutral-300">
            {COLUMNS.map((column) => (
              <th key={column} scope="col" className="h-10 px-3 font-semibold uppercase">
                {column}
              </th>
            ))}
            <th scope="col" aria-sort={sort} className="h-10 px-3 font-semibold">
              <button
                type="button"
                data-testid={`${id}.sort-registered`}
                onClick={onSort}
                className="inline-flex items-center gap-1 text-neutral-100 uppercase"
              >
                Registered <span aria-hidden="true">{sort === 'descending' ? '↓' : '↑'}</span>
              </button>
            </th>
            <th scope="col" className="w-16">
              <span className="sr-only">Open</span>
            </th>
          </tr>
        </thead>
        {page === null ? (
          <tbody data-testid={`${id}.loading`} aria-busy="true">
            {Array.from({ length: 8 }, (_, row) => (
              <tr key={row} className="h-[52px] border-b border-neutral-900">
                {Array.from({ length: 7 }, (_, cell) => (
                  <td key={cell} className="px-3">
                    <span className="block h-3 w-20 rounded bg-neutral-800" />
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        ) : (
          <tbody ref={body}>
            {page.users.map((user) => (
              <tr
                key={user.id}
                tabIndex={0}
                data-testid={`${id}.row-${user.username}`}
                onKeyDown={(event) => onRowKey(event, user)}
                onClick={(event) => {
                  if (!(event.target as HTMLElement).closest('a'))
                    navigate(`/admin/users/${user.id}`);
                }}
                className="h-[52px] cursor-pointer border-b border-neutral-900 hover:bg-neutral-900 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-rose-400"
              >
                <td className="max-w-0 px-3">
                  <span className="flex items-center gap-1 font-semibold">
                    <Link to={`/admin/users/${user.id}`} className="truncate hover:underline">
                      @{user.username}
                    </Link>
                    {user.verified && <Tick />}
                    {me?.id === user.id && (
                      <span className="font-mono text-[10px] text-neutral-400">(YOU)</span>
                    )}
                  </span>
                </td>
                <td className="max-w-0 truncate px-3 text-neutral-300">{user.email}</td>
                <td className="px-3">
                  <RoleBadge role={user.role} />
                </td>
                <td className="px-3">
                  {user.verified ? (
                    <Badge kind="verified">Verified</Badge>
                  ) : (
                    <Badge kind="not-verified">Not verified</Badge>
                  )}
                </td>
                <td className="px-3">
                  <Badge kind={user.suspension ? 'suspended' : 'active'}>{statusLabel(user)}</Badge>
                </td>
                <td className="px-3 font-mono text-xs whitespace-nowrap text-neutral-300">
                  {formatDay(user.registered_at)}
                </td>
                <td className="px-3 text-neutral-300" aria-hidden="true">
                  ›
                </td>
              </tr>
            ))}
          </tbody>
        )}
      </table>
      {empty && (
        <div
          data-testid={`${id}.empty`}
          className="flex flex-col items-center gap-2 px-4 py-12 text-center"
        >
          {pastEnd ? (
            <>
              <span className="font-semibold">This page is past the end of the list</span>
              <span className="max-w-sm text-sm text-neutral-300">The list is shorter now.</span>
              <button type="button" onClick={() => onPage(1)} className={smallButton}>
                First page
              </button>
            </>
          ) : (
            <>
              <span className="font-semibold">
                {query.q ? `No users match "${query.q}"` : 'No users match these filters'}
              </span>
              <span className="max-w-sm text-sm text-neutral-300">
                {query.q
                  ? 'Check the spelling, or search by the full username or e-mail.'
                  : 'Try fewer filters.'}
              </span>
              <button type="button" onClick={onClear} className={smallButton}>
                {query.q ? 'Clear search' : 'Clear filters'}
              </button>
            </>
          )}
        </div>
      )}
      {(!empty || pastEnd) && (
        <div className="flex h-[52px] items-center gap-3 border-t border-neutral-800 bg-neutral-900 px-3 text-sm text-neutral-300">
          <label className="flex items-center gap-2">
            Rows per page
            <select
              data-testid={`${id}.per-page`}
              value={query.perPage}
              onChange={(event) => onPageSize(Number(event.target.value))}
              className={selectStyle}
            >
              {PAGE_SIZES.map((size) => (
                <option key={size} value={size}>
                  {size}
                </option>
              ))}
            </select>
          </label>
          <span className="flex-1" />
          <span>{page ? `${first}–${last} of ${formatCount(page.total)}` : 'Loading…'}</span>
          <button
            type="button"
            aria-label="Previous page"
            disabled={!page || page.page <= 1}
            onClick={() => onPage(query.page - 1)}
            className={smallButton}
          >
            ‹
          </button>
          <button
            type="button"
            aria-label="Next page"
            disabled={!page || last >= page.total}
            onClick={() => onPage(query.page + 1)}
            className={smallButton}
          >
            ›
          </button>
        </div>
      )}
    </div>
  );
}
