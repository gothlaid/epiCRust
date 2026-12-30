import type { Theme } from "../types";
import { isDark, textOn } from "./colors";

// Constructed sheets come after all other styles in the cascade and, unlike
// <style> elements, need no 'unsafe-inline' in the content security policy.
const themeSheet = new CSSStyleSheet();
const customSheet = new CSSStyleSheet();
document.adoptedStyleSheets = [themeSheet, customSheet];

function backgroundImage(theme: Theme, imageUrl: string | null): string {
  if (imageUrl) return `url("${imageUrl.replace(/["\\\s]/g, encodeURIComponent)}")`;
  if (theme.gradient.length > 1) return `linear-gradient(135deg, ${theme.gradient.join(", ")})`;
  return "none";
}

// Light on the edges of glass and the shadow under it.
const darkGlass = {
  "--glass-rim": "rgb(255 255 255 / 0.34)",
  "--glass-rim-soft": "rgb(255 255 255 / 0.09)",
  "--glass-sheen": "rgb(255 255 255 / 0.06)",
  "--glass-shadow": "rgb(0 0 0 / 0.32)",
};
const lightGlass = {
  "--glass-rim": "rgb(255 255 255 / 0.95)",
  "--glass-rim-soft": "rgb(0 0 0 / 0.1)",
  "--glass-sheen": "rgb(255 255 255 / 0.55)",
  "--glass-shadow": "rgb(0 0 0 / 0.14)",
};

/** All CSS variables of a theme. Components must not use any other colours. */
export function themeVariables(theme: Theme, imageUrl: string | null = null) {
  const { colors } = theme;
  const glass = isDark(colors.bgBase) ? darkGlass : lightGlass;
  return {
    "--bg-base": colors.bgBase,
    "--bg-surface": colors.bgSurface,
    "--bg-elevated": colors.bgElevated,
    "--text-primary": colors.textPrimary,
    "--text-muted": colors.textMuted,
    "--accent": colors.accent,
    "--accent-hover": colors.accentHover,
    "--accent-text": textOn(colors.accent),
    "--border-color": colors.borderColor,
    "--card-opacity": `${Math.round(theme.cardOpacity * 100)}%`,
    "--bg-blur": `${theme.bgBlur}px`,
    "--radius": `${theme.radius}px`,
    "--bg-image": backgroundImage(theme, imageUrl),
    "--bg-scrim": imageUrl ? "55%" : "0%",
    ...glass,
  };
}

export function applyTheme(theme: Theme, imageUrl: string | null) {
  const variables = Object.entries(themeVariables(theme, imageUrl))
    .map(([name, value]) => `${name}: ${value};`)
    .join(" ");
  const scheme = isDark(theme.colors.bgBase) ? "dark" : "light";
  themeSheet.replaceSync(`:root { color-scheme: ${scheme}; ${variables} }`);
}

export function applyCustomCss(css: string) {
  customSheet.replaceSync(css);
}
