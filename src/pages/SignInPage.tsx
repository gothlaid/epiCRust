import { ExternalLink, LogIn } from "lucide-react";
import { useState, type FormEvent } from "react";
import { backend } from "../backend";
import { Logo } from "../components/Logo";
import { Button } from "../components/ui";
import { useLibrary } from "../state/library";
import { errorText } from "../state/notifications";

type Step = "idle" | "waiting" | "checking";

const stepLabels: Record<Step, string> = {
  idle: "Войти через Epic Games",
  waiting: "Закончите вход в окне Epic",
  checking: "Проверяем вход…",
};

/** The only screen until an Epic Games account is connected. */
export function SignInPage() {
  const { login } = useLibrary();
  const [step, setStep] = useState<Step>("idle");
  const [error, setError] = useState<string | null>(null);
  const [byHand, setByHand] = useState(false);

  /** Runs one attempt; `getCode` resolves to null if the user gave up. */
  const signIn = async (getCode: () => Promise<string | null>) => {
    setError(null);
    setStep("waiting");
    try {
      const code = await getCode();
      if (code) {
        setStep("checking");
        await login(code);
        return;
      }
    } catch (reason) {
      setError(errorText(reason));
    }
    setStep("idle");
  };

  return (
    <main className="grid h-dvh overflow-y-auto px-6 py-20">
      <div className="ec-sign-in glass relative m-auto flex w-full max-w-sm flex-col items-center rounded-panel p-8 text-center">
        <Logo className="size-24" />
        <h1 className="mt-4 text-3xl font-bold">epiCRust</h1>
        <p className="mt-2 text-sm text-muted">
          Войдите в аккаунт Epic Games, и здесь появятся ваши игры.
        </p>
        <Button
          variant="primary"
          className="mt-7 w-full py-3"
          disabled={step !== "idle"}
          onClick={() => signIn(backend.requestLoginCode)}
        >
          <LogIn size={18} aria-hidden />
          <span role="status">{stepLabels[step]}</span>
        </Button>
        {error && (
          <p role="alert" className="mt-4 text-sm">
            {error}
          </p>
        )}
        {byHand ? (
          <ManualSignIn
            busy={step !== "idle"}
            onSubmit={(code) => signIn(async () => code)}
            onError={setError}
          />
        ) : (
          <button
            type="button"
            onClick={() => setByHand(true)}
            className="mt-5 text-sm text-muted underline-offset-4 hover:text-fg hover:underline"
          >
            Окно Epic не работает?
          </button>
        )}
      </div>
    </main>
  );
}

/** For accounts whose sign-in does not work inside an app window. */
function ManualSignIn({
  busy,
  onSubmit,
  onError,
}: {
  busy: boolean;
  onSubmit(code: string): void;
  onError(message: string): void;
}) {
  const [code, setCode] = useState("");

  const submit = (event: FormEvent) => {
    event.preventDefault();
    onSubmit(code);
  };

  return (
    <div className="mt-6 w-full border-t border-line pt-5 text-left text-sm">
      <p className="text-muted">
        Войдите через обычный браузер, скопируйте весь текст с последней страницы и вставьте сюда.
        Никому его не показывайте: он даёт доступ к аккаунту.
      </p>
      <Button
        className="mt-3 w-full"
        onClick={() => backend.openLoginPage().catch((reason) => onError(errorText(reason)))}
      >
        <ExternalLink size={16} aria-hidden />
        Открыть браузер
      </Button>
      <form onSubmit={submit} className="mt-3 flex gap-2">
        <input
          type="password"
          aria-label="Текст со страницы Epic"
          placeholder="Текст страницы"
          autoComplete="off"
          value={code}
          onChange={(event) => setCode(event.target.value)}
          className="field min-w-0 flex-1 px-4 py-2"
        />
        <Button type="submit" disabled={busy || !code.trim()}>
          Войти
        </Button>
      </form>
    </div>
  );
}
