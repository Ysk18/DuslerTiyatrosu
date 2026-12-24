import { useRef, useState } from 'react';
import { api } from '../../../api/client.ts';
import { Button, Confirmation, Dialog } from '../../../design/index.ts';
import { type DiaryEntry, endpoints, failureText, rateLimitUntil } from '../data.ts';
import { Thumb } from '../parts.tsx';
import { Stars, Switch, WatchedDate } from './fields.tsx';

const ID = 'W-DIARY-03.edit-dialog';

/**
 * Edit one diary entry (W-DIARY-03 · Edit): its watch date, the rating it had that time and
 * Rewatch. The review has its own editor.
 */
export default function EditEntryDialog({
  entry,
  onClose,
  onSaved,
}: {
  entry: DiaryEntry;
  onClose: () => void;
  onSaved: (entry: DiaryEntry) => void;
}) {
  const [date, setDate] = useState(entry.watched_on);
  const [rating, setRating] = useState<number | null>(entry.rating ?? null);
  const [rewatch, setRewatch] = useState(entry.rewatch);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [limited, setLimited] = useState<number | null>(null);
  const [leaving, setLeaving] = useState(false);
  const dateInput = useRef<HTMLInputElement>(null);
  const dirty =
    date !== entry.watched_on || rating !== (entry.rating ?? null) || rewatch !== entry.rewatch;

  async function save() {
    // The typed date cannot be read: its field says so (WPR-001).
    if (!date) {
      dateInput.current?.focus();
      return;
    }
    setSaving(true);
    setError(null);
    try {
      await api(endpoints.entry(entry.id), {
        method: 'PUT',
        body: { watched_on: date, rating, rewatch },
      });
      onSaved({ ...entry, watched_on: date, rating, rewatch });
    } catch (failure) {
      setLimited(rateLimitUntil(failure));
      setError(failureText(failure, 'Couldn’t save. Your changes are still here.'));
    } finally {
      setSaving(false);
    }
  }

  const close = () => (dirty && !saving ? setLeaving(true) : onClose());

  return (
    <>
      <Dialog
        title="Edit entry"
        testId={ID}
        onClose={close}
        showClose={false}
        actions={
          <>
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
              Save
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
        <div className="flex items-center gap-3">
          <Thumb film={entry.film} className="w-12" />
          <span className="type-title-l [overflow-wrap:anywhere]">{entry.film.title}</span>
        </div>
        <WatchedDate value={date} onChange={setDate} testId={`${ID}.date`} inputRef={dateInput} />
        <Stars value={rating} onChange={setRating} testId={`${ID}.rating`} />
        <Switch
          label="Rewatch"
          icon="replay"
          checked={rewatch}
          onChange={setRewatch}
          testId={`${ID}.rewatch`}
        />
        {error && (
          <p role="alert" className="type-body-m text-danger-text">
            {error}
          </p>
        )}
      </Dialog>
      {leaving && (
        <Confirmation
          title="Leave without saving?"
          text="Your changes will be lost."
          cancelLabel="Keep editing"
          confirmLabel="Leave"
          destructive
          onCancel={() => setLeaving(false)}
          onConfirm={onClose}
        />
      )}
    </>
  );
}
