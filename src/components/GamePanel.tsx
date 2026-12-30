import { Download, Play } from "lucide-react";
import { Fragment } from "react";
import { backend } from "../backend";
import { formatPercent, formatPlaytime, formatSize } from "../format";
import { useLibrary } from "../state/library";
import { errorText, useNotify } from "../state/notifications";
import type { Game } from "../types";
import { Cover } from "./Cover";
import { Modal } from "./Modal";
import { Button, ProgressBar } from "./ui";

export function GamePanel({ game, onClose }: { game: Game; onClose(): void }) {
  const notify = useNotify();
  const { downloads, install, uninstall, cancel } = useLibrary();
  const download = downloads.find((item) => item.gameId === game.id);

  const details: [string, string][] = [];
  if (game.genres.length > 0) details.push(["Жанры", game.genres.join(", ")]);
  if (game.sizeMb !== null) details.push(["Размер", formatSize(game.sizeMb)]);
  if (game.playtimeMinutes !== null) {
    details.push(["Время в игре", formatPlaytime(game.playtimeMinutes)]);
  }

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
    <Modal side labelledBy="game-title" className="ec-game-panel" onClose={onClose}>
      <Cover game={game} className="h-72 w-full object-cover" />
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
            {uninstall && <Button onClick={() => uninstall(game.id)}>Удалить</Button>}
          </div>
        ) : install ? (
          <Button variant="primary" onClick={() => install(game.id)}>
            <Download size={16} aria-hidden />
            Установить{game.sizeMb !== null && `, ${formatSize(game.sizeMb)}`}
          </Button>
        ) : (
          <p className="text-sm text-muted">
            Не установлена. Установка из epiCRust ещё не готова, пока используйте Epic Games
            Launcher.
          </p>
        )}

        {game.description && (
          <p className="text-sm leading-relaxed select-text">{game.description}</p>
        )}

        {details.length > 0 && (
          <dl className="grid grid-cols-[auto_1fr] gap-x-6 gap-y-2 border-t border-line pt-5 text-sm">
            {details.map(([label, value]) => (
              <Fragment key={label}>
                <dt className="text-muted">{label}</dt>
                <dd>{value}</dd>
              </Fragment>
            ))}
          </dl>
        )}
      </div>
    </Modal>
  );
}
