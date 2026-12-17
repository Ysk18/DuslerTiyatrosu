import { type FormEvent, type Ref, useState } from 'react';
import { useNavigate } from 'react-router';
import { paths } from '../../app/paths.ts';
import { Icon } from '../../design/index.ts';

/**
 * The search field of the shell's top bar (C-WEB-SHELL, W-SEARCH-01). The shell gives it the
 * `/` shortcut through `inputRef`. For now Enter opens the results page; the discovery area
 * adds the dropdown of W-SEARCH-01 here.
 */
export default function TopBarSearch({ inputRef }: { inputRef?: Ref<HTMLInputElement> }) {
  const navigate = useNavigate();
  const [query, setQuery] = useState('');

  function submit(event: FormEvent) {
    event.preventDefault();
    const words = query.trim();
    navigate(
      words
        ? { pathname: paths.search(), search: `?${new URLSearchParams({ q: words })}` }
        : paths.search(),
    );
  }

  return (
    <form
      role="search"
      onSubmit={submit}
      className="relative flex w-full max-w-140 min-w-0 items-center"
    >
      <Icon
        name="search"
        size={20}
        className="pointer-events-none absolute left-3.5 text-text-secondary"
      />
      <input
        ref={inputRef}
        type="search"
        aria-label="Search films and people"
        data-testid="W-SEARCH-01.field"
        placeholder="Search films and people"
        autoComplete="off"
        value={query}
        onChange={(event) => setQuery(event.target.value)}
        className="h-11 w-full min-w-0 rounded-m border border-outline-subtle bg-surface-1 pr-11 pl-11 type-body-m text-text-primary placeholder:text-text-tertiary focus:border-accent-text focus:outline-none [&::-webkit-search-cancel-button]:hidden"
      />
      <kbd
        aria-hidden="true"
        className="pointer-events-none absolute right-3 grid h-5.5 min-w-5.5 place-items-center rounded-[5px] border border-outline-subtle px-1.5 font-mono text-[length:var(--text-mono-s)] leading-none font-semibold text-text-tertiary"
      >
        /
      </kbd>
    </form>
  );
}
