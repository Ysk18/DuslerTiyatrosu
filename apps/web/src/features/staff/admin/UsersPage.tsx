import type { Schemas } from '@solaris/api-types';
import { type FormEvent, useEffect, useRef, useState } from 'react';
import { Link, useNavigate, useSearchParams } from 'react-router';
import { useCurrentUser } from '../../../api/session.ts';
import {
  Avatar,
  BlueTick,
  Button,
  type Column,
  DataTable,
  EmptyState,
  Icon,
  Menu,
  NotFound,
  StatusBadge,
} from '../../../design/index.ts';
import {
  type AdminUser,
  formatCount,
  formatDay,
  PAGE_SIZES,
  paths,
  queryParams,
  readQuery,
  ROLE_LABELS,
  type UserQuery,
  statusLabel,
} from '../adminData.ts';
import { useCrumbs } from '../crumbs.ts';
import { useLoad } from '../load.ts';
import { ClearFilters, FilterMenu, KeyHints, StaffError, StaffPage } from '../parts.tsx';
import { staffPaths } from '../staffPaths.ts';

/** W-ADMIN-02: every account, searchable and filtered, 25 / 50 / 100 a page (FR-04.2). */
export default function UsersPage() {
  useCrumbs('Users');
  const me = useCurrentUser();
  const navigate = useNavigate();
  const [params, setParams] = useSearchParams();
  const query = readQuery(params);
  const [state, reload] = useLoad<Schemas['UserPage']>(paths.users(query));

  function go(change: Partial<UserQuery>) {
    setParams(queryParams({ ...query, page: 1, ...change }));
  }

  if (state.kind === 'not-found') return <NotFound />;
  const page = state.kind === 'ready' ? state.data : null;
  const filtered = query.role !== null || query.verified !== null || query.status !== null;

  const columns: Column<AdminUser>[] = [
    {
      key: 'user',
      header: 'User',
      render: (user) => (
        <span className="flex min-w-0 items-center gap-2.5">
          <Avatar name={user.username} size="xs" />
          <span className="flex min-w-0 items-center gap-1.5">
            <Link
              to={staffPaths.user(user.id)}
              tabIndex={-1}
              title={user.username}
              onClick={(event) => event.stopPropagation()}
              className="block max-w-40 truncate type-label-l text-text-primary hover:underline laptop:max-w-56"
            >
              {user.username}
            </Link>
            {user.verified && <BlueTick size={14} />}
            {user.id === me?.id && (
              <span className="shrink-0 type-mono-s text-text-tertiary">(you)</span>
            )}
          </span>
        </span>
      ),
    },
    {
      key: 'email',
      header: 'E-mail',
      render: (user) => (
        <span
          title={user.email}
          className="block max-w-48 truncate text-text-secondary laptop:max-w-64"
        >
          {user.email}
        </span>
      ),
    },
    {
      key: 'role',
      header: 'Role',
      className: 'w-32',
      render: (user) => <StatusBadge kind={user.role} text={ROLE_LABELS[user.role]} />,
    },
    {
      key: 'verified',
      header: 'Verified',
      className: 'w-36',
      render: (user) =>
        user.verified ? (
          <StatusBadge kind="verified" />
        ) : (
          <span className="type-label-m whitespace-nowrap text-text-tertiary">Not verified</span>
        ),
    },
    {
      key: 'status',
      header: 'Status',
      className: 'w-48',
      render: (user) => (
        <StatusBadge kind={user.suspension ? 'suspended' : 'active'} text={statusLabel(user)} />
      ),
    },
    {
      key: 'registered',
      header: 'Registered',
      sortable: true,
      className: 'w-36',
      render: (user) => (
        <span className="type-mono-s whitespace-nowrap text-text-secondary">
          {formatDay(user.registered_at)}
        </span>
      ),
    },
    {
      key: 'open',
      header: '',
      className: 'w-12',
      align: 'end',
      render: () => <Icon name="chevron_right" size={20} className="text-text-tertiary" />,
    },
  ];

  const first = page ? (page.page - 1) * page.per_page + 1 : 0;
  const last = page ? Math.min(page.total, page.page * page.per_page) : 0;
  const pastEnd = page !== null && page.users.length === 0 && page.total > 0;

  let empty = null;
  if (page && page.users.length === 0) {
    empty = pastEnd ? (
      <EmptyState
        icon="last_page"
        title="This page is past the end of the list"
        text="The list is shorter now."
        testId="W-ADMIN-02.empty"
        action={
          <Button variant="secondary" size="s" onClick={() => go({ page: 1 })}>
            First page
          </Button>
        }
      />
    ) : (
      <EmptyState
        icon="person_search"
        title={query.q ? `No users match "${query.q}"` : 'No users match these filters'}
        text={
          query.q
            ? 'Check the spelling, or search by the full username or e-mail.'
            : 'Try fewer filters.'
        }
        testId="W-ADMIN-02.empty"
        action={
          <div className="flex flex-wrap justify-center gap-2">
            {query.q && (
              <Button variant="secondary" size="s" onClick={() => go({ q: '' })}>
                Clear search
              </Button>
            )}
            {filtered && (
              <Button
                variant="secondary"
                size="s"
                onClick={() => go({ role: null, verified: null, status: null })}
              >
                Clear filters
              </Button>
            )}
          </div>
        }
      />
    );
  }

  return (
    <StaffPage id="W-ADMIN-02" title="Users" busy={state.kind === 'loading'}>
      <div className="flex flex-wrap items-center gap-2">
        <SearchField
          initial={query.q}
          onSearch={(q) => {
            if (q !== query.q) go({ q });
          }}
        />
        <FilterMenu
          label="Role"
          value={query.role}
          testId="W-ADMIN-02.role"
          options={[
            [null, 'Any'],
            ['user', 'User'],
            ['moderator', 'Moderator'],
            ['admin', 'Admin'],
          ]}
          onChange={(role) => go({ role })}
        />
        <FilterMenu
          label="Verified"
          value={query.verified === null ? null : query.verified ? 'yes' : 'no'}
          testId="W-ADMIN-02.verified"
          options={[
            [null, 'Any'],
            ['yes', 'Verified'],
            ['no', 'Not verified'],
          ]}
          onChange={(value) => go({ verified: value === null ? null : value === 'yes' })}
        />
        <FilterMenu
          label="Status"
          value={query.status}
          testId="W-ADMIN-02.status"
          options={[
            [null, 'Any'],
            ['active', 'Active'],
            ['suspended', 'Suspended'],
          ]}
          onChange={(status) => go({ status })}
        />
        {filtered && (
          <ClearFilters onClick={() => go({ role: null, verified: null, status: null })} />
        )}
        {page && (
          <p data-testid="W-ADMIN-02.count" className="ml-auto type-mono-s text-text-tertiary">
            {formatCount(page.total)} {page.total === 1 ? 'user' : 'users'}
          </p>
        )}
      </div>

      {state.kind === 'failed' ? (
        <StaffError
          testId="W-ADMIN-02.error"
          title="Users couldn't be loaded"
          onReload={() => reload()}
        />
      ) : empty ? (
        empty
      ) : (
        <>
          <DataTable
            label="Users"
            testId="W-ADMIN-02.table"
            columns={columns}
            rows={page?.users ?? []}
            rowKey={(user) => user.id}
            rowTestId={(user) => `W-ADMIN-02.row-${user.username}`}
            loading={state.kind === 'loading'}
            sort={{
              key: 'registered',
              direction: query.sort === 'oldest' ? 'ascending' : 'descending',
            }}
            onSort={(sort) => go({ sort: sort.direction === 'ascending' ? 'oldest' : 'newest' })}
            onOpen={(user) => void navigate(staffPaths.user(user.id))}
          />
          {state.kind === 'loading' && (
            <p role="status" className="type-body-m text-text-tertiary">
              Loading…
            </p>
          )}
          {page && (
            <div className="flex flex-wrap items-center justify-end gap-x-6 gap-y-2">
              <div className="flex items-center gap-2 type-body-m text-text-secondary">
                Rows per page
                <Menu
                  label={`Rows per page: ${query.perPage}`}
                  testId="W-ADMIN-02.per-page"
                  buttonClassName="inline-flex h-9 items-center gap-1 rounded-m border border-outline-subtle px-2.5 type-label-l text-text-primary hover:bg-surface-2"
                  button={
                    <>
                      {query.perPage}
                      <Icon name="expand_more" size={18} />
                    </>
                  }
                  entries={PAGE_SIZES.map((size) => ({
                    kind: 'button' as const,
                    label: String(size),
                    icon: size === query.perPage ? 'check' : undefined,
                    onSelect: () => go({ perPage: size }),
                  }))}
                />
              </div>
              <p data-testid="W-ADMIN-02.range" className="type-mono-s text-text-secondary">
                {first}–{Math.max(first, last)} of {formatCount(page.total)}
              </p>
              <div className="flex gap-1">
                <Button
                  variant="ghost"
                  size="s"
                  icon="chevron_left"
                  label="Previous page"
                  disabled={query.page <= 1}
                  onClick={() => go({ page: query.page - 1 })}
                />
                <Button
                  variant="ghost"
                  size="s"
                  icon="chevron_right"
                  label="Next page"
                  disabled={query.page * query.perPage >= page.total}
                  onClick={() => go({ page: query.page + 1 })}
                />
              </div>
            </div>
          )}
          <KeyHints
            keys={[
              ['↑↓', 'Move between rows'],
              ['Enter', 'Open'],
              ['/', 'Search'],
            ]}
          />
        </>
      )}
    </StaffPage>
  );
}

/**
 * The search box: the list follows typing after a short pause, Enter searches at once, ✕
 * clears. `/` focuses it (the member top bar, which has the shell's search, is hidden here).
 */
function SearchField({ initial, onSearch }: { initial: string; onSearch: (q: string) => void }) {
  const [text, setText] = useState(initial);
  const input = useRef<HTMLInputElement>(null);
  const search = useRef(onSearch);
  useEffect(() => {
    search.current = onSearch;
  });
  // The words in the address changed from outside (Back, Clear search): show them. A change
  // this field made itself keeps what is being typed, and the field keeps the focus (RR-006).
  const [sent, setSent] = useState<string | null>(null);
  const [shown, setShown] = useState(initial);
  if (shown !== initial) {
    setShown(initial);
    if (initial !== sent) setText(initial);
  }

  useEffect(() => {
    const value = text.trim();
    if (value === initial) return;
    const timer = setTimeout(() => {
      setSent(value);
      search.current(value);
    }, 400);
    return () => clearTimeout(timer);
  }, [text, initial]);

  useEffect(() => {
    function onKey(event: KeyboardEvent) {
      const target = event.target as HTMLElement | null;
      const typing =
        target?.closest('input, textarea, select, [contenteditable="true"]') !== null &&
        target !== null;
      if (event.key !== '/' || typing || event.ctrlKey || event.metaKey || event.altKey) return;
      event.preventDefault();
      input.current?.focus();
    }
    document.addEventListener('keydown', onKey);
    return () => document.removeEventListener('keydown', onKey);
  }, []);

  function submit(event: FormEvent) {
    event.preventDefault();
    setSent(text.trim());
    onSearch(text.trim());
  }

  return (
    <form
      role="search"
      onSubmit={submit}
      className="relative flex h-10 w-full items-center rounded-m border border-outline-subtle bg-surface-1 focus-within:border-accent-text focus-within:ring-2 focus-within:ring-accent-text tablet:w-80"
    >
      <Icon
        name="search"
        size={20}
        className="pointer-events-none absolute left-3 text-text-secondary"
      />
      <input
        ref={input}
        type="text"
        role="searchbox"
        aria-label="Search username or e-mail"
        placeholder="Search username or e-mail"
        data-testid="W-ADMIN-02.search"
        value={text}
        maxLength={254}
        onChange={(event) => setText(event.target.value)}
        className="h-full min-w-0 flex-1 bg-transparent pr-2 pl-10 type-body-m text-text-primary placeholder:text-text-tertiary focus:outline-none focus-visible:outline-none"
      />
      {text && (
        <button
          type="button"
          aria-label="Clear search"
          onClick={() => {
            setText('');
            onSearch('');
            input.current?.focus();
          }}
          className="grid size-8 shrink-0 place-items-center rounded-full text-text-secondary hover:bg-surface-2"
        >
          <Icon name="close" size={18} />
        </button>
      )}
    </form>
  );
}
