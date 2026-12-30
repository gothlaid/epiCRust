import { Download as DownloadIcon, Play, RefreshCw } from "lucide-react";
import { useEffect, useState } from "react";
import { backend } from "../backend";
import { formatDuration, formatPercent, formatSize, formatSpeed } from "../format";
import { useLibrary } from "../state/library";
import { errorText } from "../state/notifications";
import { useSettings } from "../state/settings";
import type { Download, Game, GameSize } from "../types";
import { DownloadButtons } from "./DownloadButtons";
import { stageLabels } from "./downloadStage";
import { Button, ProgressBar } from "./ui";

/** What can be done with a game: install, follow the download, play, remove. */
export function GameActions({ game }: { game: Game }) {
  const { downloads } = useLibrary();
  const download = downloads.find((item) => item.gameId === game.id);

  if (download) return <Progress game={game} download={download} />;
  if (game.status === "installed") return <Installed game={game} />;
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

function Installed({ game }: { game: Game }) {
  const { install, uninstall, refresh } = useLibrary();
  const [busy, setBusy] = useState<"launching" | "removing" | null>(null);
  const [confirming, setConfirming] = useState(false);
  const [message, setMessage] = useState<string | null>(null);

  const play = async () => {
    setBusy("launching");
    setMessage(null);
    try {
      await backend.launchGame(game.id);
      setMessage("Игра запущена, её окно скоро появится.");
    } catch (error) {
      setMessage(errorText(error));
      // The usual reason is an update, which the refresh finds.
      refresh();
    }
    setBusy(null);
  };

  const remove = async () => {
    setBusy("removing");
    await uninstall(game.id);
    setBusy(null);
    setConfirming(false);
  };

  if (confirming) {
    return (
      <div className="flex flex-col gap-3 text-sm">
        <p>
          Удалить игру{game.sizeMb !== null && ` и освободить ${formatSize(game.sizeMb)}`}?
          Сохранения внутри папки игры могут пропасть.
        </p>
        <div className="flex gap-2">
          <Button autoFocus disabled={busy !== null} onClick={() => setConfirming(false)}>
            Оставить
          </Button>
          <Button disabled={busy !== null} onClick={remove}>
            {busy === "removing" ? "Удаляем…" : "Удалить"}
          </Button>
        </div>
      </div>
    );
  }

  return (
    <div className="flex flex-col gap-3">
      <div className="flex gap-2">
        {game.updateAvailable ? (
          // Epic does not start an outdated game.
          <Button variant="primary" className="flex-1" onClick={() => install(game.id)}>
            <RefreshCw size={16} aria-hidden />
            Обновить
          </Button>
        ) : (
          <Button
            variant="primary"
            className="flex-1"
            disabled={busy === "launching"}
            onClick={play}
          >
            <Play size={16} aria-hidden />
            {busy === "launching" ? "Запускаем…" : "Играть"}
          </Button>
        )}
        {!game.external && <Button onClick={() => setConfirming(true)}>Удалить</Button>}
      </div>
      {message && (
        <p role="status" className="text-sm select-text">
          {message}
        </p>
      )}
      {game.external && (
        <p className="text-sm text-muted">
          Установлена через Epic Games Launcher: обновлять и удалять её нужно там.
        </p>
      )}
    </div>
  );
}
