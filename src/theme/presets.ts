import type { Theme, ThemeColors } from "../types";

function preset(id: string, name: string, colors: ThemeColors, gradient: string[] = []): Theme {
  return {
    schemaVersion: 1,
    id,
    name,
    colors,
    gradient,
    background: { kind: "none" },
    cardOpacity: gradient.length > 0 ? 0.7 : 1,
    bgBlur: 0,
    radius: 10,
  };
}

export const presets: Theme[] = [
  preset("dark", "Dark", {
    bgBase: "#15171a",
    bgSurface: "#1d2024",
    bgElevated: "#282c32",
    textPrimary: "#eceef1",
    textMuted: "#9da4ae",
    accent: "#f08a4b",
    accentHover: "#f6a36f",
    borderColor: "#32373e",
  }),
  preset("amoled", "AMOLED", {
    bgBase: "#000000",
    bgSurface: "#0a0a0a",
    bgElevated: "#171717",
    textPrimary: "#f2f2f2",
    textMuted: "#9a9a9a",
    accent: "#3ecf8e",
    accentHover: "#66dca6",
    borderColor: "#262626",
  }),
  preset("nord", "Nord", {
    bgBase: "#2e3440",
    bgSurface: "#3b4252",
    bgElevated: "#434c5e",
    textPrimary: "#eceff4",
    textMuted: "#b9c2d0",
    accent: "#88c0d0",
    accentHover: "#a3d0dd",
    borderColor: "#566079",
  }),
  preset("midnight", "Midnight", {
    bgBase: "#0b1230",
    bgSurface: "#121b42",
    bgElevated: "#1b2757",
    textPrimary: "#e6ebff",
    textMuted: "#9caad8",
    accent: "#6f9bff",
    accentHover: "#91b2ff",
    borderColor: "#2a3a73",
  }),
  preset(
    "sunset",
    "Sunset",
    {
      bgBase: "#2b1226",
      bgSurface: "#34172d",
      bgElevated: "#4d2439",
      textPrimary: "#fff0e6",
      textMuted: "#e3beb2",
      accent: "#ffb057",
      accentHover: "#ffc27d",
      borderColor: "#71394b",
    },
    ["#33142f", "#662943", "#8a3b35"],
  ),
];

export const defaultTheme = presets[0];
