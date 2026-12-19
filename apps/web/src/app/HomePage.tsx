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
    <section
      data-testid="W-HOME-01"
      className="flex flex-1 flex-col gap-6 py-4 lg:grid lg:grid-cols-[minmax(0,1fr)_auto] lg:grid-rows-[auto_1fr] lg:gap-x-0 lg:py-0"
    >
      <div className="flex flex-col gap-0.5 lg:pt-7">
        <p className="font-mono text-[11px] font-medium tracking-[.08em] text-tertiary uppercase">
          {shortDate(now)}
        </p>
        <h1
          data-testid="W-HOME-01.greeting"
          className="text-4xl leading-none [overflow-wrap:anywhere] lg:text-[44px]"
        >
          {user ? `${hello}, ${user.username}` : hello}
        </h1>
      </div>
      {/* Under the greeting on phones; from 1024 px the rail, which is not there without tickets. */}
      <TicketCards className="lg:col-start-2 lg:row-span-2 lg:row-start-1 lg:-mr-3 lg:ml-8 lg:w-[320px] lg:border-l lg:border-surface-2 lg:py-6 lg:pl-5" />
      <div className="flex min-w-0 flex-col gap-7 lg:col-start-1 lg:pb-8">
        <ForYouShelf />
        <BecauseYouLikedShelf />
      </div>
    </section>
  );
}
