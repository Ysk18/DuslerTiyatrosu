import { type ReactNode, useState } from 'react';
import {
  AppBar,
  Banner,
  Bell,
  BlueTick,
  BottomNav,
  Button,
  ButtonLink,
  ChatBubble,
  Chip,
  Composer,
  Confirmation,
  Countdown,
  DataTable,
  Dialog,
  EmptyState,
  ErrorState,
  EventCard,
  Icon,
  Logo,
  MatchBadge,
  NightCard,
  NotFound,
  NotifRow,
  PosterCard,
  PosterSkeleton,
  RatingInput,
  RatingStars,
  RelationButton,
  ReportSheet,
  ReviewCard,
  SafetyMenu,
  Segmented,
  SensitiveVeil,
  Shelf,
  Skeleton,
  Switch,
  SpoilerVeil,
  StatusBadge,
  TextField,
  TicketCard,
  Toast,
  UserChip,
  useToast,
} from '../design/index.ts';

// `/__design` (development builds only, see router.tsx): every C-… component in its variants
// and states, and the tokens, to compare with design/ by eye. Nothing here talks to the API.

const COLOURS = [
  'surface-0',
  'surface-1',
  'surface-2',
  'surface-3',
  'outline-subtle',
  'outline-strong',
  'text-primary',
  'text-secondary',
  'text-tertiary',
  'accent-fill',
  'accent-on-fill',
  'accent-text',
  'accent-container',
  'success-text',
  'success-container',
  'warning-text',
  'warning-container',
  'danger-text',
  'danger-container',
  'verified-tick',
  'verified-container',
  'verified-text',
  'spoiler-veil',
  'spoiler-text',
];

const TYPE = [
  'type-display-xl',
  'type-display-l',
  'type-display-m',
  'type-display-s',
  'type-title-l',
  'type-title-m',
  'type-body-l',
  'type-body-m',
  'type-label-l',
  'type-label-m',
  'type-mono-s',
];

const RADII = [
  'rounded-xs',
  'rounded-poster',
  'rounded-s',
  'rounded-m',
  'rounded-l',
  'rounded-ticket',
  'rounded-sheet',
];
const SHADOWS = ['shadow-1', 'shadow-2', 'shadow-3', 'shadow-4'];
const SPACES = ['w-1', 'w-2', 'w-3', 'w-4', 'w-5', 'w-6', 'w-8', 'w-10', 'w-12', 'w-16'];

const FILMS = [
  { id: 1, title: 'Past Lives', year: 2023, poster_path: null },
  { id: 2, title: 'Aftersun', year: 2022, poster_path: null },
  { id: 3, title: 'Anatomy of a Fall', year: 2023, poster_path: null },
  {
    id: 4,
    title: 'A title that is far too long to fit on one line of a poster',
    year: 1984,
    poster_path: null,
  },
  { id: 5, title: 'Fallen Leaves', year: 2023, poster_path: null },
  { id: 6, title: 'Perfect Days', year: 2023, poster_path: null },
];

const IN_TWO_DAYS = new Date(Date.now() + 2 * 86_400_000 + 3 * 3_600_000).toISOString();
const SOON = new Date(Date.now() + 42_000).toISOString();
const NOW_ISO = new Date().toISOString();
const IN_42_SECONDS = Date.now() + 42_000;

export default function DesignPage() {
  return (
    <div data-testid="DESIGN" className="flex flex-col gap-12 pb-24">
      <header className="flex flex-col gap-2">
        <p className="type-mono-s text-accent-text">/__design · development only</p>
        <h1 className="type-display-xl">Solaris design system</h1>
        <p className="max-w-160 type-body-l text-text-secondary">
          The tokens from design/tokens/solaris.tokens.json and every C-… component of
          design/components.md, in its variants and states.
        </p>
      </header>

      <Section title="Tokens">
        <Group title="Colour (dark theme)">
          <div className="grid grid-cols-2 gap-3 tablet:grid-cols-4 laptop:grid-cols-6">
            {COLOURS.map((name) => (
              <div key={name} className="flex flex-col gap-1.5">
                <span
                  className="h-14 rounded-m border border-outline-subtle"
                  style={{ background: `var(--color-${name})` }}
                />
                <span className="type-mono-s normal-case text-text-secondary">{name}</span>
              </div>
            ))}
          </div>
        </Group>
        <Group title="Type">
          <div className="flex flex-col gap-3">
            {TYPE.map((name) => (
              <p key={name} className={name}>
                {name} · The reel slipped 0123
              </p>
            ))}
          </div>
        </Group>
        <Group title="Spacing (4 px grid), radius, elevation">
          <div className="flex flex-wrap items-end gap-3">
            {SPACES.map((name) => (
              <span key={name} className="flex flex-col items-center gap-1">
                <span className={`${name} h-8 rounded-xs bg-accent-fill`} />
                <span className="type-mono-s normal-case text-text-tertiary">{name}</span>
              </span>
            ))}
          </div>
          <div className="flex flex-wrap gap-4">
            {RADII.map((name) => (
              <span
                key={name}
                className={`${name} grid size-20 place-items-center bg-surface-2 type-mono-s normal-case`}
              >
                {name.replace('rounded-', '')}
              </span>
            ))}
            {SHADOWS.map((name) => (
              <span
                key={name}
                className={`${name} grid size-20 place-items-center rounded-m bg-surface-2 type-mono-s normal-case`}
              >
                {name}
              </span>
            ))}
          </div>
        </Group>
        <Group title="Icons (Material Symbols Rounded)">
          <div className="flex flex-wrap gap-4 text-text-secondary">
            {[
              'home',
              'search',
              'forum',
              'person',
              'notifications',
              'settings',
              'logout',
              'block',
              'flag',
              'star',
              'verified',
              'shield',
              'admin_panel_settings',
              'more_horiz',
              'close',
            ].map((name) => (
              <span key={name} className="flex flex-col items-center gap-1">
                <Icon name={name} />
                <Icon name={name} filled />
                <span className="type-mono-s normal-case">{name}</span>
              </span>
            ))}
          </div>
        </Group>
      </Section>

      <Section title="Components">
        <Group title="C-BUTTON">
          <Row>
            <Button variant="primary" icon="add">
              Log film
            </Button>
            <Button variant="secondary">Secondary</Button>
            <Button variant="ghost">Ghost</Button>
            <Button variant="destructive">Remove</Button>
            <Button variant="destructive-confirm">Block</Button>
            <Button variant="ghost" icon="close" label="Close" />
            <Button variant="secondary" size="s" iconEnd="expand_more">
              Small
            </Button>
          </Row>
          <Row>
            <Button variant="primary" loading loadingLabel="Saving">
              Save
            </Button>
            <Button variant="primary" disabledReason="Choose a reason to send.">
              Send report
            </Button>
            <Button variant="primary" rateLimitedUntil={IN_42_SECONDS}>
              Log in
            </Button>
            <ButtonLink to="/register" variant="primary">
              Create account
            </ButtonLink>
          </Row>
        </Group>

        <Group title="C-TEXT-FIELD">
          <div className="grid gap-4 laptop:grid-cols-2">
            <FieldDemo label="E-mail" hint="We send a link to this address." />
            <FieldDemo
              label="Username"
              initial="ada lovelace"
              error="Use letters, numbers and _ only."
            />
            <FieldDemo
              label="Bio"
              initial="My bio with a blocked word"
              refusal="This bio can't be saved yet: it contains a blocked word."
            />
            <FieldDemo label="Password" type="password" initial="correct horse" strength />
            <FieldDemo
              label="Comment"
              multiline
              counter={120}
              initial={'A long comment '.repeat(7)}
            />
            <TextField
              label="Read-only e-mail"
              value="ece@itu.edu.tr"
              onChange={() => {}}
              readOnly
            />
            <FieldDemo
              label="Password with an error"
              type="password"
              initial="short"
              error="Use at least 10 characters."
            />
            <FieldDemo label="Search (hidden label)" type="search" icon="search" hideLabel />
          </div>
        </Group>

        <Group title="C-SWITCH">
          <SwitchDemo />
        </Group>

        <Group title="C-CHIP">
          <ChipDemo />
        </Group>

        <Group title="C-SEGMENTED">
          <SegmentedDemo />
        </Group>

        <Group title="C-POSTER-CARD and C-SHELF">
          <Row>
            <PosterCard film={FILMS[0]} size="s" />
            <PosterCard film={FILMS[1]} size="m" watched />
            <PosterCard film={FILMS[2]} size="l" watched myRating={4.5} showTitle />
            <PosterCard
              film={FILMS[3]}
              size="m"
              showTitle
              quickActions={
                <Button variant="secondary" size="s" icon="bookmark_add" label="Add to watchlist" />
              }
            />
            <PosterSkeleton size="m" />
          </Row>
          <Shelf title="For you" seeAllTo="/search">
            {FILMS.concat(FILMS.map((film) => ({ ...film, id: film.id + 10 }))).map((film) => (
              <PosterCard key={film.id} film={film} showTitle />
            ))}
          </Shelf>
          <Shelf title="With a subtitle" subtitle="Popular on Solaris until you rate 10 films.">
            {FILMS.map((film) => (
              <PosterCard key={film.id} film={film} size="s" />
            ))}
          </Shelf>
          <Shelf title="Loading shelf" loading />
        </Group>

        <Group title="C-RATING-INPUT">
          <RatingDemo />
        </Group>

        <Group title="C-REVIEW-CARD, C-SPOILER-VEIL, C-USER-CHIP, C-BLUE-TICK, C-MATCH-BADGE">
          <div className="grid gap-4 laptop:grid-cols-2">
            <ReviewCard
              author={{ username: 'mertkaya', verified: true }}
              rating={4}
              time={{ label: '2 days ago', iso: NOW_ISO }}
              text={'Quiet, patient and completely devastating in the last ten minutes. '.repeat(6)}
              menu={
                <SafetyMenu
                  id="DESIGN.review"
                  entries={[
                    { name: 'report', label: 'Report review', icon: 'flag', onSelect: () => {} },
                  ]}
                />
              }
            />
            <ReviewCard
              author={{ username: 'selin' }}
              rating={3.5}
              spoilerFilm="Aftersun"
              text="The father never comes back."
              mine
              onEdit={() => {}}
              onDelete={() => {}}
            />
          </div>
          <Row>
            <UserChip user={{ username: 'deniz', verified: true }} size="s" />
            <UserChip user={{ username: 'ece', role: 'moderator' }} showRole match={87} />
            <UserChip
              user={{ username: 'slowcinemaclub', verified: true }}
              size="l"
              subtitle="Film club · Istanbul"
            />
            <BlueTick size={24} />
            <MatchBadge percent={87} />
            <MatchBadge percent={64} variant="ring" />
            <RatingStars value={3.5} />
          </Row>
          <SpoilerVeil film="Past Lives" variant="message">
            Hae Sung leaves.
          </SpoilerVeil>
        </Group>

        <Group title="C-RELATION-BUTTON">
          <Row>
            <RelationButton relation="none" username="deniz" />
            <RelationButton relation="sent" username="deniz" />
            <RelationButton relation="received" username="deniz" />
            <RelationButton relation="matched" username="deniz" messageTo="/rooms/c-1" />
            <RelationButton relation="received" username="deniz" size="s" />
            <RelationButton
              relation="none"
              username="deniz"
              size="l"
              error="Couldn't send. Try again."
            />
          </Row>
        </Group>

        <Group title="C-CHAT-BUBBLE and C-COMPOSER">
          <div className="flex max-w-160 flex-col gap-3">
            <ChatBubble kind="system" text="deniz joined the room" />
            <ChatBubble
              kind="theirs"
              author={{ username: 'deniz', verified: true }}
              badge={<StatusBadge kind="moderator" text="Room mod" />}
              text="Anyone up for Past Lives on Friday? https://example.com/tickets"
              time={{ label: '20:14', iso: NOW_ISO }}
              actions={[
                { kind: 'button', label: 'Copy text', icon: 'content_copy', onSelect: () => {} },
                { kind: 'button', label: 'Report message', icon: 'flag', onSelect: () => {} },
              ]}
              onMore={() => {}}
            />
            <ChatBubble
              kind="mine"
              text="Yes! I'll bring snacks."
              time={{ label: '20:15', iso: NOW_ISO }}
            />
            <ChatBubble
              kind="theirs"
              author={{ username: 'ece' }}
              text="The ending…"
              spoiler={{ title: 'Past Lives' }}
            />
            <ChatBubble
              kind="theirs"
              author={{ username: 'can' }}
              showHeader={false}
              text="A moderator marked this one."
              spoiler={{ title: null, marked: true }}
            />
            <ChatBubble kind="mine" text="Sending this one" state="sending" />
            <ChatBubble kind="mine" text="This one failed" state="failed" onRetry={() => {}} />
            <ChatBubble
              kind="mine"
              text="buy followers at spam.example"
              state="refused"
              refusal="Not sent: links to this site are blocked."
            />
            <ChatBubble kind="deleted" author={{ username: 'can' }} />
            <ChatBubble kind="deleted" mine deletedText="You deleted this message" />
            <ComposerDemo />
            <Composer
              value=""
              onChange={() => {}}
              onSend={() => {}}
              disabledReason="You can't send messages in this room any more."
            />
          </div>
        </Group>

        <Group title="C-TICKET-CARD, C-NIGHT-CARD, C-EVENT-CARD, C-COUNTDOWN">
          <Row>
            <TicketCard
              film="About Dry Grasses"
              day="Sat 28 Nov"
              time="19:30"
              venue="Kadıköy Sineması"
              to="/film-events/e-1"
            />
            <TicketCard
              film="Past Lives"
              day="Fri 20 Nov"
              ticketUrl="https://example.com/tickets"
              time="21:00"
              venue="Beyoğlu Sineması"
              to="/film-events/e-2"
              today
              stacked={1}
            />
            <TicketCard
              variant="static"
              eyebrow="Admit one · Verify e-mail"
              title="ada@solaris.test"
              detail="The link works for 24 hours."
              stub={{ value: 24, label: 'hours' }}
            />
            <TicketCard
              film="Aftersun"
              day="Sun 29 Nov"
              time="18:00"
              venue="Atlas 1948"
              to="/film-events/e-3"
              state="changed"
            />
          </Row>
          <div className="grid gap-4 laptop:grid-cols-2">
            <NightCard
              title="Friday night"
              to="/movie-nights/n-1"
              state="voting"
              when={{ label: 'Fri 27 Nov · 21:00', iso: IN_TWO_DAYS }}
              countdownTo={IN_TWO_DAYS}
              actions={
                <Button variant="primary" size="s">
                  Vote
                </Button>
              }
            />
            <NightCard
              title="Sunday classics"
              to="/movie-nights/n-2"
              state="result"
              film={FILMS[0]}
              when={{ label: 'Sun 29 Nov · 20:00', iso: IN_TWO_DAYS }}
              countdownTo={IN_TWO_DAYS}
              actions={
                <Button size="s" disabledReason="Joining closed when the vote ended.">
                  Join
                </Button>
              }
            />
            <NightCard
              title="Last week"
              to="/movie-nights/n-3"
              state="ended"
              when={{ label: 'Fri 20 Nov', iso: NOW_ISO }}
            />
            <EventCard
              title="Past Lives at Kadıköy"
              to="/film-events/e-1"
              state="going"
              venue="Kadıköy Sineması"
              film={FILMS[0]}
              when={{ label: 'Sat 28 Nov · 19:30', iso: IN_TWO_DAYS }}
              countdownTo={IN_TWO_DAYS}
              actions={
                <Button size="s" icon="check">
                  Going
                </Button>
              }
            />
            <EventCard
              title="Cancelled screening"
              to="/film-events/e-2"
              state="cancelled"
              when={{ label: 'Sun 29 Nov', iso: IN_TWO_DAYS }}
            />
          </div>
          <Countdown to={IN_TWO_DAYS} variant="large" />
          <Countdown to={SOON} variant="large" />
        </Group>

        <Group title="C-BOTTOM-SHEET, C-DIALOG, C-CONFIRMATION, C-REPORT-SHEET, C-SAFETY-MENU">
          <ModalDemos />
        </Group>

        <Group title="C-TOAST and C-BANNER">
          <ToastDemo />
          <div className="flex flex-col gap-2">
            <Banner
              variant="inline"
              tone="neutral"
              icon="open_in_browser"
              title="You're in your browser."
            >
              Log in here to continue in the app.
            </Banner>
            <Banner
              variant="inline"
              tone="danger"
              title="Couldn't sign in with Google"
              action={
                <Button size="s" variant="secondary">
                  Try again
                </Button>
              }
            >
              Something went wrong on the way. Try again, or use your e-mail.
            </Banner>
            <Banner variant="inline" tone="warning" title="Too many attempts">
              Try again in 15 minutes.
            </Banner>
            <Banner kind="offline">You're offline. Some things may not load.</Banner>
            <Banner kind="reconnecting">Reconnecting…</Banner>
            <Banner kind="online">Back online, 3 new messages</Banner>
            <Banner
              kind="warning"
              action={
                <Button size="s" variant="ghost">
                  Settings
                </Button>
              }
            >
              Flag-only mode is on: new content is flagged, not blocked.
            </Banner>
          </div>
        </Group>

        <Group title="C-EMPTY-STATE, C-ERROR-STATE, C-SKELETON, C-NOT-FOUND">
          <div className="grid gap-4 laptop:grid-cols-2">
            <EmptyState
              icon="forum"
              title="Nothing here yet"
              text="You can message people once you're matched."
              action={
                <ButtonLink to="/twins" variant="primary">
                  Find your film twins
                </ButtonLink>
              }
            />
            <ErrorState onRetry={() => {}} />
            <div aria-busy="true" className="flex flex-col gap-2">
              <Skeleton shape="row" />
              <Skeleton />
              <Skeleton className="w-2/3" />
              <Skeleton shape="circle" />
            </div>
          </div>
          <div className="rounded-l border border-outline-subtle">
            <NotFound />
          </div>
        </Group>

        <Group title="C-NOTIF-ROW and C-BELL">
          <Row>
            <Bell count={0} />
            <Bell count={4} />
            <Bell count={240} />
            <Bell count={3} variant="appBar" />
          </Row>
          <ul className="flex max-w-120 flex-col gap-1 rounded-ticket bg-surface-3 p-2">
            <NotifRow
              text="Match request from mert"
              actor={{ username: 'mert', verified: true }}
              time={{ label: '14:05', iso: NOW_ISO }}
              read={false}
              href="/twins"
            />
            <NotifRow
              text="Voting closes in 1 hour"
              icon="how_to_vote"
              time={{ label: '28 Nov', iso: NOW_ISO }}
              read
              href="/movie-nights/n-1"
            />
            <NotifRow
              text="Your review was removed because it broke the community rules. Spam."
              icon="gavel"
              time={{ label: '12 Nov', iso: NOW_ISO }}
              read
              href={null}
            />
          </ul>
        </Group>

        <Group title="C-DATA-TABLE, C-STATUS-BADGE, C-SENSITIVE-VEIL">
          <Row>
            {(
              [
                'user',
                'moderator',
                'admin',
                'verified',
                'active',
                'suspended',
                'pending',
                'block',
                'flag',
              ] as const
            ).map((kind) => (
              <StatusBadge key={kind} kind={kind} />
            ))}
          </Row>
          <TableDemo />
          <SensitiveVeil reason="Blocked word">offensive words</SensitiveVeil>
        </Group>

        <Group title="C-APP-BAR, C-BOTTOM-NAV, logo">
          <div className="relative flex max-w-100 flex-col overflow-hidden rounded-l border border-outline-subtle">
            <AppBar
              title={<Logo variant="wordmark" size="l" testId="DESIGN.logo" />}
              actions={<Bell count={4} variant="appBar" />}
            />
            <AppBar title="Settings" leading="back" onLeading={() => {}} scrolled />
            <div className="relative h-24 [&_nav]:absolute">
              <BottomNav
                items={[
                  { name: 'home', to: '/__design', label: 'Home', icon: 'home' },
                  { name: 'search', to: '/search', label: 'Search', icon: 'search' },
                  { name: 'rooms', to: '/rooms', label: 'Rooms', icon: 'forum', badge: 15 },
                  { name: 'profile', to: '/u/ada', label: 'Profile', icon: 'person' },
                ]}
              />
            </div>
          </div>
          <Row>
            <Logo testId="DESIGN.logo-full" />
            <Logo variant="mark" testId="DESIGN.logo-mark" />
          </Row>
        </Group>
      </Section>
    </div>
  );
}

function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="flex flex-col gap-8">
      <h2 className="border-b border-outline-subtle pb-2 type-display-l">{title}</h2>
      {children}
    </section>
  );
}

function Group({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="flex flex-col gap-4">
      <h3 className="type-mono-s text-text-tertiary">{title}</h3>
      {children}
    </section>
  );
}

function Row({ children }: { children: ReactNode }) {
  return <div className="flex flex-wrap items-start gap-3">{children}</div>;
}

function FieldDemo({
  label,
  initial = '',
  hint,
  error,
  refusal,
  type,
  multiline,
  counter,
  strength,
  icon,
  hideLabel,
}: {
  label: string;
  initial?: string;
  hint?: string;
  error?: string;
  refusal?: string;
  type?: 'password' | 'search';
  multiline?: boolean;
  counter?: number;
  strength?: boolean;
  icon?: string;
  hideLabel?: boolean;
}) {
  const [value, setValue] = useState(initial);
  return (
    <TextField
      label={label}
      value={value}
      onChange={setValue}
      hint={hint}
      error={error}
      refusal={refusal}
      type={type}
      multiline={multiline}
      counterLimit={counter}
      strength={strength ? { score: 3, label: 'Good' } : undefined}
      icon={icon}
      hideLabel={hideLabel}
      placeholder={hideLabel ? label : undefined}
    />
  );
}

function ChipDemo() {
  const [on, setOn] = useState<string[]>(['Drama']);
  const toggle = (label: string) =>
    setOn((now) => (now.includes(label) ? now.filter((item) => item !== label) : [...now, label]));
  return (
    <Row>
      {['Drama', 'Romance', 'Comedy'].map((label) => (
        <Chip
          key={label}
          label={label}
          selected={on.includes(label)}
          onToggle={() => toggle(label)}
        />
      ))}
      <Chip label="Disabled" disabled />
      <Chip label="2020s" variant="removable" onRemove={() => {}} />
    </Row>
  );
}

function SegmentedDemo() {
  const [value, setValue] = useState<'public' | 'matches_only' | 'private'>('public');
  const [view, setView] = useState<'grid' | 'list'>('grid');
  const options = [
    { value: 'public' as const, label: 'Public' },
    { value: 'matches_only' as const, label: 'Matches only' },
    { value: 'private' as const, label: 'Private' },
  ];
  return (
    <div className="grid max-w-160 gap-6">
      <Segmented label="Diary" options={options} value={value} onChange={setValue} />
      <Segmented
        label="Watchlist"
        options={options}
        value="private"
        onChange={() => {}}
        limitReason="Your profile is private, so this can't be more open."
      />
      <Segmented
        label="Diary (pills, W-PRIVACY-01)"
        look="pills"
        options={options}
        value={value}
        onChange={setValue}
      />
      <Segmented
        label="View"
        size="s"
        options={[
          { value: 'grid', label: 'Grid', icon: 'grid_view' },
          { value: 'list', label: 'List', icon: 'view_list' },
        ]}
        value={view}
        onChange={setView}
      />
    </div>
  );
}

function RatingDemo() {
  const [value, setValue] = useState<number | null>(3.5);
  const [empty, setEmpty] = useState<number | null>(null);
  return (
    <Row>
      <RatingInput value={value} onChange={setValue} />
      <RatingInput value={empty} onChange={setEmpty} size="large" label="Your rating" />
      <RatingInput value={4} onChange={() => {}} size="quick" label="Quick rate" />
    </Row>
  );
}

function SwitchDemo() {
  const [on, setOn] = useState(true);
  return (
    <div className="flex max-w-120 flex-col gap-3">
      <Switch
        label="Use my ratings for film twins"
        description="Your ratings help find your film twins. Who can see them follows your Diary."
        checked={on}
        onChange={setOn}
      />
      <Switch label="Disabled" checked={false} onChange={() => {}} disabled />
    </div>
  );
}

function ComposerDemo() {
  const [value, setValue] = useState('');
  const [spoiler, setSpoiler] = useState(false);
  return (
    <Composer
      value={value}
      onChange={setValue}
      onSend={() => setValue('')}
      spoilerOn={spoiler}
      onSpoiler={() => setSpoiler(true)}
      spoiler={
        spoiler && (
          <Chip
            variant="removable"
            icon="visibility_off"
            label="Spoiler · Past Lives"
            onRemove={() => setSpoiler(false)}
          />
        )
      }
      hint="Enter sends · Shift+Enter new line · ↑ focuses the last message"
    />
  );
}

function ModalDemos() {
  const [open, setOpen] = useState<'dialog' | 'sheet' | 'confirm' | 'report' | null>(null);
  const [reason, setReason] = useState<string | null>(null);
  const [comment, setComment] = useState('');
  const close = () => setOpen(null);
  return (
    <Row>
      <Button onClick={() => setOpen('dialog')}>Open dialog</Button>
      <Button onClick={() => setOpen('sheet')}>Open bottom sheet</Button>
      <Button onClick={() => setOpen('confirm')}>Open confirmation</Button>
      <Button onClick={() => setOpen('report')}>Open report</Button>
      <SafetyMenu
        id="DESIGN.safety"
        entries={[
          { name: 'share', label: 'Share cinema', icon: 'share', onSelect: () => {} },
          {
            name: 'report',
            label: 'Report @deniz',
            icon: 'flag',
            onSelect: () => setOpen('report'),
          },
          {
            name: 'block',
            label: 'Block @deniz',
            icon: 'block',
            danger: true,
            onSelect: () => setOpen('confirm'),
          },
        ]}
      />
      {open === 'dialog' && (
        <Dialog
          title="Log film"
          onClose={close}
          actions={
            <>
              <Button onClick={close}>Cancel</Button>
              <Button variant="primary" onClick={close}>
                Save
              </Button>
            </>
          }
        >
          <TextField label="Review" multiline value="" onChange={() => {}} />
        </Dialog>
      )}
      {open === 'sheet' && (
        <Dialog title="Filters" presentation="sheet" onClose={close}>
          <ChipDemo />
        </Dialog>
      )}
      {open === 'confirm' && (
        <Confirmation
          title="Block @deniz?"
          text="They can't contact you or see your cinema while signed in, and you won't see theirs. They won't be told."
          confirmLabel="Block"
          destructive
          onConfirm={close}
          onCancel={close}
        />
      )}
      {open === 'report' && (
        <ReportSheet
          title="Report review"
          context="Review by @mertkareler on Past Lives"
          reasons={[
            ['spam', 'Spam'],
            ['harassment', 'Harassment'],
            ['hate_speech', 'Hate speech'],
            ['sexual_content', 'Sexual content'],
            ['spoiler', 'Spoiler'],
            ['other', 'Other'],
          ]}
          reason={reason}
          onReason={setReason}
          comment={comment}
          onComment={setComment}
          onSubmit={close}
          onCancel={close}
          testId="DESIGN.report"
        />
      )}
    </Row>
  );
}

function ToastDemo() {
  const toast = useToast();
  const [inline, setInline] = useState(false);
  return (
    <Row>
      <Button onClick={() => toast.show({ message: 'Added to watchlist', tone: 'success' })}>
        Success toast
      </Button>
      <Button
        onClick={() =>
          toast.show({
            message: "Couldn't save. Try again.",
            tone: 'error',
            action: { label: 'Retry', onClick: () => {} },
          })
        }
      >
        Error toast with action
      </Button>
      <Button onClick={() => setInline(true)}>Info toast</Button>
      {inline && (
        <Toast
          message="Link copied"
          onDismiss={() => setInline(false)}
          action={{ label: 'Undo', onClick: () => {} }}
        />
      )}
    </Row>
  );
}

interface DemoUser {
  id: string;
  username: string;
  role: 'user' | 'moderator' | 'admin';
  status: 'active' | 'suspended';
  joined: string;
}

const USERS: DemoUser[] = [
  { id: 'u1', username: 'ada', role: 'user', status: 'active', joined: '1 Nov 2026' },
  { id: 'u2', username: 'modmira', role: 'moderator', status: 'active', joined: '2 Nov 2026' },
  { id: 'u3', username: 'spammer', role: 'user', status: 'suspended', joined: '9 Nov 2026' },
];

function TableDemo() {
  const [sort, setSort] = useState<{ key: string; direction: 'ascending' | 'descending' }>({
    key: 'username',
    direction: 'ascending',
  });
  const [selected, setSelected] = useState<string | null>('u2');
  const rows = [...USERS].sort(
    (a, b) => (sort.direction === 'ascending' ? 1 : -1) * a.username.localeCompare(b.username),
  );
  return (
    <DataTable
      label="Users"
      columns={[
        {
          key: 'username',
          header: 'User',
          sortable: true,
          render: (row) => <UserChip user={{ username: row.username }} size="s" link={false} />,
        },
        { key: 'role', header: 'Role', render: (row) => <StatusBadge kind={row.role} /> },
        { key: 'status', header: 'Status', render: (row) => <StatusBadge kind={row.status} /> },
        { key: 'joined', header: 'Joined', align: 'end', render: (row) => row.joined },
      ]}
      rows={rows}
      rowKey={(row) => row.id}
      sort={sort}
      onSort={setSort}
      selectedKey={selected}
      onOpen={(row) => setSelected(row.id)}
    />
  );
}
