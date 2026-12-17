import { act, renderHook, waitFor } from '@testing-library/react';
import { describe, expect, test, vi } from 'vitest';
import { DENIZ, userCard } from '../testing.ts';
import { useRelations } from './useRelations.ts';

vi.mock('../../../api/client.ts', () => ({
  api: vi.fn(async () => ({ outcome: 'requested' })),
}));

const deniz = userCard(DENIZ, 'deniz');

describe('useRelations', () => {
  test('a reloaded relation replaces the one changed here (review of #372)', async () => {
    const { result } = renderHook(() => useRelations(() => {}));

    act(() => result.current.send(deniz, null));
    await waitFor(() => expect(result.current.relationOf(deniz, 'none')).toBe('sent'));

    // The live reload brings the server's answer: deniz accepted.
    expect(result.current.relationOf(deniz, 'sent')).toBe('sent');
    expect(result.current.relationOf(deniz, 'matched')).toBe('matched');
  });

  test('a withdrawal shows at once, before the reload answers', async () => {
    const { result } = renderHook(() => useRelations(() => {}));

    act(() => result.current.ask({ kind: 'withdraw', user: deniz }));
    await act(() => result.current.confirm());

    expect(result.current.relationOf(deniz, 'sent')).toBe('none');
    expect(result.current.relationOf(deniz, 'none')).toBe('none');
  });
});
