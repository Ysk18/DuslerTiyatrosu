import { createContext, useContext } from 'react';

/** What the staff frame shares with its pages. */
export interface StaffFrame {
  /** Pending verification applications (admin area), `null` until known. */
  pending: number | null;
  /** More may be pending than `pending` counts (the server's total is unknown). */
  pendingMore: boolean;
  /** Read the pending count again (after an approval or a rejection). */
  reloadPending: () => void;
}

export const StaffContext = createContext<StaffFrame>({
  pending: null,
  pendingMore: false,
  reloadPending: () => {},
});

export const useStaffFrame = () => useContext(StaffContext);
