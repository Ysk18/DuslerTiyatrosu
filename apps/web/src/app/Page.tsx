import { Outlet } from 'react-router';
import { useTopOfNewPage } from './topOfNewPage.ts';

/** The page of the address, full-screen or in the shell; a newly opened one starts at its top. */
export default function Page() {
  useTopOfNewPage();
  return <Outlet />;
}
