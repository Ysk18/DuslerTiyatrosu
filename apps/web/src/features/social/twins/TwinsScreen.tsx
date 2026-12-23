import { type ComponentProps, useCallback, useEffect, useMemo, useState } from 'react';
import { Link, useNavigate, useParams, useSearchParams } from 'react-router';
import { api } from '../../../api/client.ts';
import { useLive } from '../../../api/live.ts';
import { paths } from '../../../app/paths.ts';
import { type ShellOptions, useShellOptions } from '../../../app/shellOptions.ts';
import {
  Avatar,
  BlueTick,
  BottomSheet,
  Button,
  Confirmation,
  cx,
  EmptyState,
  ErrorState,
  Icon,
  MatchBadge,
  PosterCard,
  type Relation,
  RelationButton,
  Skeleton,
  Tabs,
  useLayout,
  useRetryWhenOnline,
  UserChip,
  UserLink,
} from '../../../design/index.ts';
import { notificationFrame } from '../../../notifications/data.ts';
import {
  endpoints,
  type MatchList,
  type MatchRequests,
  sentAgo,
  sharedFavorites,
  shortDate,
  tabOf,
  toRelation,
  type TwinCard,
  type TwinList,
  type TwinsTab,
  type UserCard,
} from '../data.ts';
import { MatchedMoment } from './MatchedMoment.tsx';
import { QuickRate } from './QuickRate.tsx';
import { TwinDetail } from './TwinDetail.tsx';
import { useKeptFocus } from './useKeptFocus.ts';
import { useRelations } from './useRelations.ts';

type Loaded<T> = { status: 'loading' } | { status: 'ready'; data: T } | { status: 'failed' };

const SHELL: ShellOptions = { bleed: true };

/** GETs `path`, again after `reload()`; a reload keeps what is shown until the answer comes. */
function useLoad<T>(path: string): [Loaded<T>, () => void, (update: (data: T) => T) => void] {
  const [state, setState] = useState<Loaded<T>>({ status: 'loading' });
  const [version, setVersion] = useState(0);
  useEffect(() => {
    const controller = new AbortController();
    api<T>(path, { signal: controller.signal })
      .then((data) => setState({ status: 'ready', data }))
      .catch(() => {
        if (controller.signal.aborted) return;
        // A live reload that fails keeps what is shown.
        setState((current) => (current.status === 'ready' ? current : { status: 'failed' }));
      });
    return () => controller.abort();
  }, [path, version]);
  const reload = useCallback(() => setVersion((current) => current + 1), []);
  useRetryWhenOnline(state.status === 'failed', reload);
  const update = useCallback(
    (change: (data: T) => T) =>
      setState((current) =>
        current.status === 'ready' ? { status: 'ready', data: change(current.data) } : current,
      ),
    [],
  );
  return [state, reload, update];
}

/**
 * W-TWINS-02 · Film twins (FR-09.2–FR-09.4, FR-10.4): the twins (best match first, at most 20),
 * the match requests and the matches, as tabs (`?tab=`). A twin opens its detail (W-TWINS-01,
 * `/twins/{id}`): a side panel from 1280 px, a full page from 768 px, a sheet on phones. With
 * too few ratings the twins tab rates popular films instead. Live: a match notification reloads
 * the lists (UI-182). Logged in only (`RequireLogin` in `routes.tsx`).
 */
export default function TwinsScreen() {
  useShellOptions(SHELL);
  const { userId } = useParams();
  const [search] = useSearchParams();
  const tab = tabOf(search);
  const navigate = useNavigate();
  const layout = useLayout();
  const phone = layout === 'phone';

  const [twins, reloadTwins, updateTwins] = useLoad<TwinList>(endpoints.twins);
  const [requests, reloadRequests, updateRequests] = useLoad<MatchRequests>(endpoints.requests);
  const [matches, reloadMatches, updateMatches] = useLoad<MatchList>(endpoints.matches);

  const { remember, keep } = useKeptFocus();

  const moved = useCallback(
    (user: UserCard, relation: Relation) => {
      keep();
      updateRequests((data) => ({
        received: data.received.filter((entry) => entry.user.id !== user.id),
        sent:
          relation === 'sent'
            ? [
                { user, sent_at: new Date().toISOString() },
                ...data.sent.filter((e) => e.user.id !== user.id),
              ]
            : data.sent.filter((entry) => entry.user.id !== user.id),
      }));
      if (relation === 'matched') {
        updateMatches((data) => ({
          matches: [
            { user, matched_at: new Date().toISOString() },
            ...data.matches.filter((entry) => entry.user.id !== user.id),
          ],
        }));
      }
      updateTwins((data) => ({
        ...data,
        twins: data.twins.map((twin) =>
          twin.user.id === user.id ? { ...twin, relation: fromRelation(relation) } : twin,
        ),
      }));
    },
    [keep, updateMatches, updateRequests, updateTwins],
  );
  const relations = useRelations(moved, remember);

  const reloadAll = useCallback(() => {
    reloadTwins();
    reloadRequests();
    reloadMatches();
  }, [reloadMatches, reloadRequests, reloadTwins]);

  useLive({
    frame: (raw) => {
      const frame = notificationFrame(raw);
      if (!frame) return;
      // A request, a withdrawal (its notice is deleted) or a match changes these lists.
      if (frame.type === 'notification.deleted') reloadAll();
      else if (frame.type !== 'notification.read') {
        const kind = frame.data.notification.kind;
        if (kind === 'match_requested' || kind === 'match_approved') reloadAll();
      }
    },
    resync: reloadAll,
  });

  const percents = useMemo(() => {
    const map = new Map<string, number>();
    if (twins.status === 'ready') {
      for (const twin of twins.data.twins) map.set(twin.user.id, twin.match_percent);
    }
    return map;
  }, [twins]);
  const percentOf = (user: UserCard) => percents.get(user.id) ?? null;

  const waiting = requests.status === 'ready' ? requests.data.received.length : 0;
  const closeDetail = () => navigate(paths.twins(tab));
  const detailOpen = Boolean(userId);
  const detailAsPage = detailOpen && (layout === 'tablet' || layout === 'compact');
  const detailAsPanel = detailOpen && layout === 'wide';

  const list = (
    <section
      data-testid="W-TWINS-02"
      className={cx(
        'mx-auto flex w-full min-w-0 flex-col gap-5 px-4 py-6 tablet:px-8 laptop:py-8',
        detailAsPanel ? 'max-w-200' : 'max-w-215',
      )}
    >
      <header className="flex flex-col gap-1">
        <h1 className="type-display-xl text-text-primary uppercase max-tablet:type-display-m">
          {phone ? 'Film twins' : 'Find your film twin'}
        </h1>
        {/* Not above the too-few-ratings gate, and no count the list may not reach (RR-053). */}
        {tab === 'twins' &&
          !phone &&
          twins.status === 'ready' &&
          twins.data.status !== 'too_few_ratings' && (
            <p className="type-body-l text-text-secondary">
              Your closest matches by taste. Updated daily.
            </p>
          )}
      </header>
      <TwinsTabs tab={tab} waiting={waiting} />
      {tab === 'twins' && (
        <TwinsTabPanel
          twins={twins}
          reload={reloadTwins}
          relations={relations}
          selected={userId}
          compact={phone}
        />
      )}
      {tab === 'requests' && (
        <RequestsPanel
          requests={requests}
          reload={reloadRequests}
          relations={relations}
          percentOf={percentOf}
          compact={phone}
        />
      )}
      {tab === 'matches' && (
        <MatchesPanel
          matches={matches}
          reload={reloadMatches}
          percentOf={percentOf}
          compact={phone}
        />
      )}
    </section>
  );

  const detail = userId ? (
    <TwinDetail
      key={userId}
      userId={userId}
      relations={relations}
      messageTo={paths.message}
      sheet={phone}
      // As a page (768–1279 px) the back link is the one way back (RR-052).
      onClose={detailAsPage ? undefined : closeDetail}
    />
  ) : null;

  return (
    <div className="flex min-h-full w-full">
      {detailAsPage ? (
        <div className="mx-auto flex w-full max-w-200 flex-col gap-4 px-4 py-6 tablet:px-8">
          <Link
            to={paths.twins(tab)}
            className="inline-flex min-h-11 items-center gap-2 self-start type-label-l text-text-secondary hover:text-text-primary"
          >
            <Icon name="arrow_back" size={20} />
            Film twins
          </Link>
          {detail}
        </div>
      ) : (
        <div className="min-w-0 flex-1">{list}</div>
      )}
      {detailAsPanel && (
        <aside
          aria-label="Twin detail"
          className="sticky top-16 h-[calc(100dvh-var(--spacing)*16)] w-105 shrink-0 overflow-y-auto border-l border-surface-2 bg-surface-1 px-6 py-8"
        >
          {detail}
        </aside>
      )}
      {phone && detail && userId && (
        <PhoneSheet userId={userId} twins={twins} onClose={closeDetail}>
          {detail}
        </PhoneSheet>
      )}
      {relations.asking && (
        <Confirmation
          testId={`W-TWINS-02.${relations.asking.kind}-confirmation`}
          cancelTestId={`W-TWINS-02.${relations.asking.kind}-confirmation.keep`}
          title={
            relations.asking.kind === 'withdraw'
              ? 'Withdraw your request?'
              : `Decline ${relations.asking.user.username}'s request?`
          }
          text={
            relations.asking.kind === 'withdraw'
              ? `${relations.asking.user.username} won't be told. You can send a new request any time.`
              : `${relations.asking.user.username} won't be told. You can still send them a request later.`
          }
          confirmLabel={relations.asking.kind === 'withdraw' ? 'Withdraw' : 'Decline'}
          cancelLabel="Keep request"
          busy={relations.busy === relations.asking.user.id}
          confirm={{
            variant: 'secondary',
            testId: `W-TWINS-02.${relations.asking.kind}-confirmation.confirm`,
          }}
          onConfirm={() => void relations.confirm()}
          onCancel={() => relations.ask(null)}
        />
      )}
      {relations.matched && (
        <MatchedMoment
          user={relations.matched.user}
          percent={relations.matched.percent ?? percentOf(relations.matched.user)}
          messageTo={paths.message(relations.matched.user.id)}
          onClose={relations.closeMatched}
        />
      )}
    </div>
  );
}

function fromRelation(relation: Relation): TwinCard['relation'] {
  return relation === 'sent'
    ? 'request_sent'
    : relation === 'received'
      ? 'request_received'
      : relation;
}

/** On phones the detail is a sheet over the list (W-TWINS-02.detail-phone-web). */
function PhoneSheet({
  userId,
  twins,
  onClose,
  children,
}: {
  userId: string;
  twins: Loaded<TwinList>;
  onClose: () => void;
  children: React.ReactNode;
}) {
  const name =
    twins.status === 'ready'
      ? (nameOrNull(twins.data.twins.find((twin) => twin.user.id === userId)?.user) ?? 'Film twin')
      : 'Film twin';
  return (
    // The name is drawn beside the ring, with its tick (WDI-023).
    <BottomSheet title={name} hideTitle onClose={onClose}>
      {children}
    </BottomSheet>
  );
}

const TABS: { tab: TwinsTab; label: string }[] = [
  { tab: 'twins', label: 'Twins' },
  { tab: 'requests', label: 'Requests' },
  { tab: 'matches', label: 'Matches' },
];

/** Twins · Requests (with the received count) · Matches (C-TABS); each tab has its address. */
function TwinsTabs({ tab, waiting }: { tab: TwinsTab; waiting: number }) {
  return (
    <Tabs
      label="Film twins"
      value={tab}
      items={TABS.map((item) => ({
        value: item.tab,
        label: item.label,
        to: paths.twins(item.tab),
        testId: `W-TWINS-02.tab.${item.tab}`,
        ...(item.tab === 'requests' && waiting > 0
          ? { badge: waiting, badgeLabel: `${waiting} waiting` }
          : {}),
      }))}
    />
  );
}

function Loading({ rows = 4 }: { rows?: number }) {
  return (
    <div aria-busy="true" className="flex flex-col gap-3">
      {Array.from({ length: rows }, (_, index) => (
        <Skeleton key={index} shape="row" className="h-20" />
      ))}
    </div>
  );
}

function TwinsTabPanel({
  twins,
  reload,
  relations,
  selected,
  compact,
}: {
  twins: Loaded<TwinList>;
  reload: () => void;
  relations: ReturnType<typeof useRelations>;
  selected?: string;
  compact: boolean;
}) {
  if (twins.status === 'loading') return <Loading />;
  if (twins.status === 'failed') return <ErrorState onRetry={reload} />;
  const { status, twins: list, ratings_needed: needed } = twins.data;
  if (status === 'too_few_ratings') return <QuickRate needed={needed} onRated={reload} />;
  if (status === 'unavailable') {
    return (
      <EmptyState
        icon="cloud_off"
        title="Film twins are resting"
        text="We can't work out your film twins right now. Try again in a little while."
        testId="W-TWINS-02.unavailable"
      />
    );
  }
  if (list.length === 0) {
    return (
      <EmptyState
        icon="group"
        title="No film twins yet"
        text="Nobody's ratings are close enough to yours yet. Keep rating films."
        testId="W-TWINS-02.no-twins"
      />
    );
  }
  if (compact) {
    return (
      <ul className="flex flex-col divide-y divide-surface-2">
        {list.map((twin) => (
          <TwinRow key={twin.user.id} twin={twin} relations={relations} />
        ))}
      </ul>
    );
  }
  return (
    <ul
      className={cx(
        'grid grid-cols-1 gap-4',
        // Two columns stay beside the open panel too (W-TWINS-02.twins-desktop, RR-051).
        'tablet:grid-cols-2',
      )}
    >
      {list.map((twin) => (
        <TwinTile
          key={twin.user.id}
          twin={twin}
          relations={relations}
          selected={twin.user.id === selected}
        />
      ))}
    </ul>
  );
}

function relationProps(
  twin: { user: UserCard; relation: TwinCard['relation']; match_percent?: number },
  relations: ReturnType<typeof useRelations>,
) {
  const { user } = twin;
  const relation = relations.relationOf(user, toRelation(twin.relation));
  const percent = twin.match_percent ?? null;
  return {
    relation,
    username: user.username,
    busy: relations.busy === user.id,
    error: relations.errorOf(user),
    rateLimitedUntil: relation === 'none' ? relations.limited : null,
    messageTo: paths.message(user.id),
    onSend: () => relations.send(user, percent),
    onWithdraw: () => relations.ask({ kind: 'withdraw', user }),
    onAccept: () => relations.accept(user, percent),
    onDecline: () => relations.ask({ kind: 'decline', user }),
  };
}

/** Stretches C-RELATION-BUTTON over the card's width, as drawn (its parts share the row). */
const FULL_WIDTH =
  'mt-auto [&>span]:flex [&>span]:w-full [&>span]:items-stretch [&>span>span]:flex [&>span>span]:w-full [&>span>span>*]:flex-1';

/** A twin as a card (from 768 px): the person, the match, the shared favorites, the relation. */
/** A twin's blue tick, with the id the acceptance tests find it by (FR-03.4). */
function TwinTick({ user }: { user: UserCard }) {
  return (
    <span data-testid="W-TWINS-02.verified" className="inline-flex">
      <BlueTick size={16} accountType={user.account_type} />
    </span>
  );
}

function TwinTile({
  twin,
  relations,
  selected,
}: {
  twin: TwinCard;
  relations: ReturnType<typeof useRelations>;
  selected: boolean;
}) {
  const { user } = twin;
  return (
    <li
      data-testid={`W-TWINS-02.card.${user.id}`}
      className={cx(
        'flex min-w-0 flex-col gap-4 rounded-l border bg-surface-1 p-4',
        selected ? 'border-accent-text' : 'border-transparent',
      )}
    >
      <div className="flex items-center gap-3">
        <UserLink
          username={user.username}
          aria-label={`${user.username}'s cinema`}
          className="rounded-full"
        >
          <Avatar name={user.username} size="m" />
        </UserLink>
        <Link
          to={paths.twin(user.id)}
          data-testid="W-TWINS-02.twin"
          aria-current={selected ? 'true' : undefined}
          className="flex min-h-11 min-w-0 flex-1 flex-col justify-center rounded-s hover:[&_.name]:underline"
        >
          <span className="flex min-w-0 items-center gap-1">
            <span className="name truncate type-title-m text-text-primary">{nameOf(user)}</span>
            {user.verified && <TwinTick user={user} />}
          </span>
          <span className="truncate type-body-m text-text-tertiary">@{user.username}</span>
        </Link>
        <MatchBadge percent={twin.match_percent} />
      </div>
      {twin.shared_favorites.length > 0 && (
        <ul aria-label="Shared favorites" className="grid grid-cols-4 gap-2">
          {twin.shared_favorites.map((film) => (
            <li key={film.id}>
              <PosterCard
                film={{
                  id: film.id,
                  title: film.title,
                  year: film.release_year,
                  poster_path: film.poster_path,
                }}
                size="grid"
              />
            </li>
          ))}
        </ul>
      )}
      <p className="type-body-m text-text-secondary">
        {sharedFavorites(twin.shared_favorites_count)}
      </p>
      <div className={FULL_WIDTH}>
        <RelationButton {...relationProps(twin, relations)} size="l" look="outline" />
      </div>
    </li>
  );
}

/** A twin as a row (phones): the icon-size relation button keeps the row on one line. */
function TwinRow({
  twin,
  relations,
}: {
  twin: TwinCard;
  relations: ReturnType<typeof useRelations>;
}) {
  const { user } = twin;
  return (
    <li data-testid={`W-TWINS-02.card.${user.id}`} className="flex items-center gap-3 py-3">
      <UserLink
        username={user.username}
        aria-label={`${user.username}'s cinema`}
        className="rounded-full"
      >
        <Avatar name={user.username} size="m" />
      </UserLink>
      <Link
        to={paths.twin(user.id)}
        data-testid="W-TWINS-02.twin"
        className="flex min-h-11 min-w-0 flex-1 flex-col justify-center"
      >
        <span className="flex min-w-0 items-center gap-1">
          <span className="truncate type-title-m text-text-primary">{nameOf(user)}</span>
          {user.verified && <TwinTick user={user} />}
        </span>
        <span className="truncate type-body-m text-text-tertiary">
          {withHandle(user, sharedFavorites(twin.shared_favorites_count))}
        </span>
      </Link>
      <MatchBadge percent={twin.match_percent} />
      <PhoneRelation {...relationProps(twin, relations)} />
    </li>
  );
}

/**
 * The relation on a phone's row (W-TWINS-02.twins-phone-web): one square button, and for a
 * received request the word Accept with a square × (WDI-022).
 */
function PhoneRelation(props: ComponentProps<typeof RelationButton>) {
  if (props.relation !== 'received') return <RelationButton {...props} size="s" />;
  const { username, busy, error, onAccept, onDecline } = props;
  return (
    <span className="inline-flex shrink-0 flex-col items-end gap-1">
      <span className="inline-flex items-center gap-1.5">
        <Button
          size="s"
          variant="primary"
          loading={busy}
          testId="C-RELATION-BUTTON.accept"
          aria-label={`Accept match request from ${username}`}
          onClick={onAccept}
        >
          Accept
        </Button>
        <Button
          size="s"
          variant="outline"
          square
          icon="close"
          testId="C-RELATION-BUTTON.decline"
          label={`Decline match request from ${username}`}
          onClick={onDecline}
        />
      </span>
      {error && (
        <span
          role="alert"
          data-testid="C-RELATION-BUTTON.error"
          className="max-w-40 text-right type-body-m text-danger-text"
        >
          {error}
        </span>
      )}
    </span>
  );
}

function RequestsPanel({
  requests,
  reload,
  relations,
  percentOf,
  compact,
}: {
  requests: Loaded<MatchRequests>;
  reload: () => void;
  relations: ReturnType<typeof useRelations>;
  percentOf: (user: UserCard) => number | null;
  compact: boolean;
}) {
  if (requests.status === 'loading') return <Loading rows={3} />;
  if (requests.status === 'failed') return <ErrorState onRetry={reload} />;
  const { received, sent } = requests.data;
  const empty = (
    <EmptyState
      icon="mark_email_read"
      title="No requests"
      text="When someone sends you a match request, it shows up here."
      testId="W-TWINS-02.no-requests"
    />
  );
  if (received.length === 0 && sent.length === 0) return empty;
  return (
    <div className="flex flex-col gap-6">
      <section data-testid="W-TWINS-02.received" className="flex flex-col gap-1">
        <header className="flex items-baseline justify-between">
          <h2 className="type-display-s text-text-primary uppercase">Received</h2>
          <span className="type-mono-s text-text-tertiary uppercase">Newest first</span>
        </header>
        {received.length === 0 ? (
          <p data-testid="W-TWINS-02.no-requests" className="py-4 type-body-m text-text-secondary">
            When someone sends you a match request, it shows up here.
          </p>
        ) : (
          <ul className="flex flex-col divide-y divide-surface-2">
            {received.map((entry) => (
              <PersonRow
                key={entry.user.id}
                user={entry.user}
                subtitle={`Sent you a request · ${sentAgo(entry.sent_at)}`}
                percent={entry.match_percent ?? percentOf(entry.user)}
                compact={compact}
                relation={relationProps(
                  {
                    user: entry.user,
                    relation: 'request_received',
                    match_percent: entry.match_percent ?? percentOf(entry.user) ?? undefined,
                  },
                  relations,
                )}
              />
            ))}
          </ul>
        )}
      </section>
      {sent.length > 0 && (
        <section data-testid="W-TWINS-02.sent" className="flex flex-col gap-1">
          <h2 className="type-display-s text-text-primary uppercase">Sent</h2>
          <ul className="flex flex-col divide-y divide-surface-2">
            {sent.map((entry) => (
              <PersonRow
                key={entry.user.id}
                user={entry.user}
                subtitle={`Sent ${sentAgo(entry.sent_at)}`}
                percent={entry.match_percent ?? percentOf(entry.user)}
                compact={compact}
                relation={relationProps({ user: entry.user, relation: 'request_sent' }, relations)}
              />
            ))}
          </ul>
        </section>
      )}
    </div>
  );
}

function MatchesPanel({
  matches,
  reload,
  percentOf,
  compact,
}: {
  matches: Loaded<MatchList>;
  reload: () => void;
  percentOf: (user: UserCard) => number | null;
  compact: boolean;
}) {
  if (matches.status === 'loading') return <Loading rows={3} />;
  if (matches.status === 'failed') return <ErrorState onRetry={reload} />;
  if (matches.data.matches.length === 0) {
    return (
      <EmptyState
        icon="favorite"
        title="No matches yet"
        text="When you and a twin both approve, you can message each other."
        testId="W-TWINS-02.no-matches"
      />
    );
  }
  return (
    <ul className="flex flex-col divide-y divide-surface-2">
      {matches.data.matches.map((entry) => (
        <PersonRow
          key={entry.user.id}
          testId={`W-TWINS-02.match.${entry.user.id}`}
          user={entry.user}
          subtitle={`Matched ${shortDate(entry.matched_at, new Date(entry.matched_at).getFullYear() !== new Date().getFullYear())}`}
          percent={entry.match_percent ?? percentOf(entry.user)}
          compact={compact}
          relation={{
            relation: 'matched',
            username: entry.user.username,
            messageTo: paths.message(entry.user.id),
          }}
        />
      ))}
    </ul>
  );
}

/**
 * A person on the Requests and Matches tabs: the chip opens their cinema. With a display name
 * (BG-SOC-02) it is the name and "@username" goes in front of the subtitle.
 */
function PersonRow({
  user,
  subtitle,
  percent,
  relation,
  compact,
  testId,
}: {
  user: UserCard;
  subtitle: string;
  percent: number | null;
  relation: ComponentProps<typeof RelationButton>;
  compact: boolean;
  testId?: string;
}) {
  return (
    <li data-testid={testId} className="flex items-center gap-3 py-3">
      <div className="min-w-0 flex-1">
        {user.display_name ? (
          <UserLink
            username={user.username}
            className="flex min-h-11 min-w-0 items-center gap-3 rounded-s hover:[&_span.truncate]:underline"
          >
            <Avatar name={user.username} size="m" />
            <span className="flex min-w-0 flex-col">
              <span className="flex min-w-0 items-center gap-1">
                <span className="truncate type-label-l text-text-primary">{user.display_name}</span>
                {user.verified && <TwinTick user={user} />}
              </span>
              <span className="truncate type-body-m text-text-tertiary">
                {withHandle(user, subtitle)}
              </span>
            </span>
          </UserLink>
        ) : (
          <UserChip user={user} subtitle={subtitle} />
        )}
      </div>
      {percent !== null && <MatchBadge percent={percent} />}
      <div className="shrink-0">
        {compact ? <PhoneRelation {...relation} /> : <RelationButton {...relation} size="m" />}
      </div>
    </li>
  );
}

/** What a card calls a user: the display name, else the username (BG-SOC-02). */
function nameOf(user: UserCard): string {
  return user.display_name || user.username;
}

const nameOrNull = (user: UserCard | undefined) => (user ? nameOf(user) : null);

/** "@deniz · {rest}" when the name shown is a display name, else `rest`. */
function withHandle(user: UserCard, rest: string): string {
  return user.display_name ? `@${user.username} · ${rest}` : rest;
}
