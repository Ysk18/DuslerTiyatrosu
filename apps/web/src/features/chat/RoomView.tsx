import {
  type MouseEvent,
  type RefObject,
  type ReactNode,
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from 'react';
import { useLocation, useNavigate } from 'react-router';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { useLiveStatus } from '../../api/live.ts';
import { paths } from '../../app/paths.ts';
import {
  Avatar,
  Banner,
  BlueTick,
  Button,
  ButtonLink,
  Confirmation,
  ContextMenu,
  cx,
  Dialog,
  EmptyState,
  ErrorState,
  Icon,
  type MenuEntry,
  Spinner,
  useMediaQuery,
  useToast,
} from '../../design/index.ts';
import BlockDialog from '../../safety/BlockDialog.tsx';
import ReportDialog from '../../safety/ReportDialog.tsx';
import { blockedToast } from '../../safety/safety.ts';
import { ConversationPane } from './Conversation.tsx';
import { RoomPreview } from './Discover.tsx';
import { useConversation } from './useConversation.ts';
import {
  canModerate,
  clockTime,
  compareMessages,
  dayKey,
  dayLabel,
  type Message,
  photoOf,
  type PublicRoom,
  quoteText,
  refusalText,
  roomMeta,
  roomName,
  roomPath,
  useApiData,
} from './data.ts';
import { InfoPane, type InfoView } from './InfoPane.tsx';
import { type MessageActions, menuEntries, type Pending } from './actions.ts';
import { MessageItem, PendingItem } from './Message.tsx';
import { MessageComposer, type SpoilerTag } from './MessageComposer.tsx';
import { RoomGone, RoomTile } from './parts.tsx';
import { useRoomsContext } from './roomsContext.ts';
import { type RoomEnd, useRoom } from './useRoom.ts';

const END_TEXT: Record<RoomEnd, string> = {
  removed:
    'You were removed from this room. It will disappear from your list when you leave this page.',
  left: "You're no longer a member of this room.",
  closed: 'This room was closed.',
};

type OpenDialog =
  | { kind: 'new' }
  | { kind: 'delete'; message: Message }
  | { kind: 'report'; message: Message }
  | { kind: 'reportUser'; user: { id: string; username: string } }
  | { kind: 'block'; user: { id: string; username: string } };

/**
 * W-CHAT-07 / W-CHAT-06: the header, the timeline (day separators, the New messages rule,
 * older pages on scroll), the composer and, on the right, Room info or the other person's
 * cinema. A room that is hidden or gone is Not found here, never why (W-SYSTEM-01).
 */
export function RoomView({ roomId }: { roomId: string }) {
  const navigate = useNavigate();
  const { me, rooms, markListRead, phone, reloadRooms } = useRoomsContext();
  const room = useRoom(roomId, me.id);
  const listed = rooms?.find((item) => item.id === roomId) ?? null;
  const details = room.details;
  const direct = (details?.kind ?? listed?.kind) === 'direct';
  const role = details?.role ?? listed?.role ?? 'member';
  const moderator = canModerate(role);
  const wide = useMediaQuery('(min-width: 1600px)');
  const { show } = useToast();

  // The other person of a conversation: the room names them (BG-CHAT-06); the list and the
  // members are the fallback while the server leaves `other` out.
  const other =
    details?.other ??
    listed?.other ??
    room.members?.find((member) => member.user.id !== me.id)?.user ??
    null;
  const conversation = useConversation(direct ? other : null);
  const name = details ? roomName({ name: details.name, other }) : listed ? roomName(listed) : '';

  // The list is read again after every frame of any room, so it often hears first of a new name,
  // role or member, or that the room is gone from it.
  const { refresh } = room;
  const heard = useRef<string | null>(null);
  const news = rooms && (listed ? [listed.name, listed.role, listed.members].join('\n') : 'gone');
  const shownNews = details && [details.name, details.role, details.members].join('\n');
  useEffect(() => {
    if (news === null || shownNews === null) return;
    if (news !== shownNews && news !== heard.current) refresh();
    heard.current = news;
  }, [news, shownNews, refresh]);

  // The New messages rule: fixed once, when both the room and the list's counter are known.
  const [firstUnread, setFirstUnread] = useState<string | null | undefined>(undefined);
  const ready = room.state.status === 'ready';
  useEffect(() => {
    if (firstUnread !== undefined || !ready || rooms === null) return;
    const count = listed?.unread ?? 0;
    const theirs = room.messages.filter((message) => message.author?.id !== me.id);
    // eslint-disable-next-line react-hooks/set-state-in-effect -- fixed once from two loads
    setFirstUnread(count > 0 && theirs.length >= count ? theirs[theirs.length - count].id : null);
    markListRead(roomId);
  }, [firstUnread, ready, rooms, listed, room.messages, me.id, markListRead, roomId]);

  // The right pane: Room info (and its pages) or the cinema; inline from 1600 px.
  const [pane, setPane] = useState<InfoView | null>(null);
  const [paneClosed, setPaneClosed] = useState(false);
  const showPane = direct ? (wide ? !paneClosed : pane !== null) : pane !== null;

  // Only the page that made the room knows when: the room itself does not say (WSO-025).
  const created = (useLocation().state as { created?: string } | null)?.created ?? null;

  // Composer
  const [draft, setDraft] = useState('');
  const [spoiler, setSpoiler] = useState<SpoilerTag | null>(null);
  const [refusal, setRefusal] = useState<string | null>(null);
  const [limitedUntil, setLimitedUntil] = useState<number | null>(null);
  const [pending, setPending] = useState<Pending[]>([]);
  const [answering, setReplying] = useState<Message | null>(null);
  // The quoted message as it is now: deleted, marked or hidden meanwhile, its words go here too.
  const replying = answering && (room.messages.find((item) => item.id === answering.id) ?? null);
  const input = useRef<HTMLTextAreaElement>(null);
  // Reply moves the focus to the composer, after the menu has given it back to the message.
  useEffect(() => {
    if (!answering) return;
    const timer = setTimeout(() => input.current?.focus(), 0);
    return () => clearTimeout(timer);
  }, [answering]);
  const scroller = useRef<HTMLDivElement>(null);
  const atBottom = useRef(true);
  // The newest message when the reader scrolled up, `null` at the bottom: what others write
  // after it is counted on the Jump button (W-CHAT-07.back-online-12-new).
  const [leftAt, setLeftAt] = useState<Message | null>(null);
  const infoToggle = useRef<HTMLButtonElement>(null);
  const counter = useRef(0);

  const [dialog, setDialog] = useState<OpenDialog | null>(null);
  const [menuAt, setMenuAt] = useState<{
    x: number;
    y: number;
    from: HTMLElement | null;
    entries: MenuEntry[];
  } | null>(null);
  const [busy, setBusy] = useState(false);

  const ended = room.ended;
  const base = roomPath(roomId);

  const post = useCallback(
    async (item: Pending) => {
      try {
        const sent = await api<Message>(`${base}/messages`, {
          method: 'POST',
          body: { text: item.text, spoiler: item.spoiler, reply_to: item.replyTo?.id },
        });
        room.change({ type: 'chat.message', data: sent });
        setPending((current) => current.filter((entry) => entry.key !== item.key));
      } catch (error) {
        const failure = error instanceof ApiError ? error : null;
        if (failure && failure.status !== 0 && failure.status < 500) {
          // Refused, too many or gone: the text goes back into the composer.
          setPending((current) => current.filter((entry) => entry.key !== item.key));
          setDraft((current) => (current === '' ? item.text : current));
          if (item.spoiler)
            setSpoiler({ film: item.spoiler.film ?? null, title: item.spoilerTitle });
          // A refused reply ("You can't reply to this message.") goes back without its quote.
          const replyRefused =
            item.replyTo !== null && failure.status === 422 && /reply/i.test(failure.message);
          if (item.replyTo && !replyRefused) setReplying((current) => current ?? item.replyTo);
          if (replyRefused) setRefusal(failure.message);
          else if (failure.status === 422) setRefusal(refusalText(failure));
          else if (failure.status === 429)
            setLimitedUntil(Date.now() + (failure.retryAfterSeconds ?? 60) * 1000);
          else if (failure.status === 404) room.lost();
          else setRefusal(failure.message);
        } else {
          setPending((current) =>
            current.map((entry) =>
              entry.key === item.key ? { ...entry, state: 'failed' } : entry,
            ),
          );
        }
      }
    },
    [base, room],
  );

  function send() {
    const text = draft.trimEnd();
    if (text.trim() === '' || (limitedUntil !== null && limitedUntil > Date.now())) return;
    counter.current += 1;
    const item: Pending = {
      key: String(counter.current),
      text,
      spoiler: spoiler ? { film: spoiler.film } : null,
      spoilerTitle: spoiler?.title ?? null,
      replyTo: replying,
      state: 'sending',
    };
    setPending((current) => [...current, item]);
    // The reader goes to what they just wrote, wherever they were (WSO-008).
    atBottom.current = true;
    setLeftAt(null);
    setDraft('');
    setSpoiler(null);
    setReplying(null);
    setRefusal(null);
    void post(item);
  }

  function retry(item: Pending) {
    const again = { ...item, state: 'sending' as const };
    setPending((current) => current.map((entry) => (entry.key === item.key ? again : entry)));
    void post(again);
  }

  async function act(
    run: () => Promise<unknown>,
    after: () => void,
    failed = "Couldn't do that. Try again.",
  ) {
    setBusy(true);
    try {
      await run();
      after();
    } catch (error) {
      if (error instanceof ApiError && error.status === 404) {
        after();
        // The message is gone, or the whole room is.
        refresh();
      } else show({ message: failed, tone: 'error' });
    } finally {
      setBusy(false);
    }
  }

  const mark = (message: Message, marked: boolean) =>
    room.change({ type: 'chat.spoiler_mark', data: { room: roomId, id: message.id, marked } });

  /** I blocked somebody from here: what they wrote is hidden from me at once (FR-02.6). */
  function onBlocked(user: { id: string; username: string }) {
    setDialog(null);
    // The conversation is hidden from both of us now, so its page is no longer here. At once: a
    // navigation may wait for a slow browser, with the messages still beside "is blocked".
    if (direct) navigate(paths.chat(), { replace: true, flushSync: true });
    else room.blocked(user.id);
    show({ message: blockedToast(user.username), tone: 'success' });
    reloadRooms();
  }

  function actionsFor(message: Message): MessageActions {
    if (message.kind !== 'text' || ended) return {};
    const mine = message.author?.id === me.id;
    const author = message.author;
    const marked = Boolean(message.spoiler_marked);
    return {
      copy: message.body
        ? () => {
            navigator.clipboard
              ?.writeText(message.body ?? '')
              .then(() => show({ message: 'Text copied' }))
              .catch(() => show({ message: "Couldn't copy the text.", tone: 'error' }));
          }
        : undefined,
      reply: () => setReplying(message),
      remove: mine || moderator ? () => setDialog({ kind: 'delete', message }) : undefined,
      mark:
        moderator && !mine && !marked && !message.spoiler
          ? () =>
              void act(
                () =>
                  api(`${base}/messages/${encodeURIComponent(message.id)}/spoiler-mark`, {
                    method: 'PUT',
                  }),
                () => mark(message, true),
              )
          : undefined,
      unmark:
        moderator && marked
          ? () =>
              void act(
                () =>
                  api(`${base}/messages/${encodeURIComponent(message.id)}/spoiler-mark`, {
                    method: 'DELETE',
                  }),
                () => mark(message, false),
              )
          : undefined,
      report: !mine ? () => setDialog({ kind: 'report', message }) : undefined,
      // In a private conversation Block is in the conversation pane, not on every line (UI-098).
      block:
        !mine && author && !direct ? () => setDialog({ kind: 'block', user: author }) : undefined,
      blockName: author?.username,
    };
  }

  function openMenu(message: Message, event: MouseEvent<HTMLElement>) {
    const entries = menuEntries(actionsFor(message));
    if (entries.length === 0) return;
    event.preventDefault();
    const target = event.currentTarget;
    const box = target.getBoundingClientRect();
    const x = event.clientX || box.left + 24;
    const y = event.clientY || box.bottom;
    setMenuAt({ x, y, from: target, entries });
  }

  // Timeline scrolling: stay at the bottom while new messages come, keep the place when older
  // pages are added on top.
  const lastHeight = useRef(0);
  // Where the page itself last scrolled to the bottom: its scroll event comes later, when the
  // content may have grown already, and must not read as the reader leaving the bottom.
  const pinnedAt = useRef<number | null>(null);
  const stick = useCallback((box: HTMLDivElement) => {
    box.scrollTop = box.scrollHeight;
    pinnedAt.current = box.scrollTop;
  }, []);
  const firstId = room.messages[0]?.id;
  useLayoutEffect(() => {
    const box = scroller.current;
    if (!box) return;
    if (atBottom.current) stick(box);
    else if (lastHeight.current && box.scrollHeight > lastHeight.current && box.scrollTop < 40)
      box.scrollTop += box.scrollHeight - lastHeight.current;
    lastHeight.current = box.scrollHeight;
  }, [room.messages.length, pending.length, firstId, ready, stick]);

  // Plan cards load after the room opens and grow from their skeletons; a reader at the bottom
  // stays at the newest item while the content grows (RR-014).
  const timelineReady = ready && room.messages.length > 0;
  useEffect(() => {
    const box = scroller.current;
    if (!box || !timelineReady || typeof ResizeObserver === 'undefined') return;
    const observer = new ResizeObserver(() => {
      if (atBottom.current) stick(box);
      lastHeight.current = box.scrollHeight;
    });
    observer.observe(box);
    if (box.firstElementChild) observer.observe(box.firstElementChild);
    return () => observer.disconnect();
  }, [timelineReady, stick]);

  function onScroll() {
    const box = scroller.current;
    if (!box) return;
    const own = pinnedAt.current !== null && Math.abs(box.scrollTop - pinnedAt.current) < 2;
    if (!own) {
      pinnedAt.current = null;
      const was = atBottom.current;
      atBottom.current = box.scrollHeight - box.scrollTop - box.clientHeight < 80;
      if (atBottom.current) setLeftAt(null);
      else if (was) setLeftAt(room.messages.at(-1) ?? null);
    }
    if (box.scrollTop < 120) void room.loadOlder();
  }

  function focusLast() {
    const items = scroller.current?.querySelectorAll<HTMLElement>('[data-message] [tabindex="0"]');
    items?.[items.length - 1]?.focus();
  }

  function jumpTo(id: string) {
    scroller.current
      ?.querySelector<HTMLElement>(`[data-message="${CSS.escape(id)}"]`)
      ?.scrollIntoView({ block: 'center' });
    room.clearCaughtUp();
  }

  const below = leftAt
    ? room.messages.filter(
        (message) => message.author?.id !== me.id && compareMessages(message, leftAt) > 0,
      ).length
    : 0;

  function jumpToEnd() {
    atBottom.current = true;
    setLeftAt(null);
    if (scroller.current) stick(scroller.current);
    // The button goes, so the focus moves on.
    input.current?.focus();
  }

  // The live connection dropped: "Reconnecting…" over the timeline until it is back (the
  // composer stays usable).
  const reconnecting = useLiveStatus() === 'reconnecting';
  const closeMenu = useCallback(() => setMenuAt(null), []);

  // The back-online banner goes after a while.
  const caught = room.caughtUp;
  const clearCaught = room.clearCaughtUp;
  useEffect(() => {
    if (!caught) return;
    const timer = setTimeout(clearCaught, 10_000);
    return () => clearTimeout(timer);
  }, [caught, clearCaught]);

  if (room.state.status === 'gone') {
    return (
      <div className="flex flex-1 flex-col">
        {phone && <PhoneBack />}
        <GoneOrPreview roomId={roomId} onJoined={room.reload} />
      </div>
    );
  }
  if (room.state.status === 'failed') {
    const retryLoad = room.state.retry;
    return (
      <div className="flex flex-1 flex-col">
        {phone && <PhoneBack />}
        <div className="flex flex-1 flex-col items-center justify-center p-6">
          <ErrorState title="Couldn't load this room." onRetry={retryLoad} />
        </div>
      </div>
    );
  }

  const header = (
    <header className="flex h-16 shrink-0 items-center gap-3 border-b border-surface-3 px-3 tablet:px-5">
      {phone && <PhoneBack />}
      {direct ? (
        <Avatar name={name || ' '} src={photoOf(other)} size="m" />
      ) : (
        <RoomTile id={roomId} name={name || ' '} size="s" />
      )}
      <div className="flex min-w-0 flex-1 flex-col">
        <div className="flex min-w-0 items-center gap-1.5">
          <h2 data-testid="W-CHAT-07.room-name" className="min-w-0 truncate type-title-m">
            {name}
          </h2>
          {direct && other?.verified && <BlueTick size={16} />}
        </div>
        <p
          data-testid="W-CHAT-07.room-meta"
          className="flex min-w-0 items-center gap-1 truncate type-body-m text-text-secondary"
        >
          {direct ? (
            <span className="truncate">{conversation.subtitle}</span>
          ) : details ? (
            <>
              <Icon name={details.kind === 'public' ? 'public' : 'lock'} size={14} />
              <span className="truncate">{roomMeta(details)}</span>
            </>
          ) : null}
        </p>
      </div>
      {!ended && details && (
        <div className="flex shrink-0 items-center gap-1">
          {!direct && !phone && (
            <ButtonLink
              to={paths.roomPlans(roomId)}
              variant="ghost"
              size="s"
              icon="event"
              testId="W-CHAT-07.plans"
              aria-label="Nights and events"
              className="max-wide:w-11 max-wide:px-0"
            >
              <span className="max-wide:sr-only">Nights and events</span>
            </ButtonLink>
          )}
          <Button
            variant="ghost"
            size="s"
            icon="add_circle"
            label="New…"
            testId="W-CHAT-07.new"
            aria-haspopup="dialog"
            onClick={() => setDialog({ kind: 'new' })}
          />
          <Button
            variant="ghost"
            size="s"
            icon={direct ? 'account_circle' : 'info'}
            // Marked while its pane is open (WSO-026).
            iconFilled={showPane}
            className={showPane ? 'bg-accent-container' : undefined}
            label={direct ? `About ${name}` : 'Room info'}
            testId="W-CHAT-07.info"
            ref={infoToggle}
            aria-expanded={showPane}
            onClick={() => {
              if (direct && wide) setPaneClosed((current) => !current);
              else setPane((current) => (current ? null : 'info'));
            }}
          />
        </div>
      )}
    </header>
  );

  const days = new Set<string>();
  const items: ReactNode[] = [];
  let previous: Message | null = null;
  for (const message of room.messages) {
    const day = dayKey(message.created_at);
    const newDay = !days.has(day);
    days.add(day);
    const rule = message.id === firstUnread;
    const before =
      newDay || rule ? (
        <>
          {newDay && (
            <div className="my-3 flex items-center gap-3" role="presentation">
              <span aria-hidden="true" className="h-px flex-1 bg-surface-3" />
              <span className="type-mono-s text-text-tertiary uppercase">
                {dayLabel(message.created_at)}
              </span>
              <span aria-hidden="true" className="h-px flex-1 bg-surface-3" />
            </div>
          )}
          {rule && (
            <div data-testid="W-CHAT-07.new-messages" className="my-2 flex items-center gap-3">
              <span aria-hidden="true" className="h-px flex-1 bg-danger-text" />
              <span className="type-mono-s text-danger-text uppercase">New messages</span>
              <span aria-hidden="true" className="h-px flex-1 bg-danger-text" />
            </div>
          )}
        </>
      ) : undefined;
    const sameRun =
      previous !== null &&
      !newDay &&
      !rule &&
      previous.kind !== 'card' &&
      previous.author?.id === message.author?.id &&
      new Date(message.created_at).getTime() - new Date(previous.created_at).getTime() < 5 * 60_000;
    const mine = message.author?.id === me.id;
    items.push(
      <MessageItem
        key={message.id}
        message={message}
        mine={mine}
        role={direct ? null : (room.roles.get(message.author?.id ?? '') ?? null)}
        showHeader={!sameRun}
        actions={actionsFor(message)}
        onContextMenu={(event) => openMenu(message, event)}
        testId={`W-CHAT-07.message-${message.id}`}
        before={before}
      />,
    );
    previous = message;
  }

  const empty = ready && room.messages.length === 0 && pending.length === 0;

  return (
    <div className="relative flex min-h-0 flex-1">
      <div className="flex min-w-0 flex-1 flex-col">
        {header}
        {reconnecting && (
          <Banner kind="reconnecting" testId="W-CHAT-07.reconnecting">
            Reconnecting…
          </Banner>
        )}
        {caught && (
          <Banner
            kind="online"
            testId="W-CHAT-07.back-online"
            action={
              <Button variant="ghost" size="s" onClick={() => jumpTo(caught.first)}>
                Show
              </Button>
            }
          >
            Back online, {caught.count} new {caught.count === 1 ? 'message' : 'messages'}
          </Banner>
        )}
        <div
          ref={scroller}
          onScroll={onScroll}
          className="relative min-h-0 flex-1 overflow-y-auto px-2 py-3 tablet:px-4"
        >
          {!ready ? (
            <div className="flex h-full items-center justify-center" aria-busy="true">
              <Spinner />
            </div>
          ) : empty ? (
            <div className="relative flex h-full items-center justify-center p-6">
              {created && (
                <p
                  data-testid="W-CHAT-07.created"
                  className="absolute inset-x-6 top-2 mx-auto w-fit rounded-full bg-surface-1 px-3 py-1.5 text-center type-label-m font-regular text-text-secondary [overflow-wrap:anywhere]"
                >
                  You created {name} · {createdAt(created)}
                </p>
              )}
              <EmptyState
                icon="waving_hand"
                title={direct ? `Say hello to ${name}` : 'Say hello'}
                text={
                  direct
                    ? 'Start with a film you both love.'
                    : 'Nobody has written yet. Start with the film everyone should see.'
                }
                action={
                  !direct && moderator && !ended ? (
                    <Button variant="outline" size="s" onClick={() => setPane('invites')}>
                      Invite people
                    </Button>
                  ) : undefined
                }
              />
            </div>
          ) : (
            <div className="flex min-h-full flex-col justify-end">
              {room.loadingOlder && (
                <p className="flex items-center justify-center gap-2 py-2 type-body-m text-text-tertiary">
                  <Spinner /> Loading older messages…
                </p>
              )}
              <ol data-testid="W-CHAT-07.messages" aria-label="Messages" className="flex flex-col">
                {items}
                {pending.map((item) => (
                  <PendingItem
                    key={`pending-${item.key}`}
                    pending={item}
                    onRetry={() => retry(item)}
                    onDiscard={() =>
                      setPending((current) => current.filter((entry) => entry.key !== item.key))
                    }
                  />
                ))}
              </ol>
            </div>
          )}
        </div>
        {below > 0 && (
          <div className="relative h-0">
            <button
              type="button"
              data-testid="W-CHAT-07.jump"
              aria-label={`${below} new ${below === 1 ? 'message' : 'messages'}. Go to the newest`}
              onClick={jumpToEnd}
              className="absolute right-4 bottom-3 z-10 inline-flex h-10 items-center gap-2 rounded-full bg-surface-3 px-4 type-label-m text-text-primary shadow-2 hover:brightness-110 tablet:right-5 pointer-coarse:h-11"
            >
              <Icon name="arrow_downward" size={18} />
              {below > 99 ? '99+' : below} new
            </button>
          </div>
        )}
        {ended ? (
          <p className="mx-3 mb-3 flex items-center gap-3 rounded-m bg-surface-1 px-4 py-3 type-body-m text-text-secondary tablet:mx-5">
            <Icon name={ended === 'closed' ? 'door_front' : 'person_off'} size={22} />
            {END_TEXT[ended]}
          </p>
        ) : (
          ready && (
            <MessageComposer
              value={draft}
              onChange={(value) => {
                setDraft(value);
                if (refusal) setRefusal(null);
              }}
              onSend={send}
              placeholder={`Message ${name}`}
              spoiler={spoiler}
              onSpoiler={setSpoiler}
              refusal={refusal}
              rateLimitedUntil={limitedUntil}
              inputRef={input}
              onArrowUp={focusLast}
              reply={
                replying && {
                  author: replying.author?.username ?? 'someone',
                  text: quoteText(replying),
                }
              }
              onCancelReply={() => {
                setReplying(null);
                input.current?.focus();
              }}
            />
          )
        )}
      </div>
      {showPane && details && (
        <SidePane
          wide={wide}
          toggle={infoToggle}
          onClose={() => (direct && wide ? setPaneClosed(true) : setPane(null))}
        >
          {direct ? (
            <ConversationPane
              roomId={roomId}
              muted={details.muted}
              onMuted={(muted) => {
                room.setDetails({ ...details, muted });
                reloadRooms();
              }}
              conversation={conversation}
              user={other}
              onReport={() => other && setDialog({ kind: 'reportUser', user: other })}
              onBlock={() => other && setDialog({ kind: 'block', user: other })}
              onClose={() => (wide ? setPaneClosed(true) : setPane(null))}
            />
          ) : (
            <InfoPane
              view={pane ?? 'info'}
              onView={setPane}
              room={details}
              me={me}
              members={room.members}
              setMembers={room.setMembers}
              refresh={refresh}
              onRoomChange={(next) => {
                room.setDetails(next);
                reloadRooms();
              }}
              onEnded={(why) => {
                room.setEnded(why);
                reloadRooms();
              }}
            />
          )}
        </SidePane>
      )}
      {dialog?.kind === 'new' && (
        <NewDialog roomId={roomId} direct={direct} onClose={() => setDialog(null)} />
      )}
      {dialog?.kind === 'delete' && (
        <Confirmation
          title="Delete this message?"
          text='Everyone in the room will see "Message deleted".'
          confirmLabel="Delete"
          destructive
          busy={busy}
          onCancel={() => setDialog(null)}
          onConfirm={() => {
            const message = dialog.message;
            void act(
              () => api(`${base}/messages/${encodeURIComponent(message.id)}`, { method: 'DELETE' }),
              () => {
                const next = neighbour(scroller.current, message.id);
                room.change({
                  type: 'chat.message_deleted',
                  data: { room: roomId, id: message.id },
                });
                setDialog(null);
                // The message has no actions any more, so it cannot keep the focus (WSO-033).
                setTimeout(() => (next?.isConnected ? next : input.current)?.focus(), 0);
              },
              "Couldn't delete. Try again.",
            );
          }}
        />
      )}
      {dialog?.kind === 'report' && (
        <ReportDialog
          target={{ kind: 'message', id: dialog.message.id }}
          context={direct ? undefined : `In ${name}`}
          quote={{ text: dialog.message.body ?? '', author: dialog.message.author?.username ?? '' }}
          blockable={dialog.message.author ?? undefined}
          onClose={() => setDialog(null)}
          onBlocked={() => dialog.message.author && onBlocked(dialog.message.author)}
        />
      )}
      {dialog?.kind === 'reportUser' && (
        <ReportDialog
          target={{ kind: 'user', id: dialog.user.id }}
          username={dialog.user.username}
          blockable={dialog.user}
          onClose={() => setDialog(null)}
          onBlocked={() => onBlocked(dialog.user)}
        />
      )}
      {dialog?.kind === 'block' && (
        <BlockDialog
          user={dialog.user}
          onClose={() => setDialog(null)}
          onBlocked={() => onBlocked(dialog.user)}
        />
      )}
      {menuAt && (
        <ContextMenu
          label="Message actions"
          at={menuAt}
          from={menuAt.from}
          entries={menuAt.entries}
          onClose={closeMenu}
        />
      )}
    </div>
  );
}

/**
 * A room this user cannot open: an open public room's link shows its preview to join it
 * (W-CHAT-08, BG-CHAT-09, UI-032); anything else is Not found, never why.
 */
function GoneOrPreview({ roomId, onJoined }: { roomId: string; onJoined: () => void }) {
  const navigate = useNavigate();
  const [preview] = useApiData<PublicRoom>(roomPath(roomId, '/preview'));
  if (preview.status === 'loading') return null;
  if (preview.status === 'failed') return <RoomGone />;
  return (
    <RoomPreview room={preview.data} onClose={() => navigate(paths.chat())} onJoined={onJoined} />
  );
}

/** "today 22:10", "Sat 14 Nov 22:10". */
function createdAt(iso: string): string {
  const day = dayLabel(iso);
  return `${/^(Today|Yesterday)$/.test(day) ? day.toLowerCase() : day} ${clockTime(iso)}`;
}

/** W-NIGHT-02 · "New": a Movie Night or a Film Event, and what each one is (WSO-041). */
function NewDialog({
  roomId,
  direct,
  onClose,
}: {
  roomId: string;
  direct: boolean;
  onClose: () => void;
}) {
  return (
    <Dialog title="New" testId="W-CHAT-07.new-dialog" onClose={onClose}>
      <div className="flex flex-wrap justify-end gap-2 max-tablet:flex-col">
        <ButtonLink to={paths.newNight(roomId)} testId="W-CHAT-07.new-night" onClick={onClose}>
          New Movie Night
        </ButtonLink>
        {!direct && (
          <ButtonLink to={paths.newEvent(roomId)} testId="W-CHAT-07.new-event" onClick={onClose}>
            New Film Event
          </ButtonLink>
        )}
      </div>
      <p className="type-body-m text-text-tertiary">
        {direct
          ? 'Film Events can be created in rooms.'
          : 'Movie Night: everyone watches online. Film Event: a real screening.'}
      </p>
    </Dialog>
  );
}

/** The message after `id` that can take the focus, else the one before it. */
function neighbour(timeline: HTMLElement | null, id: string): HTMLElement | null {
  const items = [...(timeline?.querySelectorAll<HTMLElement>('[data-message]') ?? [])];
  const at = items.findIndex((item) => item.dataset.message === id);
  const focusable = (item: HTMLElement) =>
    item.querySelector<HTMLElement>(':scope > [tabindex="0"]');
  const after = items.slice(at + 1).map(focusable);
  const before = items.slice(0, at).reverse().map(focusable);
  return [...after, ...before].find((item) => item !== null) ?? null;
}

function PhoneBack() {
  return (
    <ButtonLink
      to={paths.chat()}
      variant="ghost"
      size="s"
      icon="arrow_back"
      aria-label="All rooms"
      className="w-11 px-0"
    >
      {null}
    </ButtonLink>
  );
}

/** The right pane: beside the timeline from 1600 px, over it (with a scrim) below. */
const INTERACTIVE = 'a[href], button, input, textarea, select, [tabindex]:not([tabindex="-1"])';

function SidePane({
  wide,
  toggle,
  onClose,
  children,
}: {
  wide: boolean;
  /** The Room info / About button: the focus goes back to it when the pane closes. */
  toggle: RefObject<HTMLButtonElement | null>;
  onClose: () => void;
  children: ReactNode;
}) {
  const pane = useRef<HTMLElement>(null);
  // Over the timeline (below 1600 px) the pane acts as a non-modal dialog (RR-058): the focus
  // moves in when it opens, Esc or a click outside closes it, and the focus goes back to the
  // toggle when it closes (also after ×).
  useEffect(() => {
    if (wide) return;
    const element = pane.current;
    if (element && !element.contains(document.activeElement)) element.focus();
  }, [wide]);
  useEffect(() => {
    const element = pane.current;
    const button = toggle.current;
    return () => {
      const active = document.activeElement;
      if (!active || active === document.body || element?.contains(active)) button?.focus();
    };
  }, [toggle]);
  useEffect(() => {
    if (wide) return;
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape') onClose();
    };
    const onPointer = (event: globalThis.MouseEvent) => {
      const target = event.target as Element | null;
      if (!target || pane.current?.contains(target) || toggle.current?.contains(target)) return;
      // Dialogs, menus and toasts opened from the pane live outside it in the page.
      if (target.closest('[role="dialog"], [role="alertdialog"], [role="menu"], [role="status"]'))
        return;
      // A click on plain timeline keeps the focus off the page, so it goes back to the toggle;
      // a click on a control (a link, the composer) gives that control the focus.
      if (!target.closest(INTERACTIVE)) event.preventDefault();
      onClose();
    };
    window.addEventListener('keydown', onKey);
    document.addEventListener('mousedown', onPointer);
    return () => {
      window.removeEventListener('keydown', onKey);
      document.removeEventListener('mousedown', onPointer);
    };
  }, [wide, onClose, toggle]);
  return (
    <aside
      ref={pane}
      aria-label="Details"
      tabIndex={-1}
      className={cx(
        'outline-none',
        'flex w-80 shrink-0 flex-col overflow-y-auto border-l border-surface-3 bg-surface-1',
        !wide && 'absolute inset-y-0 right-0 z-30 max-w-full shadow-4 max-tablet:w-full',
      )}
    >
      {children}
    </aside>
  );
}
