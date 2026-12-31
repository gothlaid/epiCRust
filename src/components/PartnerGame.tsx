import { ExternalLink } from "lucide-react";
import { useState } from "react";
import { backend } from "../backend";
import { useLibrary } from "../state/library";
import { errorText } from "../state/notifications";
import { useText } from "../state/settings";
import type { Game, Partner } from "../types";
import { Button } from "./ui";

type Question = "open" | "activate";

/** A game that EA App or Ubisoft Connect installs and starts. */
export function PartnerGame({ game, partner }: { game: Game; partner: Partner }) {
  const { account, games } = useLibrary();
  const t = useText();
  const [busy, setBusy] = useState<Question | null>(null);
  const [question, setQuestion] = useState<Question | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [missing, setMissing] = useState(false);
  // Opening a game may tie it to an account for good, so the first time asks.
  const agreedKey = `epicrust:partner:${account}:${game.id}`;

  const run = async (action: Question, work: () => Promise<void>) => {
    setQuestion(null);
    setMessage(null);
    setMissing(false);
    setBusy(action);
    try {
      await work();
    } catch (error) {
      setMessage(errorText(error));
    }
    setBusy(null);
  };

  const open = () =>
    run("open", async () => {
      if (await backend.openInPartner(game.id)) {
        localStorage.setItem(agreedKey, "yes");
        setMessage(t.partnerOpened(partner));
      } else {
        setMissing(true);
      }
    });

  const activate = () =>
    run("activate", async () => setMessage(t.activation[await backend.activateUbisoft()]));

  const download = () => run("open", () => backend.openPartnerPage(game.id));

  if (question) {
    const titles = games.filter(({ store }) => store === partner).map(({ title }) => title);
    return (
      <div className="flex flex-col gap-3 text-sm">
        <p>{question === "open" ? t.confirmPartner(partner) : t.confirmActivation(titles)}</p>
        <div className="flex gap-2">
          <Button autoFocus onClick={() => setQuestion(null)}>
            {t.goBack}
          </Button>
          <Button onClick={question === "open" ? open : activate}>
            {question === "open" ? t.goOn : t.activate}
          </Button>
        </div>
      </div>
    );
  }

  return (
    <div className="flex flex-col gap-3">
      <Button
        variant="primary"
        disabled={busy !== null}
        onClick={() => (localStorage.getItem(agreedKey) ? open() : setQuestion("open"))}
      >
        <ExternalLink size={16} aria-hidden />
        {busy === "open" ? t.launching : t.openIn(partner)}
      </Button>
      <p className="text-sm text-muted">{t.partnerHint(partner)}</p>
      {missing && (
        <div role="status" className="flex flex-col gap-3 text-sm">
          <p>{t.partnerMissing(partner)}</p>
          <Button onClick={download}>{t.downloadPartner(partner)}</Button>
        </div>
      )}
      {message && (
        <p role="status" className="text-sm select-text">
          {message}
        </p>
      )}
      {partner === "Ubisoft Connect" && (
        <div className="flex items-center justify-between gap-3 text-sm text-muted">
          {t.activationHint}
          <Button
            className="shrink-0"
            disabled={busy !== null}
            onClick={() => setQuestion("activate")}
          >
            {busy === "activate" ? t.activating : t.activate}
          </Button>
        </div>
      )}
    </div>
  );
}
