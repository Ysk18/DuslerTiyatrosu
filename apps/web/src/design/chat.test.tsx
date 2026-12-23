import { fireEvent, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { useRef, useState } from 'react';
import { MemoryRouter } from 'react-router';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { screenIs } from '../test/screen.ts';
import { ChatBubble, Composer, ContextMenu, type MenuEntry } from './index.ts';

const inRouter = (node: React.ReactNode) => render(<MemoryRouter>{node}</MemoryRouter>);

afterEach(() => vi.unstubAllGlobals());

describe('C-CHAT-BUBBLE', () => {
  test('theirs: avatar and name link to the cinema, tick and role, text with its test id and links', () => {
    inRouter(
      <ChatBubble
        kind="theirs"
        author={{ username: 'deniz', verified: true }}
        badge={<span>ROOM MOD</span>}
        text="Trailer: https://example.com/trailer here"
        time={{ label: '22:05', iso: '2026-11-14T22:05:00Z' }}
        partsTestId="M-1"
      />,
    );

    const links = screen.getAllByRole('link', { name: /deniz/ });
    expect(links.map((link) => link.getAttribute('href'))).toContain('/u/deniz');
    expect(screen.getByLabelText('Verified')).toBeInTheDocument();
    expect(screen.getByText('ROOM MOD')).toBeInTheDocument();
    const text = screen.getByTestId('M-1.text');
    const external = within(text).getByRole('link', { name: /example\.com/ });
    expect(external).toHaveAttribute('href', 'https://example.com/trailer');
    expect(external).toHaveAttribute('target', '_blank');
    expect(external).toHaveAttribute('rel', 'noopener noreferrer');
  });

  test('a spoiler is a veil with its test id; the text is not in the page until shown', async () => {
    inRouter(
      <ChatBubble
        kind="theirs"
        author={{ username: 'selin' }}
        text="He never comes back."
        spoiler={{ title: 'Aftersun' }}
        partsTestId="M-2"
      />,
    );

    expect(screen.queryByText('He never comes back.')).not.toBeInTheDocument();
    const veil = screen.getByTestId('M-2.show-spoiler');
    expect(veil).toHaveTextContent('Spoiler: Aftersun');
    await userEvent.click(veil);
    expect(screen.getByTestId('M-2.text')).toHaveTextContent('He never comes back.');
    expect(screen.getByText(/Spoiler ·/)).toHaveTextContent('Aftersun');
    expect(screen.getByTestId('M-2.text').parentElement).toHaveFocus();
  });

  test('a moderator’s mark without a film reads "Marked as spoiler"', () => {
    inRouter(
      <ChatBubble
        kind="theirs"
        text="x"
        spoiler={{ title: null, marked: true }}
        partsTestId="M-3"
      />,
    );
    expect(screen.getByTestId('M-3.show-spoiler')).toHaveTextContent('Marked as spoiler');
  });

  test('deleted: the text is configurable', () => {
    inRouter(<ChatBubble kind="deleted" mine deletedText="You deleted this message" />);
    expect(screen.getByText('You deleted this message')).toBeInTheDocument();
  });

  test('actions: the hover bar has every action and the More button opens the menu', async () => {
    const mark = vi.fn();
    const onMore = vi.fn();
    const actions: MenuEntry[] = [
      { kind: 'button', label: 'Copy text', icon: 'content_copy', onSelect: () => {} },
      {
        kind: 'button',
        label: 'Mark as spoiler',
        icon: 'visibility_off',
        onSelect: mark,
        testId: 'X.mark-spoiler',
      },
    ];
    inRouter(
      <ChatBubble
        kind="theirs"
        author={{ username: 'deniz' }}
        text="hi"
        actions={actions}
        onMore={onMore}
        partsTestId="M-4"
      />,
    );

    await userEvent.click(screen.getByTestId('X.mark-spoiler'));
    expect(mark).toHaveBeenCalled();
    const more = screen.getByTestId('M-4.more');
    expect(more).toHaveAccessibleName('More actions');
    expect(more).toHaveAttribute('aria-haspopup', 'menu');
    // WSO-012: with a mouse it is quiet until the row is hovered or focused.
    expect(more).toHaveClass('text-transparent', 'group-hover:text-text-tertiary');
    await userEvent.click(more);
    expect(onMore).toHaveBeenCalled();
  });

  // RR-005: a touch screen has no hover, so the bar would sit under every message for good.
  test('on a touch screen there is no action bar, only the More button in the bubble row', () => {
    screenIs({ width: 390, touch: true });
    const actions: MenuEntry[] = [
      { kind: 'button', label: 'Copy text', icon: 'content_copy', onSelect: () => {} },
      { kind: 'button', label: 'Report message', icon: 'flag', onSelect: () => {} },
    ];
    inRouter(
      <ChatBubble
        kind="theirs"
        author={{ username: 'deniz' }}
        text="hi"
        actions={actions}
        onMore={() => {}}
        testId="M-5"
      />,
    );

    expect(screen.queryByRole('button', { name: 'Copy text' })).toBeNull();
    expect(screen.queryByRole('button', { name: 'Report message' })).toBeNull();
    const more = screen.getByTestId('M-5.more');
    expect(more).not.toHaveClass('text-transparent');
    expect(more.parentElement).toBe(screen.getByTestId('M-5'));
    expect(screen.getByTestId('M-5')).not.toHaveClass('[@media(hover:none)]:flex-wrap');
  });
});

function ComposerHarness({
  onSend = () => {},
  onArrowUp = () => {},
  refusal = null,
}: {
  onSend?: () => void;
  onArrowUp?: () => void;
  refusal?: string | null;
}) {
  const [value, setValue] = useState('');
  const ref = useRef<HTMLTextAreaElement>(null);
  return (
    <Composer
      value={value}
      onChange={setValue}
      onSend={onSend}
      placeholder="Message Slow Cinema Club"
      fieldTestId="R.composer"
      sendTestId="R.send"
      spoilerTestId="R.spoiler"
      onSpoiler={() => {}}
      inputRef={ref}
      onArrowUp={onArrowUp}
      refusal={refusal}
      hint="Enter sends · Shift+Enter new line"
    />
  );
}

describe('C-COMPOSER', () => {
  test('the field, Send and the spoiler eye carry their own test ids; Enter sends', async () => {
    const onSend = vi.fn();
    render(<ComposerHarness onSend={onSend} />);

    expect(screen.getByTestId('R.spoiler')).toHaveAccessibleName('Mark as spoiler');
    await userEvent.type(screen.getByTestId('R.composer'), 'Hello{Enter}');
    expect(onSend).toHaveBeenCalledTimes(1);
    expect(screen.getByTestId('R.send')).toHaveAccessibleName('Send');
    expect(screen.getByText('Enter sends · Shift+Enter new line')).toBeInTheDocument();
  });

  test('↑ in the empty field asks for the last message; a refusal is an alert', () => {
    const onArrowUp = vi.fn();
    render(<ComposerHarness onArrowUp={onArrowUp} refusal="Links to that site aren't allowed." />);

    fireEvent.keyDown(screen.getByTestId('R.composer'), { key: 'ArrowUp' });
    expect(onArrowUp).toHaveBeenCalled();
    expect(screen.getByRole('alert')).toHaveTextContent("Links to that site aren't allowed.");
  });
});

describe('ContextMenu', () => {
  test('opens at a point, focuses the first entry, runs one and gives the focus back', async () => {
    const copy = vi.fn();
    const onClose = vi.fn();
    const from = document.createElement('button');
    document.body.append(from);
    render(
      <MemoryRouter>
        <ContextMenu
          label="Message actions"
          at={{ x: 40, y: 60 }}
          from={from}
          entries={[
            { kind: 'button', label: 'Copy text', onSelect: copy, testId: 'X.copy' },
            { kind: 'button', label: 'Report message', onSelect: () => {} },
          ]}
          onClose={onClose}
        />
      </MemoryRouter>,
    );

    const menu = screen.getByRole('menu', { name: 'Message actions' });
    expect(menu).toHaveStyle({ left: '40px', top: '60px' });
    expect(screen.getByTestId('X.copy')).toHaveFocus();
    await userEvent.keyboard('{ArrowDown}');
    expect(screen.getByRole('menuitem', { name: 'Report message' })).toHaveFocus();
    await userEvent.click(screen.getByTestId('X.copy'));
    expect(copy).toHaveBeenCalled();
    expect(onClose).toHaveBeenCalled();
    expect(from).toHaveFocus();
    from.remove();
  });

  test('Escape closes it', async () => {
    const onClose = vi.fn();
    render(
      <MemoryRouter>
        <ContextMenu
          label="Message actions"
          at={{ x: 0, y: 0 }}
          entries={[{ kind: 'button', label: 'Copy text', onSelect: () => {} }]}
          onClose={onClose}
        />
      </MemoryRouter>,
    );
    await userEvent.keyboard('{Escape}');
    expect(onClose).toHaveBeenCalled();
  });
});
