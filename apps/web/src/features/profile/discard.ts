/**
 * The words of the question a dialog asks before it throws away what the user typed (copy.md):
 * title, consequence, the button that stays and the one that leaves.
 */
export type Discard = { title: string; text: string; keep: string; leave: string };

/** M-DIARY-02 / W-DIARY-02 (copy.md): leaving a review with unsaved text. */
export const DISCARD_REVIEW: Discard = {
  title: 'Discard this review?',
  text: "You'll lose what you wrote.",
  keep: 'Keep writing',
  leave: 'Discard',
};

/** W-DIARY-01, W-DIARY-03 (copy.md): leaving Log or Edit entry with changes. */
export const DISCARD_CHANGES: Discard = {
  title: 'Leave without saving?',
  text: 'Your changes will be lost.',
  keep: 'Keep editing',
  leave: 'Leave',
};
