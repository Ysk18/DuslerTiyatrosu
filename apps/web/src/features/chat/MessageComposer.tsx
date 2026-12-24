import type { Schemas } from '@solaris/api-types';
import { type RefObject, useEffect, useState } from 'react';
import { Button, Chip, Composer, Dialog, Icon, TextField, tmdbImage } from '../../design/index.ts';
import { COUNTER_FROM } from './data.ts';
import { searchFilms } from './films.ts';

export interface SpoilerTag {
  film: number | null;
  title: string | null;
}

/**
 * C-COMPOSER of the rooms page: Enter sends, Shift+Enter starts a line, ↑ from an empty field
 * focuses the last message; the counter shows from 1,800 and typing stops at 2,000; the eye
 * tags the next message as a spoiler at once; its film is chosen from the chip. A refusal stays
 * above it with the text kept; a `429` turns Send into "Try again in m:ss".
 */
export function MessageComposer({
  value,
  onChange,
  onSend,
  placeholder,
  spoiler,
  onSpoiler,
  refusal,
  rateLimitedUntil,
  inputRef,
  onArrowUp,
  reply = null,
  onCancelReply,
}: {
  value: string;
  onChange: (value: string) => void;
  onSend: () => void;
  placeholder: string;
  spoiler: SpoilerTag | null;
  onSpoiler: (tag: SpoilerTag | null) => void;
  refusal: string | null;
  rateLimitedUntil: number | null;
  inputRef: RefObject<HTMLTextAreaElement | null>;
  onArrowUp: () => void;
  /** The message being answered (BG-CHAT-11): its author and the start of its text. */
  reply?: { author: string; text: string } | null;
  onCancelReply?: () => void;
}) {
  const [picking, setPicking] = useState(false);

  return (
    <div className="px-4 pt-2 pb-3 tablet:px-5">
      {reply && (
        <div
          data-testid="W-CHAT-07.reply"
          className="mb-2 flex items-center gap-3 rounded-m border-l-3 border-accent-fill bg-surface-1 py-1.5 pr-1 pl-3"
        >
          <Icon name="reply" size={20} className="shrink-0 text-text-tertiary" />
          <span className="flex min-w-0 flex-1 flex-col">
            <span className="truncate type-label-m text-text-secondary">
              Replying to {reply.author}
            </span>
            <span className="truncate type-body-m text-text-tertiary">{reply.text}</span>
          </span>
          <Button
            variant="ghost"
            size="s"
            icon="close"
            label="Cancel reply"
            onClick={onCancelReply}
          />
        </div>
      )}
      <Composer
        value={value}
        onChange={onChange}
        onSend={onSend}
        placeholder={placeholder}
        fieldTestId="W-CHAT-07.composer"
        sendTestId="W-CHAT-07.send"
        spoilerTestId="W-CHAT-07.spoiler"
        spoilerOn={Boolean(spoiler)}
        spoilerLabel={spoiler ? 'Spoiler on: change the film' : 'Mark as spoiler'}
        // The tag goes on at once (the film is chosen from the chip), so the field and Send
        // stay in reach; pressed again, it opens the picker to change the film.
        onSpoiler={() => (spoiler ? setPicking(true) : onSpoiler({ film: null, title: null }))}
        spoiler={
          spoiler && (
            <>
              <Chip
                variant="removable"
                icon="visibility_off"
                tone="spoiler"
                label={spoiler.title ? `Spoiler · ${spoiler.title}` : 'Spoiler'}
                onRemove={() => onSpoiler(null)}
              />
              {spoiler.film === null && (
                <Button
                  variant="ghost"
                  size="s"
                  icon="movie"
                  label="Choose the film"
                  testId="W-CHAT-07.spoiler-film"
                  onClick={() => setPicking(true)}
                />
              )}
              <span className="type-body-m text-text-tertiary">
                Readers see it blurred until they reveal it.
              </span>
            </>
          )
        }
        refusal={refusal}
        rateLimitedUntil={rateLimitedUntil}
        inputRef={inputRef}
        onArrowUp={onArrowUp}
        counterFrom={COUNTER_FROM}
        hint="Enter sends · Shift+Enter new line · ↑ focuses the last message"
      />
      {picking && (
        <SpoilerPicker
          current={spoiler}
          onClose={() => setPicking(false)}
          onPick={(tag) => {
            onSpoiler(tag);
            setPicking(false);
            inputRef.current?.focus();
          }}
        />
      )}
    </div>
  );
}

/** "Spoiler about which film?" (M-CHAT-10.spoiler-pick-the-film): search, pick, tag. */
function SpoilerPicker({
  current,
  onPick,
  onClose,
}: {
  current: SpoilerTag | null;
  onPick: (tag: SpoilerTag) => void;
  onClose: () => void;
}) {
  const [query, setQuery] = useState('');
  const [films, setFilms] = useState<Schemas['FilmCardDto'][]>([]);
  const [chosen, setChosen] = useState<SpoilerTag | null>(current);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    const text = query.trim();
    if (text.length < 2) return;
    let live = true;
    const timer = setTimeout(() => {
      searchFilms(text)
        .then((found) => {
          if (!live) return;
          setFilms(found.slice(0, 8));
          setFailed(false);
        })
        .catch(() => live && setFailed(true));
    }, 250);
    return () => {
      live = false;
      clearTimeout(timer);
    };
  }, [query]);

  return (
    <Dialog
      title="Spoiler about which film?"
      onClose={onClose}
      testId="W-CHAT-07.spoiler-picker"
      actions={
        <>
          <Button variant="secondary" onClick={() => onPick({ film: null, title: null })}>
            No film
          </Button>
          <Button
            variant="primary"
            aria-disabled={!chosen?.film || undefined}
            onClick={() => chosen?.film && onPick(chosen)}
          >
            Tag as spoiler
          </Button>
        </>
      }
    >
      <TextField
        label="Search films"
        hideLabel
        icon="search"
        placeholder="Search films"
        value={query}
        onChange={setQuery}
      />
      {failed && <p className="type-body-m text-danger-text">Couldn't search. Try again.</p>}
      {films.length > 0 && (
        <div role="radiogroup" aria-label="Films" className="flex flex-col">
          {films.map((film) => {
            const selected = chosen?.film === film.id;
            return (
              <button
                key={film.id}
                type="button"
                role="radio"
                aria-checked={selected}
                onClick={() => setChosen({ film: film.id, title: film.title })}
                className="flex min-h-14 items-center gap-3 border-b border-surface-3 px-1 text-left hover:bg-surface-2"
              >
                {film.poster_path ? (
                  <img
                    src={tmdbImage(film.poster_path, 'w92') ?? undefined}
                    alt=""
                    className="h-11 w-7.5 rounded-xs object-cover"
                  />
                ) : (
                  <span aria-hidden="true" className="h-11 w-7.5 rounded-xs bg-surface-3" />
                )}
                <span className="min-w-0 flex-1 truncate type-body-l">
                  {film.title}
                  {film.release_year && (
                    <span className="text-text-tertiary"> {film.release_year}</span>
                  )}
                </span>
                {selected && <Icon name="check" size={20} className="text-accent-text" />}
              </button>
            );
          })}
        </div>
      )}
    </Dialog>
  );
}
