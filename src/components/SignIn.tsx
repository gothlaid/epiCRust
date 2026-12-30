import { ExternalLink } from "lucide-react";
import { useState, type FormEvent } from "react";
import { backend } from "../backend";
import { useLibrary } from "../state/library";
import { errorText } from "../state/notifications";
import { Button, PageTitle } from "./ui";

export function SignIn() {
  const { login } = useLibrary();
  const [code, setCode] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const openPage = async () => {
    try {
      await backend.openLoginPage();
      setError(null);
    } catch (reason) {
      setError(errorText(reason));
    }
  };

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setBusy(true);
    setError(null);
    try {
      await login(code);
    } catch (reason) {
      setError(errorText(reason));
      setBusy(false);
    }
  };

  return (
    <div className="ec-sign-in glass-flat relative mx-auto mt-6 max-w-lg rounded-panel p-8">
      <PageTitle>Войдите в Epic Games</PageTitle>
      <p className="mt-2 text-sm text-muted">
        После входа здесь появятся ваши игры. Пароль вы вводите только на сайте Epic.
      </p>
      <ol className="mt-6 flex list-decimal flex-col gap-6 pl-5 text-sm">
        <li>
          Войдите в аккаунт на сайте Epic, он откроется в браузере.
          <Button variant="primary" className="mt-3 flex" onClick={openPage}>
            <ExternalLink size={16} aria-hidden />
            Открыть сайт Epic
          </Button>
        </li>
        <li>
          После входа откроется страница с текстом. Скопируйте его целиком и вставьте сюда.
          <form onSubmit={submit} className="mt-3 flex gap-2">
            {/* The code gives access to the account, so it is hidden like a password. */}
            <input
              type="password"
              aria-label="Текст со страницы Epic"
              placeholder="Вставьте текст страницы"
              autoComplete="off"
              value={code}
              onChange={(event) => setCode(event.target.value)}
              className="field min-w-0 flex-1 px-4 py-2"
            />
            <Button type="submit" disabled={busy || !code.trim()}>
              {busy ? "Входим…" : "Войти"}
            </Button>
          </form>
        </li>
      </ol>
      {error && (
        <p role="alert" className="mt-5 text-sm">
          {error}
        </p>
      )}
      <p className="mt-6 text-sm text-muted">
        Никому не показывайте этот текст: пока код не использован, по нему можно войти в ваш
        аккаунт.
      </p>
    </div>
  );
}
