import { createContext, useContext } from 'react';
import { useLocation } from 'react-router';
import type { Me, MyRoom } from './data.ts';

export type RoomsTab = 'rooms' | 'messages';

/** What the rooms page hands to the pane on its right (a room, Discover, Pick a room). */
export interface RoomsContext {
  me: Me;
  rooms: MyRoom[] | null;
  reloadRooms: () => void;
  /** The list's unread counter of a room drops to zero (the open room was read). */
  markListRead: (roomId: string) => void;
  phone: boolean;
  /** The list's tab, for the pane with nothing chosen. */
  tab: RoomsTab;
}

export const RoomsProvider = createContext<RoomsContext | null>(null);

export function useRoomsContext(): RoomsContext {
  const context = useContext(RoomsProvider);
  if (!context) throw new Error('useRoomsContext outside the rooms page');
  return context;
}

/** What a dialog's address remembers: the room it was opened over (W-CHAT-01, W-CHAT-03). */
export interface OverRoom {
  over?: string;
}

export function useOverRoom(): string | null {
  const state = useLocation().state as OverRoom | null;
  return state?.over ?? null;
}
