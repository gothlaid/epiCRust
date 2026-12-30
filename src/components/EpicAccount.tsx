import { useState } from "react";
import { useLibrary } from "../state/library";
import { errorText } from "../state/notifications";
import { useText } from "../state/settings";
import { Button } from "./ui";

/** The Epic Games part of the profile window. */
export function EpicAccount() {
  const { account, logout } = useLibrary();
  const t = useText();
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
      <h3 className="font-semibold">{t.epicAccount}</h3>
      <div className="mt-2 flex items-center justify-between gap-3">
        <span className="truncate text-muted">{account}</span>
        <Button disabled={busy} onClick={signOut}>
          {busy ? t.signingOut : t.signOut}
        </Button>
      </div>
      {error && (
        <p role="alert" className="mt-2">
          {error}
        </p>
      )}
    </section>
  );
}
