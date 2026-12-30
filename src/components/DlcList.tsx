import { useState } from "react";
import { formatPercent, formatSize } from "../format";
import { useLibrary } from "../state/library";
import type { Dlc, Download, Game } from "../types";
import { DownloadButtons } from "./DownloadButtons";
import { stageLabels } from "./downloadStage";
import { Button, ProgressBar } from "./ui";

/** Add-ons the user owns. They can be changed once the game is installed. */
export function DlcList({ game }: { game: Game }) {
  const { downloads, playing, install } = useLibrary();
  const canChange = game.status === "installed" && !game.external && !game.store;
  const download = (id: string) => downloads.find((item) => item.gameId === id);
  const available = game.dlcs.filter(
    (dlc) => dlc.installable && dlc.status === "not_installed" && !download(dlc.id),
  );

  return (
    <section
      aria-labelledby="dlc-title"
      className="ec-dlcs flex flex-col gap-3 border-t border-line pt-5"
    >
      <div className="flex min-h-9 items-center justify-between gap-3">
        <h3 id="dlc-title" className="font-semibold">
          Дополнения
        </h3>
        {canChange && available.length > 1 && (
          <Button
            disabled={playing.includes(game.id)}
            onClick={() => available.forEach((dlc) => install(dlc.id))}
          >
            Установить все
          </Button>
        )}
      </div>
      {!canChange && !game.store && (
        <p className="text-sm text-muted">
          {game.external
            ? "Игру установил Epic Games Launcher: дополнения ставьте и удаляйте там."
            : "Их можно будет поставить после установки игры."}
        </p>
      )}
      <ul className="flex flex-col gap-4">
        {game.dlcs.map((dlc) => (
          <DlcRow
            key={dlc.id}
            dlc={dlc}
            download={download(dlc.id)}
            canChange={canChange}
            running={playing.includes(game.id)}
          />
        ))}
      </ul>
    </section>
  );
}

function describe(dlc: Dlc) {
  if (!dlc.installable) return "Отдельно устанавливать не нужно";
  if (dlc.updateAvailable) return "Есть обновление";
  if (dlc.status === "not_installed") return "Не установлено";
  return dlc.sizeMb ? `Установлено, ${formatSize(dlc.sizeMb)}` : "Установлено";
}

function DlcRow({
  dlc,
  download,
  canChange,
  running,
}: {
  dlc: Dlc;
  download?: Download;
  canChange: boolean;
  running: boolean;
}) {
  const { install, uninstall } = useLibrary();
  const [confirming, setConfirming] = useState(false);
  const [removing, setRemoving] = useState(false);
  const installed = dlc.status === "installed";

  const remove = async () => {
    setRemoving(true);
    await uninstall(dlc.id);
    setRemoving(false);
    setConfirming(false);
  };

  return (
    <li className="flex flex-col gap-2 text-sm">
      <div className="flex min-h-9 flex-wrap items-center justify-end gap-x-3 gap-y-2">
        <div className="min-w-40 flex-1">
          <p className="font-medium">{dlc.title}</p>
          <p className="mt-0.5 text-muted tabular-nums">
            {download
              ? `${stageLabels[download.stage]}, ${formatPercent(download.progress)}`
              : describe(dlc)}
          </p>
        </div>
        {download ? (
          <DownloadButtons download={download} title={dlc.title} />
        ) : confirming ? (
          <div role="group" aria-label={`Удаление ${dlc.title}`} className="flex gap-2">
            <Button autoFocus disabled={removing} onClick={() => setConfirming(false)}>
              Оставить
            </Button>
            <Button disabled={removing} onClick={remove}>
              {removing ? "Удаляем…" : "Удалить"}
            </Button>
          </div>
        ) : (
          canChange &&
          dlc.installable && (
            <div className="flex gap-2">
              {(!installed || dlc.updateAvailable) && (
                <Button
                  aria-label={`${installed ? "Обновить" : "Установить"} ${dlc.title}`}
                  disabled={running}
                  onClick={() => install(dlc.id)}
                >
                  {installed ? "Обновить" : "Установить"}
                </Button>
              )}
              {installed && (
                <Button
                  aria-label={`Удалить ${dlc.title}`}
                  disabled={running}
                  onClick={() => setConfirming(true)}
                >
                  Удалить
                </Button>
              )}
            </div>
          )
        )}
      </div>
      {download && <ProgressBar value={download.progress} label={`Загрузка ${dlc.title}`} />}
      {download?.error && (
        <p role="alert" className="select-text">
          {download.error}
        </p>
      )}
    </li>
  );
}
