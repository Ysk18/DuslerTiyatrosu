import { type FormEvent, type KeyboardEvent, useRef, useState } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { MESSAGE_MAX, type Message, errorText, roomPath } from './data.ts';
import { type FilmCard, searchFilms } from './films.ts';
import { buttonStyles, fieldStyle } from './styles.ts';

interface Props {
  roomId: string;
  onSent: (message: Message) => void;
  /** The server no longer lets the user into the room (removed while inside). */
  onRemoved: () => void;
}

type Status =
  | { kind: 'idle' }
  | { kind: 'sending' }
  | { kind: 'refused'; message: string }
  | { kind: 'failed' };

const number = (n: number) => n.toLocaleString('en-US');
/** The counter shows from here on, so the limit never comes as a surprise. */
const COUNTER_FROM = MESSAGE_MAX - 200;

/** Writing a message (FR-11.8), optionally tagged as a spoiler with its film (FR-11.11). */
export default function Composer({ roomId, onSent, onRemoved }: Props) {
  const [text, setText] = useState('');
  const [spoiler, setSpoiler] = useState(false);
  const [film, setFilm] = useState<FilmCard | null>(null);
  const [status, setStatus] = useState<Status>({ kind: 'idle' });

  const length = [...text].length;
  const tooLong = length > MESSAGE_MAX;
  const canSend = text.trim() !== '' && !tooLong && status.kind !== 'sending';

  async function send() {
    if (!canSend) return;
    setStatus({ kind: 'sending' });
    try {
      const sent = await api<Message>(roomPath(roomId, '/messages'), {
        method: 'POST',
        body: { text, spoiler: spoiler ? { film: film?.id ?? null } : null },
      });
      onSent(sent);
      setText('');
      setSpoiler(false);
      setFilm(null);
      setStatus({ kind: 'idle' });
    } catch (error) {
      if (error instanceof ApiError && error.status === 404) {
        onRemoved();
      } else if (error instanceof ApiError && error.code === 'network') {
        setStatus({ kind: 'failed' });
      } else if (error instanceof ApiError && error.status === 422) {
        const reason = error.message.replace(/\.$/, '');
        setStatus({
          kind: 'refused',
          message: `This message can't be sent: ${reason}. Your text is still here.`,
        });
      } else {
        setStatus({ kind: 'refused', message: errorText(error) });
      }
    }
  }

  function onKeyDown(event: KeyboardEvent<HTMLTextAreaElement>) {
    if (event.key === 'Enter' && !event.shiftKey && !event.nativeEvent.isComposing) {
      event.preventDefault();
      void send();
    }
  }

  function onSubmit(event: FormEvent) {
    event.preventDefault();
    void send();
  }

  return (
    <form onSubmit={onSubmit} className="flex flex-col gap-2 border-t border-neutral-800 p-3">
      {spoiler && <FilmPicker film={film} onFilm={setFilm} />}
      <div className="flex items-end gap-2">
        <button
          type="button"
          aria-pressed={spoiler}
          data-testid="W-CHAT-07.spoiler"
          className={spoiler ? buttonStyles.primary : buttonStyles.secondary}
          onClick={() => {
            setSpoiler((on) => !on);
            setFilm(null);
          }}
        >
          Spoiler
        </button>
        <textarea
          aria-label="Message"
          data-testid="W-CHAT-07.composer"
          rows={2}
          value={text}
          onChange={(event) => {
            setText(event.target.value);
            if (status.kind === 'refused') setStatus({ kind: 'idle' });
          }}
          onKeyDown={onKeyDown}
          className={`${fieldStyle} resize-none`}
          aria-invalid={tooLong}
          aria-describedby="composer-help"
        />
        <button
          type="submit"
          className={buttonStyles.primary}
          disabled={!canSend}
          data-testid="W-CHAT-07.send"
        >
          Send
        </button>
      </div>
      <div id="composer-help" className="flex flex-wrap items-center gap-2 text-sm">
        {status.kind === 'sending' && (
          <span role="status" className="text-neutral-400">
            Sending…
          </span>
        )}
        {status.kind === 'refused' && (
          <span role="alert" className="text-rose-300">
            {status.message}
          </span>
        )}
        {status.kind === 'failed' && (
          <span role="alert" className="flex items-center gap-2 text-rose-300">
            Not sent.
            <button type="button" className={buttonStyles.secondary} onClick={() => void send()}>
              Retry
            </button>
          </span>
        )}
        {tooLong && (
          <span role="alert" className="text-rose-300">
            Messages can be up to 2,000 characters.
          </span>
        )}
        {length >= COUNTER_FROM && (
          <span className={`ml-auto ${tooLong ? 'text-rose-300' : 'text-neutral-400'}`}>
            {`${number(length)} / ${number(MESSAGE_MAX)}`}
          </span>
        )}
      </div>
    </form>
  );
}

/** Picks the film a spoiler is about; the tag works without one too. */
function FilmPicker({
  film,
  onFilm,
}: {
  film: FilmCard | null;
  onFilm: (film: FilmCard | null) => void;
}) {
  const [query, setQuery] = useState('');
  const [results, setResults] = useState<FilmCard[] | null>(null);
  const [failed, setFailed] = useState(false);
  // Only the newest search may show its answer: an older one can come back later (#106).
  const latest = useRef(0);

  async function search() {
    if (query.trim() === '') return;
    const asked = ++latest.current;
    setFailed(false);
    try {
      const films = await searchFilms(query);
      if (asked === latest.current) setResults(films);
    } catch {
      if (asked === latest.current) setFailed(true);
    }
  }

  if (film) {
    return (
      <div className="flex items-center gap-2 text-sm">
        <span>About {film.title}</span>
        <button type="button" className={buttonStyles.quiet} onClick={() => onFilm(null)}>
          Remove film
        </button>
      </div>
    );
  }
  return (
    <div className="flex flex-col gap-2 text-sm">
      <div className="flex gap-2">
        <input
          type="search"
          aria-label="Which film? (optional)"
          placeholder="Which film? (optional)"
          value={query}
          maxLength={100}
          onChange={(event) => setQuery(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === 'Enter') {
              event.preventDefault();
              void search();
            }
          }}
          className={fieldStyle}
        />
        <button type="button" className={buttonStyles.secondary} onClick={() => void search()}>
          Search films
        </button>
      </div>
      {failed && <p role="alert">Couldn't search films. Try again.</p>}
      {results && results.length === 0 && <p className="text-neutral-400">No films found.</p>}
      {results && results.length > 0 && (
        <ul aria-label="Films" className="flex flex-wrap gap-1">
          {results.slice(0, 8).map((result) => (
            <li key={result.id}>
              <button
                type="button"
                className={buttonStyles.secondary}
                onClick={() => onFilm(result)}
              >
                {result.release_year ? `${result.title} (${result.release_year})` : result.title}
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
