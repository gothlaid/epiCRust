import { Pause, Play, X } from "lucide-react";
import { useState } from "react";
import { useLibrary } from "../state/library";
import type { Download } from "../types";
import { Button } from "./ui";

/** Pause or resume, and cancel. Cancelling asks first, as it deletes files. */
export function DownloadButtons({ download, title }: { download: Download; title: string }) {
  const { pause, resume, cancel } = useLibrary();
  const [confirming, setConfirming] = useState(false);
  const { gameId, stage } = download;

  // The game is already downloaded and its own installers are running.
  if (stage === "finishing") return null;

  if (confirming) {
    return (
      <div role="group" aria-label={`Отмена загрузки ${title}`} className="flex gap-2">
        <Button autoFocus onClick={() => setConfirming(false)}>
          Оставить
        </Button>
        <Button onClick={() => cancel(gameId)}>
          {download.update ? "Отменить обновление" : "Удалить скачанное"}
        </Button>
      </div>
    );
  }

  const stopped = stage === "paused" || stage === "failed";
  return (
    <div className="flex gap-2">
      <Button
        aria-label={`${stopped ? "Продолжить" : "Приостановить"} ${title}`}
        onClick={() => (stopped ? resume(gameId) : pause(gameId))}
      >
        {stopped ? <Play size={16} aria-hidden /> : <Pause size={16} aria-hidden />}
      </Button>
      <Button
        aria-label={`Отменить ${title}`}
        onClick={() => (download.progress > 0 ? setConfirming(true) : cancel(gameId))}
      >
        <X size={16} aria-hidden />
      </Button>
    </div>
  );
}
