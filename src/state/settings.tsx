import {
  createContext,
  use,
  useEffect,
  useLayoutEffect,
  useMemo,
  useState,
  type ReactNode,
} from "react";
import { backend } from "../backend";
import { applyCustomCss, applyTheme } from "../theme/apply";
import { defaultTheme } from "../theme/presets";
import type { Preferences, Settings, Theme } from "../types";
import { errorText, useNotify } from "./notifications";
import { createSaver } from "./saver";

interface SettingsContextValue extends Omit<Settings, "theme"> {
  theme: Theme;
  setTheme(theme: Theme): void;
  setPreferences(changes: Partial<Preferences>): void;
  setCustomCss(css: string): void;
}

const SettingsContext = createContext<SettingsContextValue | null>(null);

export function useSettings() {
  const value = use(SettingsContext);
  if (!value) throw new Error("useSettings must be used inside SettingsProvider");
  return value;
}

export function SettingsProvider({ initial, children }: { initial: Settings; children: ReactNode }) {
  const notify = useNotify();
  const [theme, setTheme] = useState(initial.theme ?? defaultTheme);
  const [preferences, setPreferences] = useState(initial.preferences);
  const [customCss, setCustomCss] = useState(initial.customCss);
  const { backgroundsDir } = initial;

  const savers = useMemo(() => {
    const onError = (error: unknown) => notify(`Не удалось сохранить: ${errorText(error)}`);
    return {
      theme: createSaver(backend.saveTheme, onError),
      preferences: createSaver(backend.savePreferences, onError),
      css: createSaver(backend.saveCustomCss, onError),
    };
  }, [notify]);

  useLayoutEffect(() => {
    const { background } = theme;
    const url =
      background.kind === "url"
        ? background.url
        : background.kind === "file"
          ? backend.backgroundUrl(backgroundsDir, background.file)
          : null;
    applyTheme(theme, url);
  }, [theme, backgroundsDir]);

  useLayoutEffect(() => {
    applyCustomCss(preferences.customCssEnabled ? customCss : "");
  }, [customCss, preferences.customCssEnabled]);

  useLayoutEffect(() => {
    document.documentElement.toggleAttribute("data-reduce-motion", preferences.reduceMotion);
  }, [preferences.reduceMotion]);

  const value = useMemo<SettingsContextValue>(
    () => ({
      theme,
      preferences,
      customCss,
      backgroundsDir,
      setTheme(next) {
        setTheme(next);
        savers.theme(next);
      },
      setPreferences(changes) {
        const next = { ...preferences, ...changes };
        setPreferences(next);
        savers.preferences(next);
      },
      setCustomCss(css) {
        setCustomCss(css);
        savers.css(css);
      },
    }),
    [theme, preferences, customCss, backgroundsDir, savers],
  );

  // A way back when custom CSS has hidden the interface.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (!event.ctrlKey || !event.shiftKey || event.code !== "KeyD") return;
      event.preventDefault();
      const enabled = !value.preferences.customCssEnabled;
      value.setPreferences({ customCssEnabled: enabled });
      notify(enabled ? "Свой CSS включён" : "Свой CSS отключён");
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [value, notify]);

  return <SettingsContext value={value}>{children}</SettingsContext>;
}
