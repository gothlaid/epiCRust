import { Download, Play, X } from "lucide-react";
import { useEffect, useRef } from "react";
import { backend } from "../backend";
import { formatPercent, formatPlaytime, formatSize } from "../format";
import { useLibrary } from "../state/library";
import { errorText, useNotify } from "../state/notifications";
import type { Game } from "../types";
import { Button, ProgressBar } from "./ui";

export function GamePanel({ game, onClose }: { game: Game; onClose(): void }) {
  const dialog = useRef<HTMLDialogElement>(null);
  const notify = useNotify();
  const { downloads, install, uninstall, cancel } = useLibrary();
  const download = downloads.find((item) => item.gameId === game.id);

  useEffect(() => {
    const element = dialog.current;
    element?.showModal();
    return () => element?.close();
  }, []);

  const play = async () => {
    try {
      await backend.launchGame(game.id);
    } catch (error) {
      // The panel is in the top layer and would cover the message.
      onClose();
      notify(errorText(error));
    }
  };

  return (
    <dialog
      ref={dialog}
      aria-labelledby="game-title"
      onCancel={(event) => {
        event.preventDefault();
        onClose();
      }}
      onClick={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
      className="hl-game-panel game-panel border-l border-line bg-surface text-fg"
    >
      <div className="flex h-full flex-col overflow-y-auto">
        <div className="relative shrink-0">
          <img src={game.cover} alt="" className="h-72 w-full object-cover" />
          <button
            type="button"
            aria-label="Закрыть"
            onClick={onClose}
            className="absolute top-3 right-3 rounded-control border border-line bg-surface p-2 hover:bg-elevated"
          >
            <X size={18} aria-hidden />
          </button>
        </div>
        <div className="flex flex-col gap-5 p-6">
          <div>
            <h2 id="game-title" className="text-xl font-bold">
              {game.title}
            </h2>
            <p className="mt-1 text-sm text-muted">{game.developer}</p>
          </div>

          {download ? (
            <div className="flex flex-col gap-3">
              <ProgressBar value={download.progress} label={`Загрузка ${game.title}`} />
              <div className="flex items-center justify-between text-sm text-muted">
                {download.paused ? "На паузе" : "Загрузка"}, {formatPercent(download.progress)}
                <Button onClick={() => cancel(game.id)}>Отменить</Button>
              </div>
            </div>
          ) : game.status === "installed" ? (
            <div className="flex gap-2">
              <Button variant="primary" className="flex-1" onClick={play}>
                <Play size={16} aria-hidden />
                Играть
              </Button>
              <Button onClick={() => uninstall(game.id)}>Удалить</Button>
            </div>
          ) : (
            <Button variant="primary" onClick={() => install(game.id)}>
              <Download size={16} aria-hidden />
              Установить, {formatSize(game.sizeMb)}
            </Button>
          )}

          <p className="text-sm leading-relaxed select-text">{game.description}</p>

          <dl className="grid grid-cols-[auto_1fr] gap-x-6 gap-y-2 border-t border-line pt-5 text-sm">
            <dt className="text-muted">Жанры</dt>
            <dd>{game.genres.join(", ")}</dd>
            <dt className="text-muted">Размер</dt>
            <dd>{formatSize(game.sizeMb)}</dd>
            <dt className="text-muted">Время в игре</dt>
            <dd>{formatPlaytime(game.playtimeMinutes)}</dd>
          </dl>
        </div>
      </div>
    </dialog>
  );
}
