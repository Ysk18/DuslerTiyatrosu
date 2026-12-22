import { useState } from 'react';
import { SafetyMenu as SafetyMenuButton } from '../design/index.ts';
import BlockDialog from './BlockDialog.tsx';
import ReportDialog, { type ReportDialogProps } from './ReportDialog.tsx';

/** One of the page's own entries, before Report and Block ("Share cinema"). */
export interface SafetyMenuItem {
  /** The last part of the entry's test id: `<id>.<name>`. */
  name: string;
  label: string;
  /** A Material Symbols name (`share`, `link`). */
  icon: string;
  onSelect: () => void;
}

/**
 * C-SAFETY-MENU · the ⋯ menu where Report and Block live on the web (FR-02.11; design
 * W-PROFILE-01.profile-menu, the web twin of the app's `SafetyMenuButton`): the page's own
 * [items] first, then "Report …" (W-SAFETY-03), then "Block @name" (W-SAFETY-02) in the danger
 * colour when `blockable` is given. Show it only to a signed-in user and never on their own
 * content. `onBlocked(username)` runs once the user is blocked, here or through "Also block"
 * after a report: show `blockedToast(username)` and leave or reload, since their content is now
 * hidden.
 *
 * Test ids: the button is `id` (`W-PROFILE-01.more`), the entries `<id>.<name>`, `<id>.report`
 * and `<id>.block`.
 */
export default function SafetyMenu({
  id,
  report,
  reportLabel,
  blockable,
  items = [],
  onBlocked,
}: {
  id: string;
  /** What "Report …" opens: the report dialog's target, title and context. */
  report: Pick<ReportDialogProps, 'target' | 'username' | 'context' | 'quote'>;
  /** The entry's text, the report dialog's title ("Report @deniz"). */
  reportLabel: string;
  /** The author: offers "Block @name" here and "Also block" after a report. */
  blockable?: { id: string; username: string };
  items?: SafetyMenuItem[];
  onBlocked: (username: string) => void;
}) {
  const [dialog, setDialog] = useState<'report' | 'block' | null>(null);

  function blocked(username: string) {
    setDialog(null);
    onBlocked(username);
  }

  return (
    <>
      <SafetyMenuButton
        id={id}
        entries={[
          ...items,
          { name: 'report', label: reportLabel, icon: 'flag', onSelect: () => setDialog('report') },
          ...(blockable
            ? [
                {
                  name: 'block',
                  label: `Block @${blockable.username}`,
                  icon: 'block',
                  danger: true,
                  onSelect: () => setDialog('block'),
                },
              ]
            : []),
        ]}
      />
      {dialog === 'report' && (
        <ReportDialog
          {...report}
          blockable={blockable}
          onClose={() => setDialog(null)}
          onBlocked={blocked}
        />
      )}
      {dialog === 'block' && blockable && (
        <BlockDialog user={blockable} onClose={() => setDialog(null)} onBlocked={blocked} />
      )}
    </>
  );
}
