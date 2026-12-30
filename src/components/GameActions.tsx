import { Download as DownloadIcon } from "lucide-react";
import { useEffect, useState } from "react";
import { backend } from "../backend";
import { formatDuration, formatPercent, formatSize, formatSpeed } from "../format";
import { useLibrary } from "../state/library";
import { useSettings } from "../state/settings";
import type { Download, Game, GameSize } from "../types";
import { DownloadButtons } from "./DownloadButtons";
import { stageLabels } from "./downloadStage";
import { InstalledGame } from "./InstalledGame";
import { Button, ProgressBar } from "./ui";

/** What can be done with a game: install, follow the download, play, remove. */
export function GameActions({ game }: { game: Game }) {
  const { downloads } = useLibrary();
  const download = downloads.find((item) => item.gameId === game.id);

  if (download) return <Progress game={game} download={download} />;
  if (game.status === "installed") return <InstalledGame game={game} />;
  if (game.store) {
    return (
      <p className="text-sm text-muted">
        Epic не раздаёт файлы этой игры. Её устанавливает другой лаунчер: {game.store}.
      </p>
    );
  }
  return <Install game={game} />;
}

function Progress({ game, download }: { game: Game; download: Download }) {
  const { stage, progress, speedMb, etaSeconds, error } = download;

  return (
    <div className="flex flex-col gap-3 text-sm">
      <ProgressBar value={progress} label={`Загрузка ${game.title}`} />
      <div className="flex min-h-9 items-center justify-between gap-3 text-muted tabular-nums">
        <span>
          {stageLabels[stage]}, {formatPercent(progress)}
          {speedMb !== null && `, ${formatSpeed(speedMb)}`}
          {etaSeconds !== null && <br />}
          {etaSeconds !== null && `Осталось ${formatDuration(etaSeconds)}`}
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
        Установить
      </Button>
      <p className="text-sm text-muted">
        {size === null
          ? "Узнаём размер…"
          : size === "unknown"
            ? "Размер узнать не удалось."
            : `Скачать ${formatSize(size.downloadMb)}, на диске займёт ${formatSize(size.diskMb)}.`}
        <br />
        Папка для игр: <span className="break-all">{preferences.gamesDir ?? defaultGamesDir}</span>
      </p>
    </div>
  );
}
