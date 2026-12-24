import { createContext, useContext } from 'react';

/** What the staff frame shares with its pages. */
export interface StaffFrame {
  /** Pending verification applications (admin area), `null` until known. */
  pending: number | null;
  /** More may be pending than `pending` counts (the server's total is unknown). */
  pendingMore: boolean;
  /** Read the pending count again (after an approval or a rejection). */
  reloadPending: () => void;
  /** The queue without filters knows the open items itself: it tells the navigation. */
  showOpen: (open: OpenItems) => void;
  /** An item left the queue (-1) or came back (+1). */
  changeOpen: (by: number) => void;
  /** Read the open items again (after a decision that was sent late). */
  reloadOpen: () => void;
}

/** How many queue items are open; `more` when there may be more than `count`. */
export interface OpenItems {
  count: number;
  more: boolean;
}

export const StaffContext = createContext<StaffFrame>({
  pending: null,
  pendingMore: false,
  reloadPending: () => {},
  showOpen: () => {},
  changeOpen: () => {},
  reloadOpen: () => {},
});

export const useStaffFrame = () => useContext(StaffContext);
