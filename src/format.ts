const number = new Intl.NumberFormat("ru", { maximumFractionDigits: 1 });

export const formatSize = (megabytes: number) => `${number.format(megabytes / 1000)} ГБ`;

export function formatPlaytime(minutes: number): string {
  if (minutes === 0) return "Ещё не запускалась";
  return minutes < 60 ? `${minutes} мин` : `${number.format(Math.round(minutes / 60))} ч`;
}

export const formatPercent = (fraction: number) => `${Math.floor(fraction * 100)}%`;
