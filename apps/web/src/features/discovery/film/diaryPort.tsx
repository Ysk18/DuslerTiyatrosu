import type { ComponentType } from 'react';
import { AddToList, Log } from './DiaryDialogs.tsx';

/** The film a diary dialog acts on. */
export interface DiaryFilm {
  id: number;
  title: string;
  year?: number | null;
  poster_path?: string | null;
}

export interface DiaryDialogProps {
  film: DiaryFilm;
  onClose: () => void;
  /** After a save: the film page reads the film's state again (logged, rating, watchlist). */
  onSaved: () => void;
}

/**
 * The profile area's dialogs the film page and the poster actions open: Log (W-DIARY-01, its
 * "Add a review" opens the review editor W-DIARY-02) and Add to list (W-LISTS-01), from
 * `features/profile`.
 */
export const diaryDialogs: {
  log: ComponentType<DiaryDialogProps> | null;
  addToList: ComponentType<DiaryDialogProps> | null;
} = { log: Log, addToList: AddToList };
