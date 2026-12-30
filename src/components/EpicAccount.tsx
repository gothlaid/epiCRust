import { useState } from "react";
import { useLibrary } from "../state/library";
import { errorText } from "../state/notifications";
import { Button } from "./ui";

/** The Epic Games part of the profile window. */
export function EpicAccount() {
  const { account, logout } = useLibrary();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const signOut = async () => {
    setBusy(true);
    setError(null);
    try {
      await logout();
    } catch (reason) {
      setError(errorText(reason));
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className="border-t border-line pt-5 text-sm">
      <h3 className="font-semibold">Аккаунт Epic Games</h3>
      {account ? (
        <div className="mt-2 flex items-center justify-between gap-3">
          <span className="truncate text-muted">{account}</span>
          <Button disabled={busy} onClick={signOut}>
            {busy ? "Выходим…" : "Выйти"}
          </Button>
        </div>
      ) : (
        <p className="mt-2 text-muted">Вход не выполнен. Войти можно в разделе «Библиотека».</p>
      )}
      {error && (
        <p role="alert" className="mt-2">
          {error}
        </p>
      )}
    </section>
  );
}
