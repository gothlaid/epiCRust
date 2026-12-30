import { Cover } from "../components/Cover";
import { DownloadButtons } from "../components/DownloadButtons";
import { PageTitle, ProgressBar } from "../components/ui";
import type { Messages } from "../i18n/ru";
import { downloadTarget, useLibrary } from "../state/library";
import { useText } from "../state/settings";
import type { Download } from "../types";

function describe(download: Download, t: Messages) {
  const { stage, update, progress, totalMb, speedMb, etaSeconds } = download;
  const parts = [stage === "downloading" && update ? t.updating : t.stages[stage]];
  if (stage !== "finishing" && (progress > 0 || totalMb !== null)) {
    const percent = t.percent(progress);
    parts.push(totalMb === null ? percent : t.percentOf(percent, t.size(totalMb)));
  }
  if (speedMb !== null) parts.push(t.speed(speedMb));
  if (etaSeconds !== null) parts.push(t.timeLeft(t.duration(etaSeconds)));
  return parts.join(", ");
}

export function DownloadsPage() {
  const { games, downloads } = useLibrary();
  const t = useText();

  return (
    <div className="max-w-3xl">
      <PageTitle>{t.pages.downloads}</PageTitle>
      <p className="mt-1 text-sm text-muted">{t.downloadsHint}</p>
      {downloads.length === 0 && <p className="py-16 text-center text-muted">{t.downloadsEmpty}</p>}
      <ul className="mt-6 flex flex-col gap-3">
        {downloads.map((item) => {
          const game = downloadTarget(games, item);
          if (!game) return null;
          return (
            <li
              key={game.id}
              className="ec-download glass-flat relative flex items-center gap-4 rounded-panel p-3"
            >
              <Cover game={game} width={120} className="h-20 w-15 rounded-inner object-cover" />
              <div className="min-w-0 flex-1">
                <p className="truncate font-semibold">{game.title}</p>
                <p className="mt-0.5 mb-2.5 text-sm text-muted tabular-nums">{describe(item, t)}</p>
                <ProgressBar value={item.progress} label={t.downloadOf(game.title)} />
                {item.error && (
                  <p role="alert" className="mt-2.5 text-sm select-text">
                    {item.error}
                  </p>
                )}
              </div>
              <DownloadButtons download={item} title={game.title} />
            </li>
          );
        })}
      </ul>
    </div>
  );
}
