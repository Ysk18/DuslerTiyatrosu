/**
 * The document title (WCAG 2.4.2): the open page's own name, "Privacy · Solaris", prefixed with
 * the unread notifications, "(3) Privacy · Solaris" (UI-109). Pages set their name and the bell
 * its count; neither overwrites the other (RR-026).
 */
const BASE = 'Solaris';
const pages: { title: string }[] = [];
let unread = 0;

function render() {
  const page = pages.at(-1);
  const name = page ? `${page.title} · ${BASE}` : BASE;
  document.title = unread > 0 ? `(${unread}) ${name}` : name;
}

/** Names the page while it is open; call the returned function when it closes. */
export function setPageTitle(title: string): () => void {
  const entry = { title };
  pages.push(entry);
  render();
  return () => {
    const index = pages.indexOf(entry);
    if (index >= 0) pages.splice(index, 1);
    render();
  };
}

/** The unread notifications shown before the page's name (0 hides it). */
export function setUnreadCount(count: number) {
  unread = count;
  render();
}
