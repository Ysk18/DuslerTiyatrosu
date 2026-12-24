import { Icon } from './Icon.tsx';
import { Menu } from './Menu.tsx';

export interface SafetyMenuEntry {
  /** The last part of the entry's test id: `<id>.<name>`. */
  name: string;
  label: string;
  icon: string;
  danger?: boolean;
  onSelect: () => void;
}

/**
 * C-SAFETY-MENU (look only): the ⋯ button "More options" and its menu, the page's own entries
 * first, then Report, then Block in the danger colour. `src/safety/SafetyMenu.tsx` builds the
 * entries and opens the report and block dialogs; pages use that one.
 */
export function SafetyMenu({ id, entries }: { id: string; entries: SafetyMenuEntry[] }) {
  return (
    <Menu
      testId={id}
      label="More options"
      button={<Icon name="more_horiz" size={24} />}
      buttonClassName="grid size-11 place-items-center rounded-full bg-surface-2 text-text-primary hover:bg-surface-3 aria-expanded:bg-surface-3"
      entries={entries.map((entry) => ({
        kind: 'button',
        label: entry.label,
        icon: entry.icon,
        danger: entry.danger,
        testId: `${id}.${entry.name}`,
        onSelect: entry.onSelect,
      }))}
    />
  );
}
