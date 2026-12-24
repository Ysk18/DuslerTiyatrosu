/**
 * The document title (WCAG 2.4.2): the open page's own name, "Privacy · Solaris", prefixed with
 * the unread notifications, "(3) Privacy · Solaris" (UI-109). Pages set their name and the bell
 * its count; neither overwrites the other (RR-026). The name is, in this order: what the page set
 * with `setPageTitle`, the `<title>` it draws, its route's (`routeTitle.ts`, WID-015).
 */
const BASE = 'Solaris';
const pages: { title: string }[] = [];
let route: string | null = null;
let unread = 0;

/** The `<title>` of `index.html`. React puts a page's own `<title>` before it. */
const own = document.head.querySelector('title') ?? document.createElement('title');
document.head.append(own);

function render() {
  const drawn = document.head.querySelector('title');
  const page = drawn && drawn !== own ? nameIn(drawn.textContent) : null;
  const name = pages.at(-1)?.title ?? page ?? route;
  const title = name ? `${name} · ${BASE}` : BASE;
  own.textContent = unread > 0 ? `(${unread}) ${title}` : title;
  if (drawn && drawn !== own) drawn.textContent = own.textContent;
}

/** "Inception" of "(3) Inception · Solaris". */
function nameIn(title: string): string {
  return title.replace(/^\(\d+\) /, '').replace(new RegExp(` · ${BASE}$`), '');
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

/** The name of the open route, for a page that does not name itself. */
export function setRouteTitle(title: string | null) {
  route = title;
  render();
}

/** The unread notifications shown before the page's name (0 hides it). */
export function setUnreadCount(count: number) {
  unread = count;
  render();
}
