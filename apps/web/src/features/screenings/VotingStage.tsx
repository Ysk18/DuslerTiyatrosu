import { motion } from 'motion/react';
import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { api } from '../../api/client.ts';
import { paths } from '../../app/paths.ts';
import {
  Button,
  ButtonLink,
  cx,
  Icon,
  tmdbImage,
  useLayout,
  useMediaQuery,
  useReducedMotion,
  UserLink,
  useToast,
} from '../../design/index.ts';
import {
  type Candidate,
  directorNames,
  messageOf,
  type Night,
  nightPath,
  sourceOf,
} from './data.ts';
import { runtime, weekdayTime } from './format.ts';
import { PosterFill, StageGlow } from './parts.tsx';

/**
 * The voting stage (W-NIGHT-04.voting-stage, FR-13.5): one candidate at a time in the centre,
 * big No and Yes; ← no, → yes, Backspace back to the last film, Esc closes. It opens at the
 * first film without my vote; after the last one "You voted on every film". A vote can be
 * changed until the deadline (Review my votes starts from the first film again). On a touch
 * screen there are no key hints: a swipe right is yes, left is no, and a Back button returns to
 * the last film (W-NIGHT-04.voting-phone, RR-063). The stage takes the focus and a polite
 * status says the film ("Cure, 4 of 8. Vote no or yes.").
 */
export function VotingStage({ night, onClose }: { night: Night; onClose: () => void }) {
  const toast = useToast();
  const candidates = night.candidates;
  const [votes, setVotes] = useState<Record<number, boolean | null>>(() =>
    Object.fromEntries(candidates.map((c) => [c.film.id, c.my_vote ?? null])),
  );
  const first = candidates.findIndex((c) => c.my_vote === null || c.my_vote === undefined);
  const [index, setIndex] = useState(first === -1 ? candidates.length : first);
  const [history, setHistory] = useState<number[]>([]);
  const done = index >= candidates.length;
  const current: Candidate | undefined = candidates[index];
  const latest = useRef({ vote, back, onClose, done });
  const touch = useMediaQuery('(pointer: coarse)');
  const phone = useLayout() === 'phone';
  // No key hints on a phone's screen, whatever points at it (W-NIGHT-04.voting-phone).
  const keys = !touch && !phone;
  const [cast, setCast] = useState<Cast | null>(null);
  const stage = useRef<HTMLDivElement>(null);
  // The stage opens at its top, with the counter and Close on the screen (WSO-030): the page it
  // replaces may have been scrolled, and a focus scrolls too.
  useEffect(() => {
    document.documentElement.scrollTop = 0;
    stage.current?.focus({ preventScroll: true });
  }, []);

  function vote(yes: boolean) {
    if (!current) return;
    const film = current.film.id;
    setVotes((all) => ({ ...all, [film]: yes }));
    setHistory((past) => [...past, index]);
    setIndex(index + 1);
    setCast((last) => ({ key: (last?.key ?? 0) + 1, candidate: current, yes }));
    api(`${nightPath(night.id)}/votes/${film}`, { method: 'PUT', body: { yes } }).catch(
      (failure: unknown) => {
        setVotes((all) => ({ ...all, [film]: current.my_vote ?? null }));
        toast.show({ message: messageOf(failure), tone: 'error' });
      },
    );
  }

  function back() {
    const previous = history.at(-1);
    if (previous === undefined) return;
    setHistory((past) => past.slice(0, -1));
    setIndex(previous);
    setCast(null);
  }

  // Before the paint: a key pressed as soon as a film shows must count, and for that film.
  useLayoutEffect(() => {
    latest.current = { vote, back, onClose, done };
  });

  useLayoutEffect(() => {
    function onKey(event: KeyboardEvent) {
      const { vote, back, onClose, done } = latest.current;
      if (event.defaultPrevented || event.metaKey || event.ctrlKey || event.altKey) return;
      // A key held down repeats: one press is one vote.
      if (event.repeat && (event.key === 'ArrowLeft' || event.key === 'ArrowRight')) return;
      if (event.key === 'Escape') onClose();
      else if (event.key === 'Backspace') {
        event.preventDefault();
        back();
      } else if (!done && event.key === 'ArrowLeft') vote(false);
      else if (!done && event.key === 'ArrowRight') vote(true);
      else return;
    }
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);

  const total = candidates.length;
  const said = current ? `${current.film.title}, ${index + 1} of ${total}. Vote no or yes.` : '';
  return (
    <div
      ref={stage}
      tabIndex={-1}
      data-testid="W-NIGHT-04.stage"
      className="relative flex min-h-dvh w-full flex-col items-center gap-5 overflow-hidden px-3 py-4 outline-none max-tablet:justify-center tablet:min-h-[calc(100dvh-2rem)] tablet:px-4 tablet:py-12"
    >
      <StageGlow />
      <p data-testid="W-NIGHT-04.stage.live" role="status" className="sr-only">
        {done ? 'You voted on every film' : said}
      </p>
      <div className="relative flex w-full max-w-130 items-center gap-3">
        {history.length > 0 && (
          <Button
            variant="ghost"
            size="s"
            icon="undo"
            label="Back to the last film"
            testId="W-NIGHT-04.stage.back"
            onClick={back}
          />
        )}
        <span className="type-mono-s font-semibold text-warning-text">
          {done ? `${total} OF ${total}` : `${index + 1} OF ${total}`}
        </span>
        <span aria-hidden="true" className="flex flex-1 gap-1">
          {candidates.map((candidate, at) => (
            <span
              key={candidate.film.id}
              className={cx(
                'h-1 flex-1 rounded-full',
                at === index
                  ? 'bg-text-primary'
                  : votes[candidate.film.id] !== null
                    ? 'bg-warning-text'
                    : 'bg-surface-3',
              )}
            />
          ))}
        </span>
        <Button
          variant="ghost"
          size="s"
          icon="close"
          label="Close"
          testId="W-NIGHT-04.stage.close"
          onClick={onClose}
        />
      </div>

      {done ? (
        <div
          data-testid="W-NIGHT-04.stage.done"
          className="relative my-auto flex flex-col items-center gap-3 text-center"
        >
          <h1 className="type-display-l text-text-primary">You voted on every film</h1>
          <p className="type-body-m text-text-secondary">
            Voting closes {weekdayTime(night.voting_deadline)}. You can change your votes until
            then.
          </p>
          <div className="mt-2 flex flex-wrap justify-center gap-3">
            <Button
              variant="secondary"
              onClick={() => {
                setHistory([]);
                setIndex(0);
              }}
            >
              Review my votes
            </Button>
            <ButtonLink to={paths.room(night.room)} variant="primary">
              Back to the room
            </ButtonLink>
          </div>
        </div>
      ) : (
        current && (
          <>
            <div className="relative w-full max-w-55 tablet:max-w-70">
              <StageCard
                key={current.film.id}
                candidate={current}
                position={index + 1}
                total={total}
                vote={votes[current.film.id]}
                onSwipe={vote}
              />
              {cast && <CastCard key={cast.key} cast={cast} onGone={() => setCast(null)} />}
            </div>
            <div className="relative flex items-start gap-6">
              <StageButton yes={false} keys={keys} onClick={() => vote(false)} />
              <StageButton yes keys={keys} onClick={() => vote(true)} />
            </div>
            {keys && (
              <p className="relative type-mono-s text-text-tertiary">
                Backspace goes back to the last film · Esc closes
              </p>
            )}
          </>
        )
      )}
    </div>
  );
}

function StageCard({
  candidate,
  position,
  total,
  vote,
  onSwipe,
}: {
  candidate: Candidate;
  position: number;
  total: number;
  vote: boolean | null | undefined;
  /** A swipe past 80 px: right is yes, left is no. */
  onSwipe: (yes: boolean) => void;
}) {
  const [drag, setDrag] = useState<{ from: number; by: number } | null>(null);
  const film = candidate.film;
  return (
    <div
      role="group"
      aria-label={`${film.title}, ${position} of ${total}. Vote no or yes.`}
      data-testid="W-NIGHT-04.stage.card"
      onPointerDown={(event) => setDrag({ from: event.clientX, by: 0 })}
      onPointerMove={(event) =>
        setDrag((now) => (now ? { ...now, by: event.clientX - now.from } : now))
      }
      onPointerUp={(event) => {
        const by = drag ? event.clientX - drag.from : 0;
        setDrag(null);
        if (Math.abs(by) >= SWIPE) onSwipe(by > 0);
      }}
      onPointerCancel={() => setDrag(null)}
      style={
        drag?.by ? { transform: `translateX(${drag.by}px) rotate(${drag.by / 20}deg)` } : undefined
      }
      className={cx(CARD, 'touch-pan-y')}
    >
      <CardFace candidate={candidate} />
      {vote !== null && vote !== undefined && (
        <span
          className={cx(
            'absolute top-3 right-3 inline-flex items-center gap-1 rounded-full px-2.5 py-1 type-label-m',
            vote
              ? 'bg-success-container text-success-text'
              : 'bg-danger-container text-danger-text',
          )}
        >
          <Icon name={vote ? 'thumb_up' : 'thumb_down'} size={14} />
          You said {vote ? 'yes' : 'no'}
        </span>
      )}
    </div>
  );
}

const CARD =
  'relative flex aspect-poster w-full flex-col justify-end overflow-hidden rounded-ticket bg-surface-2 shadow-2 select-none';

/** The poster with the film's words on it; `still` without links (the card that goes away). */
function CardFace({ candidate, still = false }: { candidate: Candidate; still?: boolean }) {
  const film = candidate.film;
  const source = sourceOf(candidate);
  // "1997 · Kiyoshi Kurosawa · 1 h 51 min" (W-NIGHT-04.voting-stage, BG-SCR-07).
  const meta = [film.release_year, directorNames(film), runtime(film.runtime_minutes)]
    .filter(Boolean)
    .join(' · ');
  return (
    <>
      <span aria-hidden="true" className="absolute inset-0">
        <PosterFill src={tmdbImage(film.poster_path, 'w500')} />
      </span>
      <span aria-hidden="true" className="absolute inset-0 bg-(image:--gradient-scrim-poster)" />
      <div className="relative flex flex-col gap-1 p-4">
        <p className="type-display-m text-text-primary [overflow-wrap:anywhere]">{film.title}</p>
        {meta && <p className="type-body-m text-text-primary">{meta}</p>}
        <p className="type-body-m text-text-secondary">
          {source.text}
          {source.username && (
            <>
              {' '}
              {still ? (
                <span className="inline-block py-2">@{source.username}</span>
              ) : (
                <UserLink username={source.username} className="inline-block py-2 hover:underline">
                  @{source.username}
                </UserLink>
              )}
            </>
          )}
        </p>
      </div>
    </>
  );
}

/** The vote just given: its film goes away while the next one is already there. */
interface Cast {
  key: number;
  candidate: Candidate;
  yes: boolean;
}

const CAST_MS = 650;

/**
 * The film I just voted on tilts and leaves with a YES or NO stamp (W-NIGHT-04.vote-cast,
 * WSO-031). Only a sign: it is not read out and does not hold up the next vote. With reduced
 * motion it fades in its place.
 */
function CastCard({ cast, onGone }: { cast: Cast; onGone: () => void }) {
  const reduced = useReducedMotion();
  const gone = useRef(onGone);
  useEffect(() => {
    gone.current = onGone;
  });
  useEffect(() => {
    const timer = setTimeout(() => gone.current(), CAST_MS);
    return () => clearTimeout(timer);
  }, []);
  const way = cast.yes ? 1 : -1;
  return (
    <motion.div
      aria-hidden="true"
      data-testid="W-NIGHT-04.stage.cast"
      initial={{ opacity: 1 }}
      animate={
        reduced
          ? { opacity: [1, 1, 0] }
          : { opacity: [1, 1, 0], x: [0, way * 12, way * 260], rotate: [0, way * 4, way * 14] }
      }
      transition={{ duration: CAST_MS / 1000, times: [0, 0.55, 1] }}
      className={cx(CARD, 'pointer-events-none absolute! inset-0')}
    >
      <CardFace candidate={cast.candidate} still />
      <span
        className={cx(
          'absolute top-7 right-5 rotate-15 rounded-s border-4 px-3 py-1 type-display-m',
          cast.yes
            ? 'border-success-text text-success-text'
            : 'border-danger-text text-danger-text',
        )}
      >
        {cast.yes ? 'YES' : 'NO'}
      </span>
    </motion.div>
  );
}

const SWIPE = 80;

function StageButton({
  yes,
  keys,
  onClick,
}: {
  yes: boolean;
  /** Shows the ← / → key (not on touch screens). */
  keys: boolean;
  onClick: () => void;
}) {
  return (
    <div className="flex flex-col items-center gap-2">
      <button
        type="button"
        onClick={onClick}
        // Enter held down clicks again and again: one press is one vote.
        onKeyDown={(event) => {
          if (event.repeat && event.key === 'Enter') event.preventDefault();
        }}
        data-testid={yes ? 'W-NIGHT-04.stage.yes' : 'W-NIGHT-04.stage.no'}
        aria-label={yes ? 'Yes' : 'No'}
        className={cx(
          'grid size-16 place-items-center rounded-full border-2 transition-transform duration-fast hover:scale-105 tablet:size-20',
          yes
            ? 'border-success-text bg-success-container text-success-text'
            : 'border-danger-text bg-surface-1 text-danger-text',
        )}
      >
        <Icon name={yes ? 'favorite' : 'close'} size={34} />
      </button>
      <span aria-hidden="true" className="type-label-l text-text-primary">
        {yes ? 'Yes' : 'No'}
      </span>
      {keys && (
        <kbd
          aria-hidden="true"
          className="rounded-xs border border-outline-strong px-1.5 type-mono-s text-text-secondary"
        >
          {yes ? '→' : '←'}
        </kbd>
      )}
    </div>
  );
}
