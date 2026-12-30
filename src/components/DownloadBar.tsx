import { formatPercent } from "../format";
import { activeDownload, useLibrary } from "../state/library";
import { ProgressBar } from "./ui";

export function DownloadBar({ onOpen }: { onOpen(): void }) {
  const { games, downloads } = useLibrary();
  const active = activeDownload(downloads);
  const title = games?.find((game) => game.id === active?.gameId)?.title;
  const waiting = downloads.length - (active ? 1 : 0);

  return (
    <footer className="hl-downloads panel col-span-2 flex h-11 items-center gap-4 border-t border-line px-6 text-sm">
      {active && title ? (
        <>
          <span className="truncate">Загружается {title}</span>
          <div className="w-48 shrink-0">
            <ProgressBar value={active.progress} label={`Загрузка ${title}`} />
          </div>
          <span className="text-muted tabular-nums">{formatPercent(active.progress)}</span>
          {waiting > 0 && <span className="text-muted">Ещё в списке: {waiting}</span>}
        </>
      ) : (
        <span className="text-muted">
          {waiting > 0 ? `Загрузки на паузе: ${waiting}` : "Нет активных загрузок"}
        </span>
      )}
      <button type="button" onClick={onOpen} className="ml-auto shrink-0 text-muted hover:text-fg">
        Все загрузки
      </button>
    </footer>
  );
}
