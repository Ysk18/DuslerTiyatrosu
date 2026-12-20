import type { Schemas } from '@solaris/api-types';
import { type FormEvent, useState } from 'react';
import { Link, useParams } from 'react-router';
import { api } from '../../../api/client.ts';
import { ApiError } from '../../../api/errors.ts';
import {
  Banner,
  Button,
  Confirmation,
  DataTable,
  cx,
  EmptyState,
  Icon,
  Menu,
  NotFound,
  StatusBadge,
  TextField,
} from '../../../design/index.ts';
import { useCrumbs } from '../crumbs.ts';
import { messageOf, useLoad } from '../load.ts';
import {
  actionLabel,
  addedBy,
  day,
  listName,
  paths,
  WORD_LISTS,
  type WordAction,
  type WordEntry,
  type WordList,
} from '../moderationData.ts';
import { ChoiceGroup, FilterMenu, LoadingRows, StaffError, StaffPage } from '../parts.tsx';
import { staffPaths } from '../staffPaths.ts';

/** The longest word or phrase the API takes. */
const WORD_MAX = 60;

/** W-MOD-06: the Turkish and English word lists (FR-15.1, FR-15.9). */
export default function WordListsPage() {
  const { list: asked } = useParams();
  const list: WordList = asked === 'en' ? 'en' : 'tr';
  useCrumbs('Word lists');
  return <Lists key={list} list={list} />;
}

function Lists({ list }: { list: WordList }) {
  const [state, reload, update] = useLoad<Schemas['WordListPage']>(paths.words(list));
  const [word, setWord] = useState('');
  const [action, setAction] = useState<WordAction>('flag');
  const [error, setError] = useState<string | null>(null);
  const [adding, setAdding] = useState(false);
  const [status, setStatus] = useState<string | null>(null);
  // A failed change shows in the danger tone, not as a success (#377 review).
  const [failed, setFailed] = useState(false);
  const say = (text: string | null, failure = false) => {
    setStatus(text);
    setFailed(failure);
  };
  const [highlight, setHighlight] = useState<string | null>(null);
  const [query, setQuery] = useState('');
  const [only, setOnly] = useState<WordAction | null>(null);
  const [removing, setRemoving] = useState<WordEntry | null>(null);
  const [busy, setBusy] = useState(false);
  const language = listName(list);

  if (state.kind === 'not-found') return <NotFound />;
  const entries = state.kind === 'ready' ? state.data.entries : [];
  const needle = query.trim().toLowerCase();
  const shown = entries.filter(
    (entry) =>
      (!needle || entry.word.toLowerCase().includes(needle)) &&
      (only === null || entry.action === only),
  );

  async function add(event: FormEvent) {
    event.preventDefault();
    const text = word.trim();
    say(null);
    if (!text) {
      setError('Type a word or phrase.');
      return;
    }
    setAdding(true);
    setError(null);
    try {
      const entry = await api<WordEntry>(paths.wordsBase, {
        method: 'POST',
        body: { list, word: text, action },
      });
      update((page) => ({ ...page, entries: [entry, ...page.entries] }));
      setHighlight(entry.id);
      setWord('');
      setQuery('');
      say(
        `“${entry.word}” added to the ${language} list as ${actionLabel(entry.action)}. It applies to new content now.`,
      );
    } catch (failure) {
      if (failure instanceof ApiError && failure.status === 409) {
        // Already there: point at it, so it can be changed instead.
        const same = entries.find((entry) => entry.word.toLowerCase() === text.toLowerCase());
        setHighlight(same?.id ?? null);
        // The server's message names the list, the action and that matching ignores case.
        setError(failure.message);
      } else {
        setError(messageOf(failure));
      }
    } finally {
      setAdding(false);
    }
  }

  async function change(entry: WordEntry, next: WordAction) {
    if (entry.action === next) return;
    say(null);
    try {
      const saved = await api<WordEntry>(paths.word(entry.id), {
        method: 'PATCH',
        body: { action: next },
      });
      update((page) => ({
        ...page,
        entries: page.entries.map((e) => (e.id === saved.id ? saved : e)),
      }));
      setHighlight(saved.id);
      say(`“${saved.word}” is now ${actionLabel(saved.action)} on the ${language} list.`);
    } catch (failure) {
      say(messageOf(failure), true);
    }
  }

  async function remove(entry: WordEntry) {
    setBusy(true);
    try {
      await api(paths.word(entry.id), { method: 'DELETE' });
      update((page) => ({ ...page, entries: page.entries.filter((e) => e.id !== entry.id) }));
      say(`“${entry.word}” removed from the ${language} list.`);
      setRemoving(null);
    } catch (failure) {
      if (failure instanceof ApiError && failure.status === 404) {
        update((page) => ({ ...page, entries: page.entries.filter((e) => e.id !== entry.id) }));
        setRemoving(null);
        say(`“${entry.word}” was already removed from the ${language} list.`);
      } else {
        say(messageOf(failure), true);
        setRemoving(null);
      }
    } finally {
      setBusy(false);
    }
  }

  return (
    <StaffPage
      id="W-MOD-06"
      title="Word lists"
      subtitle="Changes apply to new content at once."
      busy={state.kind === 'loading'}
    >
      <nav aria-label="Word lists" className="flex gap-1 border-b border-outline-subtle">
        {WORD_LISTS.map(([id, name]) => (
          <Link
            key={id}
            to={staffPaths.words(id)}
            data-testid={`W-MOD-06.tab-${id}`}
            aria-current={id === list ? 'page' : undefined}
            className={cx(
              'flex h-11 items-center gap-2 px-4 type-label-l transition-colors duration-fast',
              id === list
                ? 'text-text-primary shadow-[inset_0_-2px_0_var(--color-accent-text)]'
                : 'text-text-secondary hover:text-text-primary',
            )}
          >
            {name}
            {id === list && state.kind === 'ready' && (
              <span className="type-mono-s text-text-tertiary">{entries.length}</span>
            )}
          </Link>
        ))}
      </nav>

      <form onSubmit={(event) => void add(event)} className="flex flex-wrap items-start gap-3">
        <div className="w-full tablet:w-80">
          <TextField
            label="New word or phrase"
            value={word}
            placeholder="Type a word"
            counterLimit={WORD_MAX}
            testId="W-MOD-06.word"
            errorTestId="W-MOD-06.error"
            error={error ?? undefined}
            onChange={(next) => {
              setWord(next);
              setError(null);
            }}
          />
        </div>
        <ChoiceGroup
          label="Action"
          name="W-MOD-06-action"
          testId="W-MOD-06.action"
          value={action}
          onChange={setAction}
          options={[
            ['flag', 'Flag', 'flag'],
            ['block', 'Block', 'block'],
          ]}
        />
        <Button
          type="submit"
          variant="primary"
          icon="add"
          testId="W-MOD-06.add"
          loading={adding}
          className="self-end tablet:mt-6.5 tablet:self-start"
        >
          Add
        </Button>
      </form>
      <p className="type-body-m text-text-tertiary">
        Block: the text is refused with a reason. Flag: it is published and sent to the queue.
      </p>
      {status && (
        <Banner variant="inline" tone={failed ? 'danger' : 'success'} testId="W-MOD-06.status">
          {status}
        </Banner>
      )}

      {state.kind === 'failed' ? (
        <StaffError
          testId="W-MOD-06.error-load"
          title="The word list couldn't be loaded"
          onReload={() => reload()}
        />
      ) : state.kind === 'loading' ? (
        <LoadingRows rows={4} />
      ) : entries.length === 0 ? (
        <EmptyState
          icon="spellcheck"
          title={`The ${language} list is empty.`}
          testId="W-MOD-06.empty"
        />
      ) : (
        <>
          <div className="flex flex-wrap items-center gap-2">
            <div className="relative flex h-10 w-full items-center tablet:w-72">
              <Icon
                name="search"
                size={20}
                className="pointer-events-none absolute left-3 text-text-secondary"
              />
              <input
                type="text"
                role="searchbox"
                aria-label="Search the list"
                placeholder="Search the list"
                data-testid="W-MOD-06.search"
                value={query}
                onChange={(event) => setQuery(event.target.value)}
                className="h-full w-full rounded-m border border-outline-subtle bg-surface-1 pr-3 pl-10 type-body-m text-text-primary placeholder:text-text-tertiary focus:border-accent-text focus:outline-none"
              />
            </div>
            <FilterMenu
              label="Action"
              value={only}
              testId="W-MOD-06.action-filter"
              options={[
                [null, 'All'],
                ['flag', 'Flag'],
                ['block', 'Block'],
              ]}
              onChange={setOnly}
            />
            <p data-testid="W-MOD-06.count" className="ml-auto type-mono-s text-text-tertiary">
              {shown.length === entries.length
                ? `${entries.length} ${entries.length === 1 ? 'entry' : 'entries'}`
                : `${shown.length} of ${entries.length}`}
            </p>
          </div>
          {shown.length === 0 ? (
            <EmptyState
              icon="search_off"
              title="No entries match"
              text="Try another word or action."
            />
          ) : (
            <DataTable
              label={`${language} word list`}
              columns={[
                {
                  key: 'word',
                  header: 'Word',
                  render: (entry) => (
                    <span className="font-mono [overflow-wrap:anywhere]">{entry.word}</span>
                  ),
                },
                {
                  key: 'action',
                  header: 'Action',
                  className: 'w-32',
                  render: (entry) => (
                    <Menu
                      label={`Change the action of “${entry.word}”`}
                      buttonClassName="inline-flex items-center gap-0.5 rounded-full hover:opacity-80 pointer-coarse:min-h-11"
                      button={
                        <>
                          <StatusBadge kind={entry.action} text={actionLabel(entry.action)} />
                          <Icon name="expand_more" size={16} className="text-text-tertiary" />
                        </>
                      }
                      entries={(['flag', 'block'] as WordAction[]).map((option) => ({
                        kind: 'button' as const,
                        label: actionLabel(option),
                        icon: option === entry.action ? 'check' : undefined,
                        onSelect: () => void change(entry, option),
                      }))}
                    />
                  ),
                },
                {
                  key: 'by',
                  header: 'Added by',
                  className: 'w-40 max-tablet:hidden',
                  render: (entry) => <span className="text-text-secondary">{addedBy(entry)}</span>,
                },
                {
                  key: 'date',
                  header: 'Date',
                  className: 'w-32 max-tablet:hidden',
                  sortable: true,
                  render: (entry) => (
                    <span className="type-mono-s whitespace-nowrap text-text-secondary">
                      {day(entry.added_at)}
                    </span>
                  ),
                },
                {
                  key: 'remove',
                  header: '',
                  className: 'w-14',
                  align: 'end',
                  render: (entry) => (
                    <Button
                      variant="ghost"
                      size="s"
                      icon="delete"
                      label={`Remove “${entry.word}” from the list`}
                      testId="W-MOD-06.remove"
                      onClick={() => setRemoving(entry)}
                    />
                  ),
                },
              ]}
              rows={shown}
              rowKey={(entry) => entry.id}
              rowTestId={(entry) => `W-MOD-06.entry-${entry.id}`}
              sort={{ key: 'date', direction: 'descending' }}
              currentKey={highlight}
            />
          )}
        </>
      )}

      {removing && (
        <Confirmation
          titleStyle="plain"
          testId="W-MOD-06.remove-dialog"
          cancelTestId="W-MOD-06.remove-dialog.cancel"
          title={`Remove “${removing.word}” from the ${language} list?`}
          text="New content with this word will no longer be flagged. Items already in the queue stay there."
          confirmLabel="Remove word"
          destructive
          busy={busy}
          confirm={{ testId: 'W-MOD-06.remove-dialog.confirm' }}
          onConfirm={() => void remove(removing)}
          onCancel={() => setRemoving(null)}
        />
      )}
    </StaffPage>
  );
}
