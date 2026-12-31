import { Download as DownloadIcon } from "lucide-react";
import { useEffect, useState } from "react";
import { backend } from "../backend";
import { useLibrary } from "../state/library";
import { useSettings, useText } from "../state/settings";
import { partners, type Download, type Game, type GameSize } from "../types";
import { DownloadButtons } from "./DownloadButtons";
import { InstalledGame } from "./InstalledGame";
import { PartnerGame } from "./PartnerGame";
import { Button, ProgressBar } from "./ui";

/** What can be done with a game: install, follow the download, play, remove. */
export function GameActions({ game }: { game: Game }) {
  const { downloads } = useLibrary();
  const t = useText();
  const download = downloads.find((item) => item.gameId === game.id);

  if (download) return <Progress game={game} download={download} />;
  if (game.status === "installed") return <InstalledGame game={game} />;
  const partner = partners.find((name) => name === game.store);
  if (partner) return <PartnerGame game={game} partner={partner} />;
  if (game.store) {
    return <p className="text-sm text-muted">{t.otherLauncher(game.store)}</p>;
  }
  return <Install game={game} />;
}

function Progress({ game, download }: { game: Game; download: Download }) {
  const { stage, progress, speedMb, etaSeconds, error } = download;
  const t = useText();

  return (
    <div className="flex flex-col gap-3 text-sm">
      <ProgressBar value={progress} label={t.downloadOf(game.title)} />
      <div className="flex min-h-9 items-center justify-between gap-3 text-muted tabular-nums">
        <span>
          {t.stages[stage]}, {t.percent(progress)}
          {speedMb !== null && `, ${t.speed(speedMb)}`}
          {etaSeconds !== null && <br />}
          {etaSeconds !== null && t.timeLeft(t.duration(etaSeconds))}
        </span>
        <DownloadButtons download={download} title={game.title} />
      </div>
      {error && (
        <p role="alert" className="select-text">
          {error}
        </p>
      )}
    </div>
  );
}

function Install({ game }: { game: Game }) {
  const { install } = useLibrary();
  const t = useText();
  const { preferences, defaultGamesDir } = useSettings();
  const [size, setSize] = useState<GameSize | "unknown" | null>(null);

  useEffect(() => {
    let current = true;
    backend.getGameSize(game.id).then(
      (loaded) => current && setSize(loaded),
      // The game can still be installed, so this is not worth a message.
      () => current && setSize("unknown"),
    );
    return () => {
      current = false;
    };
  }, [game.id]);

  return (
    <div className="flex flex-col gap-3">
      <Button variant="primary" onClick={() => install(game.id)}>
        <DownloadIcon size={16} aria-hidden />
        {t.install}
      </Button>
      <p className="text-sm text-muted">
        {size === null
          ? t.loadingSize
          : size === "unknown"
            ? t.unknownSize
            : t.downloadSize(t.size(size.downloadMb), t.size(size.diskMb))}
        <br />
        {t.gamesFolder}:{" "}
        <span className="break-all">{preferences.gamesDir ?? defaultGamesDir}</span>
      </p>
    </div>
  );
}
