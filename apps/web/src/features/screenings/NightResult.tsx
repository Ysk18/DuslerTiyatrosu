import type { Schemas } from '@solaris/api-types';
import { useState } from 'react';
import { api } from '../../api/client.ts';
import { paths } from '../../app/paths.ts';
import { Button, ButtonLink, cx, FilmLink, Icon } from '../../design/index.ts';
import {
  type Candidate,
  directorNames,
  messageOf,
  type Night,
  nightPath,
  retryAt,
  sourceOf,
  useCountry,
  useLoad,
  winnerWords,
} from './data.ts';
import { clock, dayTime, runtime } from './format.ts';
import { FilmPoster, FormError, LeaderCountdown, MonoLine, PlatformTiles } from './parts.tsx';

/**
 * W-NIGHT-05 · the result (FR-13.7, FR-13.8): when nobody said yes the creator picks the film
 * (the others wait); then tonight's film with the leader countdown to the start, where to watch
 * it in my country (Solaris never plays it), "Now playing" with the room chat while it is live,
 * and the ended night.
 */
export function NightResult({ night, onChanged }: { night: Night; onChanged: () => void }) {
  if (night.state === 'awaiting_pick') {
    return night.me.can_pick ? (
      <PickFilm night={night} onPicked={onChanged} />
    ) : (
      <WaitingForPick night={night} />
    );
  }
  if (!night.winner) return <WaitingForPick night={night} />;
  return <Winner night={night} film={night.winner} />;
}

function creatorName(night: Night): string {
  return night.created_by?.username ?? night.created_by_name;
}

function PickFilm({ night, onPicked }: { night: Night; onPicked: () => void }) {
  const [chosen, setChosen] = useState<number | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [limited, setLimited] = useState<number | null>(null);
  const film = night.candidates.find((c) => c.film.id === chosen)?.film ?? null;

  async function pick() {
    if (chosen === null) return;
    setBusy(true);
    setError(null);
    try {
      await api(`${nightPath(night.id)}/pick`, { method: 'POST', body: { film: chosen } });
      onPicked();
    } catch (failure) {
      const until = retryAt(failure);
      if (until) setLimited(until);
      else setError(messageOf(failure));
      setBusy(false);
    }
  }

  return (
    <section aria-labelledby="pick-title" className="flex flex-col gap-4">
      <div className="flex flex-col gap-1">
        <MonoLine>NO YES VOTES</MonoLine>
        <h1 id="pick-title" className="type-display-xl text-text-primary">
          Pick the film
        </h1>
        <p className="type-body-m text-text-secondary">
          Nobody voted yes, so you choose. Everyone will see the film you pick.
        </p>
      </div>
      <div role="radiogroup" aria-labelledby="pick-title" className="flex flex-col">
        {night.candidates.map((candidate) => (
          <PickRow
            key={candidate.film.id}
            candidate={candidate}
            checked={chosen === candidate.film.id}
            onChoose={() => setChosen(candidate.film.id)}
          />
        ))}
      </div>
      <div className="flex flex-col items-start gap-2">
        <Button
          variant="primary"
          aria-disabled={chosen === null || undefined}
          loading={busy}
          loadingLabel="Picking"
          rateLimitedUntil={limited}
          testId="W-NIGHT-05.pick-confirm"
          onClick={() => void pick()}
        >
          {film ? `Pick ${film.title}` : 'Pick a film'}
        </Button>
        <FormError message={error} testId="W-NIGHT-05.pick-error" />
      </div>
    </section>
  );
}

/**
 * One film to pick (W-NIGHT-05.nobody-said-yes-creator-picks): the whole row is the choice, a
 * native radio (arrows move, one Tab stop) with a 44 px target; the film page is a separate
 * icon link after it, so choosing never leaves the page (RR-017).
 */
function PickRow({
  candidate,
  checked,
  onChoose,
}: {
  candidate: Candidate;
  checked: boolean;
  onChoose: () => void;
}) {
  const source = sourceOf(candidate);
  return (
    <div
      className={cx(
        'flex items-center gap-2 border-b border-outline-subtle',
        checked && 'bg-surface-2',
      )}
    >
      <label
        data-testid={`W-NIGHT-05.pick-${candidate.film.id}`}
        className="flex min-h-14 min-w-0 flex-1 cursor-pointer items-center gap-3 py-2.5 pl-2"
      >
        <input
          type="radio"
          name="pick-film"
          value={candidate.film.id}
          checked={checked}
          onChange={onChoose}
          className="peer sr-only"
        />
        <span
          aria-hidden="true"
          className={cx(
            'grid size-6 shrink-0 place-items-center rounded-full border-2 peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-accent-text',
            checked ? 'border-accent-text' : 'border-outline-strong',
          )}
        >
          {checked && <span className="size-3 rounded-full bg-accent-text" />}
        </span>
        <FilmPoster film={candidate.film} className="w-9 rounded-xs aspect-poster" size="w92" />
        <span className="flex min-w-0 flex-1 flex-col">
          <span className="type-title-m text-text-primary [overflow-wrap:anywhere]">
            {candidate.film.title}
          </span>
          <span className="type-body-m text-text-tertiary">
            {source.text}
            {source.username && ` @${source.username}`}
          </span>
        </span>
        <MyVote vote={candidate.my_vote} />
      </label>
      <FilmLink
        id={candidate.film.id}
        aria-label={`${candidate.film.title}: film page`}
        className="mr-1 grid size-11 shrink-0 place-items-center rounded-full text-text-secondary hover:bg-surface-3 hover:text-text-primary"
      >
        <Icon name="open_in_new" size={20} />
      </FilmLink>
    </div>
  );
}

/** My vote on a candidate, read only ("Yes", "No", "Not voted"). */
export function MyVote({ vote }: { vote: boolean | null | undefined }) {
  const look =
    vote === true
      ? { icon: 'thumb_up', text: 'Yes', className: 'border-success-text/40 text-success-text' }
      : vote === false
        ? { icon: 'thumb_down', text: 'No', className: 'border-danger-text/40 text-danger-text' }
        : {
            icon: 'radio_button_unchecked',
            text: 'Not voted',
            className: 'border-outline-subtle text-text-secondary',
          };
  return (
    <span
      className={cx(
        'inline-flex h-7 shrink-0 items-center gap-1 rounded-full border px-2.5 type-label-m',
        look.className,
      )}
    >
      <Icon name={look.icon} size={14} />
      <span className="sr-only">Your vote: </span>
      {look.text}
    </span>
  );
}

function WaitingForPick({ night }: { night: Night }) {
  const name = creatorName(night);
  return (
    <section className="flex flex-col gap-2" aria-live="polite">
      <MonoLine>VOTING CLOSED</MonoLine>
      <h1 className="type-display-xl text-text-primary">Waiting for {name} to pick the film</h1>
      <p className="type-body-m text-text-secondary">Nobody said yes. {name} picks the film.</p>
    </section>
  );
}

function Winner({ night, film }: { night: Night; film: Schemas['ScreeningFilm'] }) {
  const country = useCountry();
  // The night carries the film's directors and platforms in my country (BG-SCR-07); while
  // either is empty (details not stored yet, or the contract placeholder) the film page is read,
  // which also stores the details (FR-05.14).
  const own = film.directors.length > 0 && film.platforms.length > 0;
  const [page] = useLoad<Schemas['FilmPageDto']>(
    own ? null : `/api/films/${film.id}?country=${encodeURIComponent(country)}`,
  );
  const details = page.kind === 'ready' ? page.data : null;
  const directors =
    directorNames(film) ?? (details?.film.directors.map((d) => d.name).join(', ') || null);
  const platforms = film.platforms.length > 0 ? film.platforms : details?.details?.platforms;
  const facts = [
    winnerWords(night)?.result ?? `${night.participant_count} going`,
    directors,
    runtime(film.runtime_minutes ?? details?.film.runtime_minutes),
  ]
    .filter(Boolean)
    .join(' · ');
  const live = night.state === 'live';
  const ended = night.state === 'ended';

  return (
    <section
      aria-labelledby="winner-title"
      className="flex flex-col items-center gap-4 tablet:flex-row tablet:items-center tablet:gap-9"
    >
      <div className="relative w-39 shrink-0 tablet:w-66">
        <FilmPoster
          film={film}
          size="w500"
          className={cx(
            'w-full rounded-ticket border-2 aspect-poster',
            ended
              ? 'border-outline-strong opacity-80'
              : live
                ? 'border-accent-fill shadow-[0_0_80px_color-mix(in_srgb,var(--color-accent-fill)_35%,transparent)]'
                : 'border-warning-text shadow-[0_0_80px_color-mix(in_srgb,var(--color-warning-text)_25%,transparent)]',
          )}
        />
        <span
          className={cx(
            'absolute -top-3 left-1/2 -translate-x-1/2 rounded-full px-3 py-1 type-mono-s font-bold whitespace-nowrap',
            // Red while it plays, as on the night's card (WSO-043).
            live ? 'bg-accent-fill text-accent-on-fill' : 'bg-warning-text text-surface-0',
          )}
        >
          {live ? 'NOW PLAYING' : ended ? 'WATCHED' : "TONIGHT'S FILM"}
        </span>
      </div>
      <div className="flex min-w-0 flex-col items-center gap-4 text-center tablet:items-start tablet:text-left [&_ul]:justify-center tablet:[&_ul]:justify-start">
        <div className="flex flex-col items-center gap-1.5 tablet:items-start">
          <h1
            id="winner-title"
            className="type-display-xl text-text-primary [overflow-wrap:anywhere] laptop-compact:text-[length:calc(var(--text-display-xl)*1.5)] laptop-compact:leading-[0.92]"
          >
            <FilmLink id={film.id} testId="W-NIGHT-05.winner" className="hover:underline">
              {film.title}
            </FilmLink>
          </h1>
          {facts && <p className="type-body-m text-text-secondary">{facts}</p>}
        </div>
        {night.state === 'scheduled' && (
          <LeaderCountdown
            to={night.starts_at}
            caption={`Starts ${dayTime(night.starts_at)}`}
            testId="W-NIGHT-05.countdown"
          />
        )}
        {live && (
          <div className="flex flex-col items-start gap-3">
            <p className="type-body-l text-text-primary">
              {night.ends_at ? `Live until ${clock(night.ends_at)}. ` : ''}Solaris does not play the
              film; the room chat is the live chat.
            </p>
            <ButtonLink
              to={paths.room(night.room)}
              variant="primary"
              icon="forum"
              testId="W-NIGHT-05.room"
            >
              Open the room chat
            </ButtonLink>
          </div>
        )}
        {ended && (
          <p className="type-body-l text-text-secondary">
            Watched together on {dayTime(night.starts_at)}.
          </p>
        )}
        <div id="where-to-watch">
          {platforms ? (
            <PlatformTiles
              platforms={platforms}
              country={country}
              testId="W-NIGHT-05.where-to-watch"
            />
          ) : (
            page.kind !== 'loading' && (
              <PlatformTiles platforms={[]} country={country} testId="W-NIGHT-05.where-to-watch" />
            )
          )}
        </div>
      </div>
    </section>
  );
}
