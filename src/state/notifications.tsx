import { createContext, use, useCallback, useEffect, useState, type ReactNode } from "react";

const NotifyContext = createContext<(message: string) => void>(() => {});

/** Shows a short message at the bottom of the window. */
export const useNotify = () => use(NotifyContext);

export const errorText = (error: unknown) =>
  error instanceof Error ? error.message : String(error);

export function NotificationsProvider({ children }: { children: ReactNode }) {
  const [notice, setNotice] = useState<{ text: string } | null>(null);
  const notify = useCallback((text: string) => setNotice({ text }), []);

  useEffect(() => {
    if (!notice) return;
    const timer = setTimeout(() => setNotice(null), 5000);
    return () => clearTimeout(timer);
  }, [notice]);

  return (
    <NotifyContext value={notify}>
      {children}
      <div
        role="status"
        // The store covers everything above the bar at the bottom.
        className="pointer-events-none fixed inset-x-0 bottom-20 z-20 flex justify-center px-4 [body:has(.ec-store)_&]:bottom-4"
      >
        {notice && (
          <p className="ec-toast glass modal relative max-w-lg rounded-control px-5 py-2.5 text-sm">
            {notice.text}
          </p>
        )}
      </div>
    </NotifyContext>
  );
}
