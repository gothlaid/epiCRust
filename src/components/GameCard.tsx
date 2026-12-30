import { formatPercent, formatPlaytime } from "../format";
import type { Download } from "../state/library";
import type { Game } from "../types";
import { ProgressBar } from "./ui";

export function GameCard({
  game,
  download,
  onOpen,
}: {
  game: Game;
  download?: Download;
  onOpen(): void;
}) {
  const installed = game.status === "installed";

  return (
    <button
      type="button"
      onClick={onOpen}
      className="hl-card panel group flex flex-col overflow-hidden rounded-card border border-line text-left transition-colors hover:border-accent"
    >
      <img
        src={game.cover}
        alt=""
        draggable={false}
        className={`aspect-3/4 w-full object-cover transition-opacity ${installed ? "" : "opacity-55 group-hover:opacity-100"}`}
      />
      <span className="flex w-full flex-1 flex-col gap-1 p-3">
        <span className="truncate text-sm font-semibold">{game.title}</span>
        <span className="truncate text-xs text-muted">{game.genres.join(", ")}</span>
        <span className="mt-1 text-xs text-muted">
          {download
            ? `${download.paused ? "На паузе" : "Загрузка"}, ${formatPercent(download.progress)}`
            : installed
              ? formatPlaytime(game.playtimeMinutes)
              : "Не установлена"}
        </span>
        {download && <ProgressBar value={download.progress} label={`Загрузка ${game.title}`} />}
      </span>
    </button>
  );
}
