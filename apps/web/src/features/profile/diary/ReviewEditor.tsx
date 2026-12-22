import { useEffect, useState } from 'react';
import { api } from '../../../api/client.ts';
import { ApiError } from '../../../api/errors.ts';
import { getSession, onSessionChange, useCurrentUser } from '../../../api/session.ts';
import {
  Button,
  Confirmation,
  Dialog,
  Icon,
  RatingStars,
  TextField,
  useToast,
} from '../../../design/index.ts';
import { endpoints, type FilmCard, rateLimitUntil, today, watchDate } from '../data.ts';
import { Thumb } from '../parts.tsx';
import { Switch } from './fields.tsx';

const ID = 'W-DIARY-02';
/** The server's limit (`MAX_REVIEW_CHARS`); the counter shows from 4,500. */
export const REVIEW_LIMIT = 5000;

export interface ReviewTarget {
  entryId: string;
  film: FilmCard;
  watched_on: string;
  rating: number | null;
  review: { text: string; spoiler: boolean } | null;
}

const DRAFT_PREFIX = 'solaris.review-draft.';
/** `solaris.review-draft.<owner's user id>.<entry>`: a draft belongs to the account that wrote it. */
const draftKey = (owner: string, entry: string) => `${DRAFT_PREFIX}${owner}.${entry}`;
const currentOwner = () => {
  const session = getSession();
  return session.status === 'authenticated' ? (session.user?.id ?? null) : null;
};

// Drafts belong to the account that wrote them, so their text does not stay on a shared computer
// for the next user (#405, SEC-WEB-11). Leaving the account (logout here or in another tab,
// suspension) forgets every draft; signing in as an account (also a hand-off over another
// session, or after a guest page load) forgets the drafts of every other account and drafts
// without an owner. A refreshed session of the same account and a guest page load keep them.
let signedIn = getSession().status === 'authenticated';
onSessionChange(() => {
  const now = getSession().status === 'authenticated';
  const owner = currentOwner();
  if (signedIn && !now) forgetDrafts(() => true);
  else if (owner) forgetDrafts((draftOwner) => draftOwner !== owner);
  signedIn = now;
});

function forgetDrafts(forget: (owner: string | null) => boolean) {
  try {
    const keys = Array.from({ length: localStorage.length }, (_, i) => localStorage.key(i));
    for (const key of keys) {
      if (!key?.startsWith(DRAFT_PREFIX)) continue;
      const rest = key.slice(DRAFT_PREFIX.length);
      const dot = rest.indexOf('.');
      if (forget(dot > 0 ? rest.slice(0, dot) : null)) localStorage.removeItem(key);
    }
  } catch {
    // Storage blocked: there is nothing stored to forget.
  }
}

function readDraft(entry: string): { text: string; spoiler: boolean; at: string } | null {
  const owner = currentOwner();
  if (!owner) return null;
  try {
    const raw = window.localStorage.getItem(draftKey(owner, entry));
    return raw ? (JSON.parse(raw) as { text: string; spoiler: boolean; at: string }) : null;
  } catch {
    return null;
  }
}

/**
 * W-DIARY-02 · the review of one diary entry: the text (up to 5,000 characters), "Contains
 * spoilers" (readers see it veiled until they show it, FR-08.3), Save, and Delete for a review
 * that exists. The draft is kept in this browser while typing and restored if the tab closed.
 * A refusal of the content filter keeps the text and says why.
 */
export default function ReviewEditor({
  target,
  onClose,
  onSaved,
}: {
  target: ReviewTarget;
  onClose: () => void;
  onSaved: (review: { text: string; spoiler: boolean } | null) => void;
}) {
  const toast = useToast();
  const owner = useCurrentUser()?.id ?? null;
  const key = owner ? draftKey(owner, target.entryId) : null;
  const forgetDraft = () => {
    if (key) window.localStorage.removeItem(key);
  };
  const [draft] = useState(() => readDraft(target.entryId));
  const [text, setText] = useState(draft?.text ?? target.review?.text ?? '');
  const [spoiler, setSpoiler] = useState(draft?.spoiler ?? target.review?.spoiler ?? false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [limited, setLimited] = useState<number | null>(null);
  const [savedAt, setSavedAt] = useState<string | null>(draft?.at ?? null);
  const [confirm, setConfirm] = useState<'discard' | 'delete' | null>(null);
  const dirty =
    text !== (target.review?.text ?? '') || spoiler !== (target.review?.spoiler ?? false);

  useEffect(() => {
    if (!key) return;
    if (!dirty) {
      window.localStorage.removeItem(key);
      return;
    }
    const timer = setTimeout(() => {
      const at = new Date().toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' });
      try {
        window.localStorage.setItem(key, JSON.stringify({ text, spoiler, at }));
        setSavedAt(at);
      } catch {
        // No storage: the draft only lives in this dialog.
      }
    }, 400);
    return () => clearTimeout(timer);
  }, [dirty, text, spoiler, key]);

  async function save() {
    const trimmed = text.trim();
    if (!trimmed) {
      setError('Write the review first.');
      return;
    }
    setSaving(true);
    setError(null);
    try {
      await api(endpoints.review(target.entryId), { method: 'PUT', body: { text, spoiler } });
      forgetDraft();
      onSaved({ text, spoiler });
      toast.show({ message: 'Review saved', tone: 'success' });
    } catch (failure) {
      setLimited(rateLimitUntil(failure));
      if (failure instanceof ApiError && failure.code === 'validation') {
        const reason = failure.message.replace(/\.$/, '');
        setError(
          `This review can’t be saved yet: ${reason.charAt(0).toLowerCase()}${reason.slice(1)}. Your text is still here.`,
        );
      } else {
        setError('Couldn’t save. Your review is still here.');
      }
    } finally {
      setSaving(false);
    }
  }

  async function remove() {
    setSaving(true);
    try {
      await api(endpoints.review(target.entryId), { method: 'DELETE' });
      forgetDraft();
      onSaved(null);
      toast.show({ message: 'Review deleted. Your rating stays.', tone: 'success' });
    } catch {
      setConfirm(null);
      setError('Couldn’t delete the review. Try again.');
    } finally {
      setSaving(false);
    }
  }

  const close = () => (dirty ? setConfirm('discard') : onClose());
  const watched =
    target.watched_on === today() ? 'Watched today' : `Watched ${watchDate(target.watched_on)}`;

  return (
    <>
      <Dialog
        title="Your review"
        size="l"
        testId={ID}
        onClose={close}
        showClose={false}
        actions={
          <>
            <span className="mr-auto flex items-center gap-1.5 type-body-m text-text-tertiary">
              {savedAt && dirty && (
                <>
                  <Icon name="cloud_done" size={16} /> Draft kept on this device · {savedAt}
                </>
              )}
            </span>
            {target.review && (
              <Button
                variant="destructive"
                testId={`${ID}.delete`}
                onClick={() => setConfirm('delete')}
              >
                Delete
              </Button>
            )}
            <Button variant="secondary" onClick={close}>
              Cancel
            </Button>
            <Button
              variant="primary"
              testId={`${ID}.save`}
              loading={saving}
              loadingLabel="Saving"
              rateLimitedUntil={limited}
              onClick={() => void save()}
            >
              Save review
            </Button>
          </>
        }
      >
        <Button
          variant="ghost"
          size="s"
          icon="close"
          label="Close"
          testId={`${ID}.close`}
          onClick={close}
          className="absolute top-3 right-3"
        />
        <div className="flex flex-col gap-5 tablet:flex-row">
          <aside className="flex shrink-0 gap-3 tablet:w-44 tablet:flex-col">
            <Thumb film={target.film} className="w-16 tablet:w-full" />
            <div className="flex min-w-0 flex-col gap-1">
              <span className="type-display-s text-text-primary uppercase [overflow-wrap:anywhere]">
                {target.film.title}
              </span>
              <span className="flex flex-wrap items-center gap-1 type-body-m text-text-secondary">
                {watched}
                {target.rating !== null && <RatingStars value={target.rating} size={14} />}
              </span>
              <span className="type-body-m text-text-tertiary">
                The review belongs to this diary entry.
              </span>
            </div>
          </aside>
          <div className="flex min-w-0 flex-1 flex-col gap-3">
            <TextField
              label="Review"
              hideLabel
              multiline
              rows={8}
              value={text}
              onChange={(value) => {
                setText(value);
                setError(null);
              }}
              placeholder={`What stayed with you about ${target.film.title}?`}
              counterLimit={REVIEW_LIMIT}
              testId={`${ID}.text`}
            />
            <Switch
              label="Contains spoilers"
              hint="Readers see it blurred until they tap to show it."
              icon="visibility_off"
              tone="spoiler"
              checked={spoiler}
              onChange={setSpoiler}
              testId={`${ID}.spoiler`}
            />
            {error && (
              <p role="alert" className="flex items-start gap-2 type-body-m text-danger-text">
                <Icon name="error" size={18} className="mt-0.5 shrink-0" />
                {error}
              </p>
            )}
          </div>
        </div>
      </Dialog>
      {confirm === 'discard' && (
        <Confirmation
          title="Discard this review?"
          text="Your changes to the review will be lost."
          cancelLabel="Keep writing"
          confirmLabel="Discard"
          destructive
          onCancel={() => setConfirm(null)}
          onConfirm={() => {
            forgetDraft();
            onClose();
          }}
        />
      )}
      {confirm === 'delete' && (
        <Confirmation
          title="Delete this review?"
          text="The review is removed from your diary and the film page. Your rating stays."
          confirmLabel="Delete review"
          destructive
          busy={saving}
          testId={`${ID}.delete-dialog`}
          cancelTestId={`${ID}.delete-dialog.cancel`}
          confirm={{ testId: `${ID}.delete-dialog.confirm` }}
          onCancel={() => setConfirm(null)}
          onConfirm={() => void remove()}
        />
      )}
    </>
  );
}
