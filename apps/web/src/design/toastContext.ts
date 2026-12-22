import { createContext, useContext, useEffect } from 'react';
import type { ToastAction, ToastTone } from './Toast.tsx';

/** A toast shown through `useToast().show(...)`. */
export interface ShownToast {
  message: string;
  tone?: ToastTone;
  action?: ToastAction;
  testId?: string;
}

export const ToastContext = createContext<{ show: (toast: ShownToast) => void } | null>(null);

/** `useToast().show({ message, tone, action, testId })`. Without a provider it does nothing. */
export function useToast(): { show: (toast: ShownToast) => void } {
  return useContext(ToastContext) ?? NO_TOASTS;
}

const NO_TOASTS = { show: () => {} };

/**
 * Lifts every toast by `--toast-lift` while the calling page is shown: the rooms page keeps
 * toasts above its composer (RR-059). One page at a time uses it.
 */
export function useToastLift(on: boolean, lift = '5.5rem') {
  useEffect(() => {
    if (!on) return;
    const root = document.documentElement.style;
    root.setProperty('--toast-lift', lift);
    return () => {
      root.removeProperty('--toast-lift');
    };
  }, [on, lift]);
}
