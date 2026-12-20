import type { Schemas } from '@solaris/api-types';
import type { MenuEntry } from '../../design/index.ts';

/** A message I wrote that is not stored yet: on its way, or failed (Retry). */
export interface Pending {
  key: string;
  text: string;
  spoiler: { film: number | null } | null;
  spoilerTitle: string | null;
  /** The message this one answers (BG-CHAT-11), or `null`. */
  replyTo: Schemas['MessageView'] | null;
  state: 'sending' | 'failed';
}

/** What a reader may do with a message, in the hover bar and its menu. */
export interface MessageActions {
  copy?: () => void;
  reply?: () => void;
  remove?: () => void;
  mark?: () => void;
  unmark?: () => void;
  report?: () => void;
  block?: () => void;
  blockName?: string;
}

type Add = (
  label: string,
  icon: string,
  testId: string,
  run?: () => void,
  danger?: boolean,
) => void;

function collect(actions: MessageActions, add: Add) {
  add('Copy text', 'content_copy', 'copy', actions.copy);
  add('Reply', 'reply', 'reply', actions.reply);
  add('Mark as spoiler', 'visibility_off', 'mark-spoiler', actions.mark);
  add('Remove spoiler mark', 'visibility', 'unmark-spoiler', actions.unmark);
  add('Delete message', 'delete', 'delete', actions.remove, true);
  add('Report message', 'flag', 'report', actions.report);
  add(`Block ${actions.blockName ?? ''}`.trim(), 'block', 'block', actions.block, true);
}

/**
 * The entries of the message menu (right-click, Shift+F10, the ⋯ More button): the same
 * actions as the bar, with test ids `W-CHAT-07.menu.<action>`.
 */
export function menuEntries(actions: MessageActions): MenuEntry[] {
  const entries: MenuEntry[] = [];
  collect(actions, (label, icon, id, run, danger = false) => {
    if (run)
      entries.push({
        kind: 'button',
        label,
        icon,
        onSelect: run,
        danger,
        testId: `W-CHAT-07.menu.${id}`,
      });
  });
  return entries;
}

/** The hover bar's entries: the same actions, with test ids `W-CHAT-07.<action>`. */
export function barEntries(actions: MessageActions): MenuEntry[] {
  const entries: MenuEntry[] = [];
  collect(actions, (label, icon, id, run, danger = false) => {
    if (run)
      entries.push({
        kind: 'button',
        label,
        icon,
        onSelect: run,
        danger,
        testId: id === 'mark-spoiler' || id === 'unmark-spoiler' ? `W-CHAT-07.${id}` : undefined,
      });
  });
  return entries;
}
