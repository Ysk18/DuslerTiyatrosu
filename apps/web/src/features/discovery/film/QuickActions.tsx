import { useState } from 'react';
import { useNavigate } from 'react-router';
import { api } from '../../../api/client.ts';
import { paths } from '../../../app/paths.ts';
import { useGuestPrompt } from '../../../auth/useGuestPrompt.tsx';
import { Button, cx, Dialog, Icon, RatingInput, useToast } from '../../../design/index.ts';
import { failureText } from '../data.ts';
import { type DiaryFilm, diaryDialogs } from './diaryPort.tsx';

const ACTION =
  'grid size-11 place-items-center rounded-full bg-surface-0/80 text-text-primary shadow-1 backdrop-blur-sm hover:bg-surface-3 focus-visible:bg-surface-3';

/**
 * The poster's hover and focus actions (W-SEARCH-02 "poster hover"): Log, Watchlist and Rate,
 * 44 px each with a tooltip. A guest's press opens the log-in prompt. Watchlist adds (the list
 * does not know the viewer's watchlist; adding twice is harmless).
 */
export function QuickActions({ film, member }: { film: DiaryFilm; member: string | null }) {
  const navigate = useNavigate();
  const toast = useToast();
  const [prompt, askToLogIn] = useGuestPrompt();
  const [rating, setRating] = useState(false);
  const [logging, setLogging] = useState(false);
  const [busy, setBusy] = useState(false);

  function log() {
    if (!member) return askToLogIn('log', 'add_circle');
    if (diaryDialogs.log) setLogging(true);
    else navigate(paths.diary(member));
  }

  async function watchlist() {
    if (!member) return askToLogIn('save films', 'bookmark');
    if (busy) return;
    setBusy(true);
    try {
      await api(`/api/watchlist/${film.id}`, { method: 'PUT' });
      toast.show({ message: 'Added to your watchlist.', tone: 'success' });
    } catch (error) {
      toast.show({
        message: failureText(error, "Couldn't change your watchlist. Try again."),
        tone: 'error',
      });
    } finally {
      setBusy(false);
    }
  }

  const LogDialog = logging ? diaryDialogs.log : null;
  return (
    <>
      <button
        type="button"
        aria-label={`Log ${film.title}`}
        title="Log"
        onClick={log}
        className={cx(ACTION, 'bg-accent-fill text-accent-on-fill hover:bg-accent-fill/88')}
      >
        <Icon name="add_circle" size={22} />
      </button>
      <button
        type="button"
        aria-label={`Add ${film.title} to watchlist`}
        title="Watchlist"
        aria-busy={busy || undefined}
        onClick={() => void watchlist()}
        className={ACTION}
      >
        <Icon name="bookmark" size={22} />
      </button>
      <button
        type="button"
        aria-label={`Rate ${film.title}`}
        title="Rate"
        onClick={() => (member ? setRating(true) : askToLogIn('rate', 'star'))}
        className={ACTION}
      >
        <Icon name="star" size={22} />
      </button>
      {prompt}
      {rating && member && <RateDialog film={film} onClose={() => setRating(false)} />}
      {LogDialog && (
        <LogDialog
          film={film}
          onClose={() => setLogging(false)}
          onSaved={() => setLogging(false)}
        />
      )}
    </>
  );
}

/** Rate from a poster: the stars in a small dialog; a choice saves at once. */
function RateDialog({ film, onClose }: { film: DiaryFilm; onClose: () => void }) {
  const toast = useToast();
  const [value, setValue] = useState<number | null>(null);
  const [saving, setSaving] = useState(false);

  async function save(stars: number | null) {
    if (stars === null || saving) return;
    setValue(stars);
    setSaving(true);
    try {
      await api(`/api/ratings/${film.id}`, { method: 'PUT', body: { stars } });
      toast.show({ message: 'Rating saved.', tone: 'success' });
      onClose();
    } catch (error) {
      toast.show({
        message: failureText(error, "Couldn't save your rating. Try again."),
        tone: 'error',
      });
      setSaving(false);
    }
  }

  return (
    <Dialog
      title={`Rate ${film.title}`}
      onClose={onClose}
      actions={
        <Button variant="ghost" onClick={onClose}>
          Cancel
        </Button>
      }
    >
      <div className="flex justify-center py-2">
        <RatingInput
          value={value}
          onChange={(stars) => void save(stars)}
          size="large"
          label="Your rating"
          disabled={saving}
        />
      </div>
    </Dialog>
  );
}
