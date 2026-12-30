import { Play, RefreshCw } from "lucide-react";
import { useState } from "react";
import { backend } from "../backend";
import { formatSize, formatTime } from "../format";
import { activeDownload, useLibrary } from "../state/library";
import { errorText } from "../state/notifications";
import { useSettings } from "../state/settings";
import type { Game, SaveSide, SyncResult } from "../types";
import { Button } from "./ui";

type Busy = "syncing" | "launching" | "removing";
type Conflict = Extract<SyncResult, { kind: "conflict" }>;

const syncMessages: Record<Exclude<SyncResult["kind"], "conflict">, string> = {
  empty: "Сохранений пока нет ни здесь, ни в облаке.",
  same: "Сохранения уже одинаковые.",
  downloaded: "Сохранения загружены из облака.",
  uploaded: "Сохранения отправлены в облако.",
};

export function InstalledGame({ game }: { game: Game }) {
  const { install, uninstall, refresh, playing, downloads } = useLibrary();
  const { preferences } = useSettings();
  const [busy, setBusy] = useState<Busy | null>(null);
  const [confirming, setConfirming] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  /** Set while the user has to choose; `play` tells what to do afterwards. */
  const [conflict, setConflict] = useState<(Conflict & { play: boolean }) | null>(null);
  const [canSkipSync, setCanSkipSync] = useState(false);
  const running = playing.includes(game.id);
  // The files of an add-on are written into the folder of the game.
  const active = activeDownload(downloads);
  const installingDlc = active?.baseId === game.id;

  const launch = async () => {
    setBusy("launching");
    setMessage(null);
    setCanSkipSync(false);
    try {
      await backend.launchGame(game.id);
    } catch (error) {
      setMessage(errorText(error));
      // The usual reason is an update, which the refresh finds.
      refresh();
    }
    setBusy(null);
  };

  const sync = async (play: boolean, keep: SaveSide | null = null) => {
    setBusy("syncing");
    setMessage(null);
    setConflict(null);
    setCanSkipSync(false);
    try {
      const result = await backend.syncSaves(game.id, keep);
      if (result.kind === "conflict") {
        setConflict({ ...result, play });
      } else if (play) {
        await launch();
      } else {
        setMessage(syncMessages[result.kind]);
      }
    } catch (error) {
      setMessage(`Сохранения не синхронизированы. ${errorText(error)}`);
      setCanSkipSync(play);
    }
    setBusy(null);
  };

  const remove = async () => {
    setBusy("removing");
    await uninstall(game.id);
    setBusy(null);
    setConfirming(false);
  };

  if (confirming) {
    return (
      <div className="flex flex-col gap-3 text-sm">
        <p>
          Удалить игру{game.sizeMb !== null && ` и освободить ${formatSize(game.sizeMb)}`}?{" "}
          {game.dlcs.some((dlc) => dlc.status === "installed") &&
            "Дополнения удалятся вместе с ней. "}
          Сохранения внутри папки игры могут пропасть.
        </p>
        <div className="flex gap-2">
          <Button autoFocus disabled={busy !== null} onClick={() => setConfirming(false)}>
            Оставить
          </Button>
          <Button disabled={busy !== null} onClick={remove}>
            {busy === "removing" ? "Удаляем…" : "Удалить"}
          </Button>
        </div>
      </div>
    );
  }

  if (conflict) {
    return (
      <div role="group" aria-labelledby="conflict-title" className="flex flex-col gap-3 text-sm">
        <p id="conflict-title" className="font-semibold">
          Какие сохранения оставить?
        </p>
        <p className="text-muted">
          Они отличаются здесь и в облаке. Перед загрузкой из облака лаунчер сделает копию здешних.
        </p>
        <Button autoFocus onClick={() => sync(conflict.play, "local")}>
          С этого компьютера, {formatTime(conflict.localTime)}
        </Button>
        <Button onClick={() => sync(conflict.play, "cloud")}>
          Из облака, {formatTime(conflict.cloudTime)}
        </Button>
        <Button onClick={() => setConflict(null)}>Решить позже</Button>
      </div>
    );
  }

  const playLabel = running
    ? "Игра запущена"
    : installingDlc
      ? "Ставится дополнение"
      : busy === "syncing"
        ? "Проверяем сохранения…"
        : busy === "launching"
          ? "Запускаем…"
          : "Играть";

  return (
    <div className="flex flex-col gap-3">
      <div className="flex gap-2">
        {game.updateAvailable ? (
          // Epic does not start an outdated game.
          <Button
            variant="primary"
            className="flex-1"
            disabled={running}
            onClick={() => install(game.id)}
          >
            <RefreshCw size={16} aria-hidden />
            Обновить
          </Button>
        ) : (
          <Button
            variant="primary"
            className="flex-1"
            disabled={running || installingDlc || busy !== null}
            onClick={() => (game.cloudSaves && preferences.syncSaves ? sync(true) : launch())}
          >
            <Play size={16} aria-hidden />
            {playLabel}
          </Button>
        )}
        {!game.external && (
          <Button disabled={running || busy !== null} onClick={() => setConfirming(true)}>
            Удалить
          </Button>
        )}
      </div>
      {message && (
        <p role="status" className="text-sm select-text">
          {message}
        </p>
      )}
      {canSkipSync && !running && <Button onClick={launch}>Играть без синхронизации</Button>}
      {game.cloudSaves && (
        <div className="flex items-center justify-between gap-3 text-sm text-muted">
          {preferences.syncSaves
            ? "Сохранения синхронизируются до и после игры."
            : "Синхронизация сохранений выключена."}
          <Button
            className="shrink-0"
            disabled={running || busy !== null}
            onClick={() => sync(false)}
          >
            Проверить
          </Button>
        </div>
      )}
      {game.external && (
        <p className="text-sm text-muted">
          Установлена через Epic Games Launcher: обновлять и удалять её нужно там.
        </p>
      )}
    </div>
  );
}
