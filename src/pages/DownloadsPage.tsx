import { Pause, Play, X } from "lucide-react";
import { Cover } from "../components/Cover";
import { Button, PageTitle, ProgressBar } from "../components/ui";
import { formatPercent, formatSize } from "../format";
import { activeDownload, useLibrary } from "../state/library";

export function DownloadsPage() {
  const { games, downloads, install, togglePause, cancel } = useLibrary();
  const active = activeDownload(downloads);

  return (
    <div className="max-w-3xl">
      <PageTitle>Загрузки</PageTitle>
      <p className="mt-1 text-sm text-muted">
        {install
          ? "Загрузки имитируются: файлы не скачиваются, но статус игры меняется."
          : "Установка игр из epiCRust ещё не готова. Пока устанавливайте их через Epic Games Launcher."}
      </p>
      {install && downloads.length === 0 && (
        <p className="py-16 text-center text-muted">
          Список пуст. Откройте игру в библиотеке и нажмите «Установить».
        </p>
      )}
      <ul className="mt-6 flex flex-col gap-3">
        {downloads.map((item) => {
          const game = games.find(({ id }) => id === item.gameId);
          if (!game) return null;
          const state = item.paused ? "На паузе" : item === active ? "Загружается" : "В очереди";
          return (
            <li
              key={game.id}
              className="ec-download glass-flat relative flex items-center gap-4 rounded-panel p-3"
            >
              <Cover game={game} className="h-20 w-15 rounded-inner object-cover" />
              <div className="min-w-0 flex-1">
                <p className="truncate font-semibold">{game.title}</p>
                <p className="mt-0.5 mb-2.5 text-sm text-muted tabular-nums">
                  {state}, {formatPercent(item.progress)}
                  {game.sizeMb !== null && ` из ${formatSize(game.sizeMb)}`}
                </p>
                <ProgressBar value={item.progress} label={`Загрузка ${game.title}`} />
              </div>
              <Button
                aria-label={
                  item.paused ? `Продолжить ${game.title}` : `Приостановить ${game.title}`
                }
                onClick={() => togglePause(game.id)}
              >
                {item.paused ? <Play size={16} aria-hidden /> : <Pause size={16} aria-hidden />}
              </Button>
              <Button aria-label={`Отменить ${game.title}`} onClick={() => cancel(game.id)}>
                <X size={16} aria-hidden />
              </Button>
            </li>
          );
        })}
      </ul>
    </div>
  );
}
