import { useState } from 'react';
import { Outlet } from 'react-router';
import { type KeptPages, KeptPagesContext } from './kept.ts';
import { useRouteTitle } from './routeTitle.ts';
import { useTopOfNewPage } from './topOfNewPage.ts';

/**
 * The page of the address, full-screen or in the shell. A newly opened one starts at its top;
 * one opened again with Back can show what it kept (`kept.ts`).
 */
export default function Page() {
  const [kept] = useState<KeptPages>(() => new Map());
  useTopOfNewPage();
  useRouteTitle();
  return (
    <KeptPagesContext value={kept}>
      <Outlet />
    </KeptPagesContext>
  );
}
