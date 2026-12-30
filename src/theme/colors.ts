import type { ThemeColors } from "../types";

type Rgb = [number, number, number];

const BLACK = "#000000";
const WHITE = "#ffffff";
const INK = "#15171a";

export const isHex = (value: string) => /^#[0-9a-f]{6}$/i.test(value);

const parse = (hex: string): Rgb => [
  parseInt(hex.slice(1, 3), 16),
  parseInt(hex.slice(3, 5), 16),
  parseInt(hex.slice(5, 7), 16),
];

/** Mixes `amount` (0 to 1) of `b` into `a`. */
export function mix(a: string, b: string, amount: number): string {
  const to = parse(b);
  const channels = parse(a).map((from, i) => Math.round(from + (to[i] - from) * amount));
  return `#${channels.map((c) => c.toString(16).padStart(2, "0")).join("")}`;
}

function luminance(hex: string): number {
  const [r, g, b] = parse(hex).map((c) => {
    const s = c / 255;
    return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(a: string, b: string): number {
  const [low, high] = [luminance(a), luminance(b)].sort((x, y) => x - y);
  return (high + 0.05) / (low + 0.05);
}

/** Dark or light text, whichever reads better on `background`. */
export const textOn = (background: string) =>
  contrast(background, WHITE) >= contrast(background, INK) ? WHITE : INK;

export const isDark = (background: string) => textOn(background) === WHITE;

export const accentColors = (accent: string): Pick<ThemeColors, "accent" | "accentHover"> => ({
  accent,
  accentHover: mix(accent, isDark(accent) ? WHITE : BLACK, 0.14),
});

/** Builds matching surfaces, borders and text for any background colour. */
export function backgroundColors(base: string): Omit<ThemeColors, "accent" | "accentHover"> {
  const text = textOn(base);
  return {
    bgBase: base,
    bgSurface: mix(base, isDark(base) ? WHITE : BLACK, 0.04),
    bgElevated: mix(base, isDark(base) ? WHITE : BLACK, 0.08),
    borderColor: mix(base, isDark(base) ? WHITE : BLACK, 0.16),
    textPrimary: text,
    textMuted: mix(text, base, 0.25),
  };
}
