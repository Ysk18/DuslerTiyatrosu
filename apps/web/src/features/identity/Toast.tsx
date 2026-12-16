import { useEffect } from 'react';

/** C-TOAST: a short result, announced politely, gone after 6 seconds. */
export default function Toast({
  testId,
  message,
  onDone,
}: {
  testId: string;
  message: string;
  onDone: () => void;
}) {
  useEffect(() => {
    const timer = setTimeout(onDone, 6000);
    return () => clearTimeout(timer);
  }, [message, onDone]);

  return (
    <p
      role="status"
      data-testid={testId}
      className="fixed bottom-6 left-1/2 max-lg:bottom-[calc(88px+env(safe-area-inset-bottom))] z-50 -translate-x-1/2 rounded-xl bg-neutral-800 px-4 py-3 text-sm shadow-xl ring-1 ring-neutral-700"
    >
      {message}
    </p>
  );
}
