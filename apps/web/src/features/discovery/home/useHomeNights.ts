import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { api } from '../../../api/client.ts';

type Night = Schemas['MovieNight'];
type Room = Schemas['MyRoomView'];
type NightPage = Schemas['MovieNightPage'];

/** Rooms read for their nights while "my nights" answers nothing (see below). */
export const ROOMS_READ = 10;
const SHOWN = 3;
const OPEN: Night['state'][] = ['live', 'voting', 'awaiting_pick', 'scheduled'];

export type HomeNights =
  { status: 'loading' } | { status: 'ok'; nights: { night: Night; room: string }[] };

/**
 * My open Movie Nights for Home: the nights I take part in that are live, voting, waiting for a
 * pick or scheduled; live first, then by the next moment that matters. One read across my rooms
 * (`GET /api/movie-nights/mine`, BG-SCR-01, in that order); room names come from `rooms`. An
 * empty or failed answer (also the contract's placeholder) falls back to my first rooms' nights.
 */
export function useHomeNights(rooms: Room[] | null): HomeNights {
  const ids = rooms ? rooms.slice(0, ROOMS_READ).map((room) => room.id) : null;
  const key = ids ? ids.join(',') : null;
  const [result, setResult] = useState<{
    key: string;
    nights: { night: Night; room: string }[];
  } | null>(null);

  useEffect(() => {
    if (key === null || !rooms) return;
    const controller = new AbortController();
    const { signal } = controller;
    const names = new Map(rooms.map((room) => [room.id, roomName(room)]));
    const roomIds = key.split(',').filter(Boolean);
    const named = (nights: Night[]) =>
      nights.slice(0, SHOWN).map((night) => ({ night, room: names.get(night.room) ?? 'Room' }));

    async function read(): Promise<Night[]> {
      const mine = await api<NightPage>('/api/movie-nights/mine', { signal }).catch(() => null);
      const open = (mine?.items ?? []).filter((night) => OPEN.includes(night.state));
      if (open.length > 0) return open;
      const pages = await Promise.all(
        roomIds.map((id) =>
          api<NightPage>(`/api/rooms/${encodeURIComponent(id)}/movie-nights`, { signal }).catch(
            () => null,
          ),
        ),
      );
      return pages
        .flatMap((page) => page?.items ?? [])
        .filter((night) => night.me.participant && OPEN.includes(night.state))
        .sort((a, b) => rank(a) - rank(b));
    }

    void read().then((nights) => {
      if (!signal.aborted) setResult({ key, nights: named(nights) });
    });
    return () => controller.abort();
    // `rooms` is read through `key`.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key]);

  if (key === null || result?.key !== key) return { status: 'loading' };
  return { status: 'ok', nights: result.nights };
}

function roomName(room: Room): string {
  return room.name ?? (room.other ? `@${room.other.username}` : 'Room');
}

/** Live first, then voting by its deadline, then the rest by their start. */
function rank(night: Night): number {
  const order = { live: 0, voting: 1, awaiting_pick: 2, scheduled: 3, ended: 4, cancelled: 5 }[
    night.state
  ];
  const moment = Date.parse(night.state === 'voting' ? night.voting_deadline : night.starts_at);
  return order * 1e13 + (Number.isNaN(moment) ? 0 : moment);
}
