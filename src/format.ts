const number = new Intl.NumberFormat("ru", { maximumFractionDigits: 1 });

export const formatSize = (megabytes: number) =>
  megabytes < 1000 ? `${Math.round(megabytes)} МБ` : `${number.format(megabytes / 1000)} ГБ`;

export const formatSpeed = (megabytes: number) => `${number.format(megabytes)} МБ/с`;

export function formatDuration(seconds: number): string {
  if (seconds < 60) return "меньше минуты";
  const minutes = Math.round(seconds / 60);
  if (minutes < 60) return `${minutes} мин`;
  return `${Math.floor(minutes / 60)} ч ${minutes % 60} мин`;
}

export function formatPlaytime(minutes: number): string {
  if (minutes === 0) return "Ещё не запускалась";
  return minutes < 60 ? `${minutes} мин` : `${number.format(Math.round(minutes / 60))} ч`;
}

const dateTime = new Intl.DateTimeFormat("ru", { dateStyle: "long", timeStyle: "short" });

export const formatTime = (seconds: number) => dateTime.format(seconds * 1000);

const day = new Intl.DateTimeFormat("ru", {
  day: "numeric",
  month: "long",
  hour: "2-digit",
  minute: "2-digit",
});

export const formatDay = (iso: string) => day.format(new Date(iso));

export const formatPercent = (fraction: number) => `${Math.floor(fraction * 100)}%`;
