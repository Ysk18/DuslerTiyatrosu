import { useState, type FormEvent } from 'react';
import { Link, useParams } from 'react-router';
import { api } from '../../api/client.ts';
import {
  actionLabel,
  addedBy,
  buttonStyles,
  day,
  fieldStyle,
  listName,
  messageOf,
  paths,
  useLoad,
  WORD_LISTS,
  type WordAction,
  type WordEntry,
  type WordList,
} from './data.ts';
import { Confirm, LoadProblem } from './parts.tsx';

const id = 'W-MOD-06';

/** The longest entry the server takes (design W1: one to four words, at most 60 characters). */
const WORD_MAX = 60;

/**
 * W-MOD-06: the Turkish and English word lists (FR-15.1, FR-15.9). Moderators and Admins add,
 * change and remove entries; a change applies to new content at once. The server checks the
 * role on every call and answers `403` to anyone else.
 */
export default function WordListsPage() {
  const params = useParams();
  const list: WordList = params.list === 'en' ? 'en' : 'tr';
  // A new list starts with a fresh page: no search, no message, no draft.
  return <WordListView key={list} list={list} />;
}

function WordListView({ list }: { list: WordList }) {
  const [state, reload] = useLoad<{ entries: WordEntry[] }>(paths.words(list));
  // The list as loaded, then as this page changed it.
  const [edited, setEdited] = useState<WordEntry[] | null>(null);
  const loaded = state.kind === 'ready' ? state.data.entries : null;
  const entries = edited ?? loaded;
  const setEntries = (change: (all: WordEntry[]) => WordEntry[]) =>
    setEdited((previous) => change(previous ?? loaded ?? []));
  const [search, setSearch] = useState('');
  const [draft, setDraft] = useState('');
  const [action, setAction] = useState<WordAction>('flag');
  const [error, setError] = useState<string | null>(null);
  const [status, setStatus] = useState<string | null>(null);
  const [current, setCurrent] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [removing, setRemoving] = useState<WordEntry | null>(null);
  const [removeError, setRemoveError] = useState<string | null>(null);
  const name = listName(list);

  async function add(event: FormEvent) {
    event.preventDefault();
    const text = draft.trim();
    if (!text) {
      setError('Type a word or phrase.');
      return;
    }
    setBusy(true);
    setError(null);
    setStatus(null);
    try {
      const entry = await api<WordEntry>(paths.wordsBase, {
        method: 'POST',
        body: { list, word: text, action },
      });
      setEntries((all) => [entry, ...all]);
      setCurrent(entry.id);
      setDraft('');
      setStatus(
        `“${entry.word}” added to the ${name} list as ${actionLabel(entry.action)}. It applies to new content now.`,
      );
    } catch (failure) {
      setError(messageOf(failure));
      // The entry that is already there is highlighted, so it can be changed instead.
      const same = entries?.find((e) => e.word.toLowerCase() === text.toLowerCase());
      setCurrent(same?.id ?? null);
    } finally {
      setBusy(false);
    }
  }

  async function change(entry: WordEntry, next: WordAction) {
    setStatus(null);
    try {
      const saved = await api<WordEntry>(paths.word(entry.id), {
        method: 'PATCH',
        body: { action: next },
      });
      setEntries((all) => all.map((e) => (e.id === saved.id ? saved : e)));
      setStatus(`“${saved.word}” is now ${actionLabel(saved.action)} on the ${name} list.`);
    } catch (failure) {
      setStatus(messageOf(failure));
    }
  }

  async function remove(entry: WordEntry) {
    setBusy(true);
    setRemoveError(null);
    try {
      await api(paths.word(entry.id), { method: 'DELETE' });
      setEntries((all) => all.filter((e) => e.id !== entry.id));
      setRemoving(null);
      setStatus(`“${entry.word}” removed from the ${name} list.`);
    } catch (failure) {
      setRemoveError(messageOf(failure));
    } finally {
      setBusy(false);
    }
  }

  const query = search.trim().toLowerCase();
  const shown = entries?.filter((e) => e.word.toLowerCase().includes(query)) ?? [];
  return (
    <section data-testid={id} className="flex flex-col gap-4 py-6">
      <header>
        <p className="text-xs tracking-wide text-neutral-400 uppercase">
          Staff area · changes are logged
        </p>
        <h1 className="text-3xl font-bold">Word lists</h1>
        <p className="text-sm text-neutral-400">Changes apply to new content at once.</p>
      </header>

      <div
        role="tablist"
        aria-label="Word lists"
        className="flex gap-1 border-b border-neutral-800"
      >
        {WORD_LISTS.map(([value, label]) => (
          <Link
            key={value}
            role="tab"
            to={`/moderation/words/${value}`}
            aria-selected={value === list}
            data-testid={`${id}.tab-${value}`}
            className="px-3 py-2 text-sm text-neutral-300 aria-selected:font-semibold aria-selected:text-neutral-100 aria-selected:shadow-[inset_0_-2px_0_var(--color-rose-600)]"
          >
            {label}
            {value === list && entries ? ` · ${entries.length}` : ''}
          </Link>
        ))}
      </div>

      <LoadProblem state={state} missing="This list is not available." retry={reload} />

      {entries && (
        <>
          <form onSubmit={add} noValidate className="flex flex-wrap items-end gap-3">
            <label className="flex w-72 flex-col gap-1 text-sm">
              <span>New word or phrase</span>
              <input
                data-testid={`${id}.word`}
                className={fieldStyle}
                value={draft}
                maxLength={WORD_MAX}
                placeholder="Type a word"
                aria-invalid={error ? 'true' : undefined}
                aria-describedby={error ? `${id}-error` : undefined}
                onChange={(event) => {
                  setDraft(event.target.value);
                  setError(null);
                }}
              />
            </label>
            <fieldset className="flex flex-col gap-1 text-sm">
              <legend className="mb-1">Action</legend>
              <div className="flex gap-1">
                {(['flag', 'block'] as const).map((value) => (
                  <label
                    key={value}
                    className="flex items-center gap-1 rounded border border-neutral-600 px-2 py-1 has-checked:border-rose-400"
                  >
                    <input
                      type="radio"
                      name="action"
                      value={value}
                      data-testid={`${id}.action-${value}`}
                      checked={action === value}
                      onChange={() => setAction(value)}
                    />
                    {actionLabel(value)}
                  </label>
                ))}
              </div>
            </fieldset>
            <button
              type="submit"
              data-testid={`${id}.add`}
              className={buttonStyles.primary}
              disabled={busy}
            >
              Add
            </button>
          </form>
          <p className="-mt-2 text-xs text-neutral-400">
            Block: the text is refused with a reason. Flag: it is published and sent to the queue.
          </p>
          {error && (
            <p
              id={`${id}-error`}
              role="alert"
              data-testid={`${id}.error`}
              className="text-sm text-orange-300"
            >
              {error}
            </p>
          )}

          <p
            role="status"
            data-testid={`${id}.status`}
            className="min-h-5 text-sm text-emerald-300"
          >
            {status}
          </p>

          <div className="flex flex-wrap items-center justify-between gap-3">
            <label className="flex w-72 flex-col gap-1 text-sm">
              <span className="sr-only">Search the list</span>
              <input
                type="search"
                data-testid={`${id}.search`}
                className={fieldStyle}
                placeholder="Search the list"
                value={search}
                onChange={(event) => setSearch(event.target.value)}
              />
            </label>
            <span data-testid={`${id}.count`} className="text-xs tracking-wide text-neutral-400">
              {query ? `${shown.length} of ${entries.length}` : `${entries.length} entries`}
            </span>
          </div>

          {entries.length === 0 ? (
            <p className="rounded-lg border border-neutral-800 p-6 text-center text-neutral-400">
              The {name} list is empty.
            </p>
          ) : (
            <table className="w-full text-left text-sm">
              <caption className="sr-only">{name} word list</caption>
              <thead className="text-xs tracking-wide text-neutral-400 uppercase">
                <tr>
                  <th className="py-2">Word</th>
                  <th className="py-2">Action</th>
                  <th className="py-2">Added by</th>
                  <th className="py-2">Date</th>
                  <th className="py-2">
                    <span className="sr-only">Remove</span>
                  </th>
                </tr>
              </thead>
              <tbody>
                {shown.map((entry) => (
                  <tr
                    key={entry.id}
                    data-testid={`${id}.entry-${entry.id}`}
                    aria-current={entry.id === current ? 'true' : undefined}
                    className="border-t border-neutral-800 aria-[current]:bg-neutral-900"
                  >
                    <td className="py-2 font-mono break-all">{entry.word}</td>
                    <td className="py-2">
                      <select
                        aria-label={`Action for “${entry.word}”`}
                        className={fieldStyle}
                        value={entry.action}
                        onChange={(event) => change(entry, event.target.value as WordAction)}
                      >
                        <option value="flag">Flag</option>
                        <option value="block">Block</option>
                      </select>
                    </td>
                    <td className="py-2 text-neutral-300">{addedBy(entry)}</td>
                    <td className="py-2 font-mono text-neutral-300">{day(entry.added_at)}</td>
                    <td className="py-2 text-right">
                      <button
                        type="button"
                        data-testid={`${id}.remove`}
                        aria-label={`Remove “${entry.word}” from the list`}
                        className={buttonStyles.secondary}
                        onClick={() => {
                          setRemoveError(null);
                          setRemoving(entry);
                        }}
                      >
                        Remove
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </>
      )}

      {removing && (
        <Confirm
          testId={`${id}.remove-dialog`}
          eyebrow="Word lists"
          title={`Remove “${removing.word}” from the ${name} list?`}
          action="Remove word"
          danger
          busy={busy}
          error={removeError}
          onConfirm={() => remove(removing)}
          onCancel={() => setRemoving(null)}
        >
          New content with this word will no longer be flagged. Items already in the queue stay
          there.
        </Confirm>
      )}
    </section>
  );
}
