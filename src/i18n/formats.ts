interface Units {
  mb: string;
  gb: string;
  mbPerSecond: string;
  minutes: string;
  hours: string;
  underMinute: string;
}

export function createFormats(locale: string, units: Units) {
  const number = new Intl.NumberFormat(locale, { maximumFractionDigits: 1 });
  const dateTime = new Intl.DateTimeFormat(locale, { dateStyle: "long", timeStyle: "short" });

  return {
    size: (megabytes: number) =>
      megabytes < 1000
        ? `${Math.round(megabytes)} ${units.mb}`
        : `${number.format(megabytes / 1000)} ${units.gb}`,
    speed: (megabytes: number) => `${number.format(megabytes)} ${units.mbPerSecond}`,
    duration(seconds: number) {
      if (seconds < 60) return units.underMinute;
      const minutes = Math.round(seconds / 60);
      if (minutes < 60) return `${minutes} ${units.minutes}`;
      return `${Math.floor(minutes / 60)} ${units.hours} ${minutes % 60} ${units.minutes}`;
    },
    hoursPlayed: (minutes: number) =>
      minutes < 60
        ? `${minutes} ${units.minutes}`
        : `${number.format(Math.round(minutes / 60))} ${units.hours}`,
    time: (seconds: number) => dateTime.format(seconds * 1000),
    percent: (fraction: number) => `${Math.floor(fraction * 100)}%`,
  };
}
