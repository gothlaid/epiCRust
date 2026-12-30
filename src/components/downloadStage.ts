import type { DownloadStage } from "../types";

export const stageLabels: Record<DownloadStage, string> = {
  queued: "В очереди",
  preparing: "Подготовка",
  downloading: "Загружается",
  finishing: "Завершение установки",
  paused: "На паузе",
  failed: "Ошибка",
};
