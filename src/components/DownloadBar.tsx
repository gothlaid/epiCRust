import { activeDownload, downloadTarget, useLibrary } from "../state/library";
import { useText } from "../state/settings";
import { ProgressBar } from "./ui";

export function DownloadBar({ onOpen }: { onOpen(): void }) {
  const { games, downloads } = useLibrary();
  const t = useText();
  const active = activeDownload(downloads);
  const title = active && downloadTarget(games, active)?.title;
  const waiting = downloads.length - (active ? 1 : 0);

  return (
    <footer className="ec-downloads glass fixed bottom-4 left-[calc(50%+7.25rem)] z-10 flex h-11 max-w-[calc(100vw-18rem)] -translate-x-1/2 items-center gap-4 rounded-full px-5 text-sm whitespace-nowrap">
      {active && title ? (
        <>
          <span className="truncate">
            {active.update ? t.updating : t.stages.downloading} {title}
          </span>
          <div className="w-32 shrink-0">
            <ProgressBar value={active.progress} label={t.downloadOf(title)} />
          </div>
          <span className="text-muted tabular-nums">
            {t.percent(active.progress)}
            {active.speedMb !== null && `, ${t.speed(active.speedMb)}`}
          </span>
          {waiting > 0 && <span className="text-muted">{t.moreDownloads(waiting)}</span>}
        </>
      ) : (
        <span className="text-muted">
          {waiting > 0 ? t.stoppedDownloads(waiting) : t.noDownloads}
        </span>
      )}
      <button type="button" onClick={onOpen} className="shrink-0 text-muted hover:text-fg">
        {t.allDownloads}
      </button>
    </footer>
  );
}
