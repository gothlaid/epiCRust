import type { DownloadStage } from "../types";

export const stageLabels: Record<DownloadStage, string> = {
  queued: "В очереди",
  preparing: "Подготовка",
  downloading: "Загружается",
  finishing: "Настройка игры",
  paused: "На паузе",
  failed: "Ошибка",
};
