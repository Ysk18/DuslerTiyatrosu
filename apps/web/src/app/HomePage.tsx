import { useCurrentUser } from '../api/session.ts';
import BecauseYouLikedShelf from '../features/recommender/BecauseYouLikedShelf.tsx';
import ForYouShelf from '../features/recommender/ForYouShelf.tsx';
import TicketCards from '../features/screenings/TicketCards.tsx';

function greeting(hour: number): string {
  if (hour >= 5 && hour < 12) return 'Good morning';
  if (hour >= 12 && hour < 18) return 'Good afternoon';
  return 'Good evening';
}

/** "Tue 15 Dec", the same in every browser language. */
function shortDate(date: Date): string {
  const part = (options: Intl.DateTimeFormatOptions) => date.toLocaleDateString('en-GB', options);
  return `${part({ weekday: 'short' })} ${date.getDate()} ${part({ month: 'short' })}`;
}

/**
 * The lobby of Solaris (W-HOME-01): the date and a greeting, the signed-in user's tickets for
 * upcoming Film Events, and their For you and "People who liked X also liked" shelves.
 */
export default function HomePage() {
  const user = useCurrentUser();
  const now = new Date();
  const hello = greeting(now.getHours());

  return (
    <section data-testid="W-HOME-01" className="flex flex-col gap-10 py-8 md:py-10">
      <div className="flex flex-col gap-1">
        <p className="font-mono text-xs tracking-wider text-neutral-400 uppercase">
          {shortDate(now)}
        </p>
        <h1
          data-testid="W-HOME-01.greeting"
          className="text-4xl font-extrabold tracking-tight break-words uppercase md:text-5xl"
        >
          {user ? `${hello}, ${user.username}` : hello}
        </h1>
      </div>
      <TicketCards />
      <ForYouShelf />
      <BecauseYouLikedShelf />
    </section>
  );
}
