import { screen, within } from '@testing-library/react';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { fakeApi } from '../../../test/api.ts';
import { renderApp } from '../../../test/render.tsx';
import { cinemaRoutes } from '../testData.ts';

afterEach(() => vi.unstubAllGlobals());

// BG-SOC-01 / BG-PROF-02 (UI-158, UI-100): a verified cinema's header names its account type
// next to the tick, and the tick's tooltip says it (W-VERIFIED-04 "profile header").
describe('W-PROFILE-01 a verified cinema', () => {
  test('the header says "· Film club" and the tick names the type', async () => {
    fakeApi(cinemaRoutes('club', {}, { verified: true, account_type: 'film_club' }));
    renderApp('/u/club');

    const name = await screen.findByTestId('W-PROFILE-01.name');
    expect(within(name).getByTestId('W-PROFILE-01.account-type')).toHaveTextContent('· Film club');
    expect(within(name).getByRole('img', { name: 'Verified' })).toHaveAttribute(
      'title',
      'Verified film club. This account was verified by the Solaris team.',
    );
  });

  test('without the type the tick stays, with the general tooltip and no type', async () => {
    fakeApi(cinemaRoutes('club', {}, { verified: true, account_type: null }));
    renderApp('/u/club');

    const name = await screen.findByTestId('W-PROFILE-01.name');
    expect(within(name).queryByTestId('W-PROFILE-01.account-type')).not.toBeInTheDocument();
    expect(within(name).getByRole('img', { name: 'Verified' })).toHaveAttribute(
      'title',
      'Verified account. This account was verified by the Solaris team.',
    );
  });
});
