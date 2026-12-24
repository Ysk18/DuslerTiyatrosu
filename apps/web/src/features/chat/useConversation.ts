import type { Schemas } from '@solaris/api-types';
import { type ChatUser, shortDate, useApiData } from './data.ts';

type Twin = Schemas['TwinDetail'];
type Matches = Schemas['MatchList'];

export interface ConversationInfo {
  twin: Twin | null;
  matchedAt: string | null;
  /** "87% match · Matched 3 Nov" (each part only when known). */
  subtitle: string;
}

/**
 * What the conversation header and its cinema pane say about the other person: the match
 * score and shared favorites (`GET /api/matches/twins/{id}`, Not found once no longer twins)
 * and when we matched (`GET /api/matches`).
 */
export function useConversation(other: ChatUser | null): ConversationInfo {
  const [twin] = useApiData<Twin>(
    other ? `/api/matches/twins/${encodeURIComponent(other.id)}` : null,
  );
  const [matches] = useApiData<Matches>(other ? '/api/matches' : null);
  const data = twin.status === 'ready' ? twin.data : null;
  const matchedAt =
    matches.status === 'ready'
      ? (matches.data.matches.find((match) => match.user.id === other?.id)?.matched_at ?? null)
      : null;
  const parts = [
    data ? `${data.match_percent}% match` : null,
    matchedAt ? `Matched ${shortDate(matchedAt)}` : null,
  ].filter(Boolean);
  return { twin: data, matchedAt, subtitle: parts.join(' · ') };
}
