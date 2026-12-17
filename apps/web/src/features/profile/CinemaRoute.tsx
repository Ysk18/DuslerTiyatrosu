import { useParams, useSearchParams } from 'react-router';
import CinemaPage from './cinema/CinemaPage.tsx';
import DiaryPage from './diary/DiaryPage.tsx';
import WatchlistPage from './diary/WatchlistPage.tsx';
import ListsPage from './lists/ListsPage.tsx';
import StatsPage from './stats/StatsPage.tsx';

/** The cinema and its pages: the lobby (W-PROFILE-05 / W-PROFILE-01) or one of `?tab=`. */
export default function CinemaRoute() {
  const { username = '' } = useParams();
  const [search] = useSearchParams();
  const key = username.toLowerCase();
  switch (search.get('tab')) {
    case 'diary':
      return <DiaryPage key={key} username={username} />;
    case 'watchlist':
      return <WatchlistPage key={key} username={username} />;
    case 'lists':
      return <ListsPage key={key} username={username} />;
    case 'stats':
      return <StatsPage key={key} username={username} />;
    default:
      return <CinemaPage key={key} username={username} />;
  }
}
