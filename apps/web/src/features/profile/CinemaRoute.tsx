import { useParams, useSearchParams } from 'react-router';
import { useCurrentUser } from '../../api/session.ts';
import Placeholder from '../../app/Placeholder.tsx';

const TABS: Record<string, string> = {
  diary: 'W-DIARY-03',
  watchlist: 'W-DIARY-04',
  lists: 'W-LISTS-02',
  stats: 'W-STATS-01',
};

/** The cinema and its tabs: my cinema (W-PROFILE-05) or a visited one (W-PROFILE-01). */
export default function CinemaRoute() {
  const { username = '' } = useParams();
  const [search] = useSearchParams();
  const me = useCurrentUser();
  const tab = TABS[search.get('tab') ?? ''];
  const mine = me !== null && me.username.toLowerCase() === username.toLowerCase();
  return <Placeholder id={tab ?? (mine ? 'W-PROFILE-05' : 'W-PROFILE-01')} />;
}
