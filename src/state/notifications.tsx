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
      <div role="status" className="pointer-events-none fixed inset-x-0 bottom-16 z-10 flex justify-center px-4">
        {notice && (
          <p className="ec-toast max-w-lg rounded-control border border-line bg-elevated px-4 py-2.5 text-sm">
            {notice.text}
          </p>
        )}
      </div>
    </NotifyContext>
  );
}
