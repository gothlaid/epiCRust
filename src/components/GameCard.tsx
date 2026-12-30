import { memo } from "react";
import { formatPercent, formatPlaytime } from "../format";
import type { Download, Game } from "../types";
import { stageLabels } from "./downloadStage";
import { Cover } from "./Cover";
import { ProgressBar } from "./ui";

/** Memoised, because a running download updates the library every second. */
export const GameCard = memo(function GameCard({
  game,
  download,
  onOpen,
}: {
  game: Game;
  download?: Download;
  onOpen(id: string): void;
}) {
  const installed = game.status === "installed";

  return (
    <button
      type="button"
      onClick={() => onOpen(game.id)}
      // Its own layer: the card is drawn once and then only moved while scrolling.
      className="ec-card glass-flat will-change-transform group relative flex flex-col rounded-panel p-2 text-left transition-transform duration-200 hover:scale-102 active:scale-98"
    >
      <span className="relative block w-full">
        <Cover game={game} width={360} className="aspect-3/4 w-full rounded-card object-cover" />
        {/* Cheaper to scroll than a half-transparent picture. */}
        {!installed && (
          <span className="absolute inset-0 rounded-card bg-app/45 transition-colors group-hover:bg-transparent" />
        )}
      </span>
      <span className="flex w-full flex-1 flex-col gap-1 px-2 pt-3 pb-2">
        <span className="truncate text-sm font-semibold">{game.title}</span>
        <span className="truncate text-xs text-muted">
          {game.genres.join(", ") || game.developer}
        </span>
        <span className="mt-1 text-xs text-muted">
          {download
            ? `${stageLabels[download.stage]}, ${formatPercent(download.progress)}`
            : installed
              ? game.updateAvailable
                ? "Есть обновление"
                : game.playtimeMinutes === null
                  ? "Установлена"
                  : formatPlaytime(game.playtimeMinutes)
              : "Не установлена"}
        </span>
        {download && <ProgressBar value={download.progress} label={`Загрузка ${game.title}`} />}
      </span>
    </button>
  );
});
