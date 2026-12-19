import { useOutletContext } from 'react-router';
import type { Me, MyRoom } from './data.ts';

/** What the rooms page hands to the pane on its right (a room, Discover, Pick a room). */
export interface RoomsContext {
  me: Me;
  rooms: MyRoom[] | null;
  reloadRooms: () => void;
  /** The list's unread counter of a room drops to zero (the open room was read). */
  markListRead: (roomId: string) => void;
  phone: boolean;
}

export const useRoomsContext = () => useOutletContext<RoomsContext>();
