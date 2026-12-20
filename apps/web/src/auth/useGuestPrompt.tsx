import { type ReactNode, useState } from 'react';
import { GuestPrompt } from './GuestPrompt.tsx';

/**
 * `const [prompt, askToLogIn] = useGuestPrompt()`: render `prompt`, call `askToLogIn('rate
 * films')` where a guest pressed something that needs an account.
 */
export function useGuestPrompt(): [
  prompt: ReactNode,
  ask: (action: string, icon?: string) => void,
] {
  const [asked, setAsked] = useState<{ action: string; icon?: string } | null>(null);
  const prompt = asked ? (
    <GuestPrompt action={asked.action} icon={asked.icon} onClose={() => setAsked(null)} />
  ) : null;
  return [prompt, (action, icon) => setAsked({ action, icon })];
}
