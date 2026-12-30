import { Cover } from "../components/Cover";
import { DownloadButtons } from "../components/DownloadButtons";
import { stageLabels } from "../components/downloadStage";
import { PageTitle, ProgressBar } from "../components/ui";
import { formatDuration, formatPercent, formatSize, formatSpeed } from "../format";
import { downloadTarget, useLibrary } from "../state/library";
import type { Download } from "../types";

function describe({ stage, update, progress, totalMb, speedMb, etaSeconds }: Download) {
  const parts = [stage === "downloading" && update ? "Обновляется" : stageLabels[stage]];
  if (stage !== "finishing" && (progress > 0 || totalMb !== null)) {
    parts.push(formatPercent(progress) + (totalMb === null ? "" : ` из ${formatSize(totalMb)}`));
  }
  if (speedMb !== null) parts.push(formatSpeed(speedMb));
  if (etaSeconds !== null) parts.push(`осталось ${formatDuration(etaSeconds)}`);
  return parts.join(", ");
}

export function DownloadsPage() {
  const { games, downloads } = useLibrary();

  return (
    <div className="max-w-3xl">
      <PageTitle>Загрузки</PageTitle>
      <p className="mt-1 text-sm text-muted">
        Игры скачиваются по очереди. Если закрыть лаунчер, загрузка продолжится при следующем
        запуске.
      </p>
      {downloads.length === 0 && (
        <p className="py-16 text-center text-muted">
          Список пуст. Откройте игру в библиотеке и нажмите «Установить».
        </p>
      )}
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
                <p className="mt-0.5 mb-2.5 text-sm text-muted tabular-nums">{describe(item)}</p>
                <ProgressBar value={item.progress} label={`Загрузка ${game.title}`} />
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
