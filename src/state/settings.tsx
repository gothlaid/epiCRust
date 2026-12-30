import {
  createContext,
  use,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from "react";
import { backend } from "../backend";
import { texts } from "../i18n";
import { applyCustomCss, applyTheme } from "../theme/apply";
import { defaultTheme, refreshPreset } from "../theme/presets";
import type { Preferences, Profile, Settings, Theme } from "../types";
import { errorText, useNotify } from "./notifications";
import { createSaver } from "./saver";

interface SettingsContextValue extends Omit<Settings, "theme"> {
  theme: Theme;
  setTheme(theme: Theme): void;
  setPreferences(changes: Partial<Preferences>): void;
  setCustomCss(css: string): void;
  /** Rejects if the profile could not be saved. */
  saveProfile(profile: Profile): Promise<void>;
}

const SettingsContext = createContext<SettingsContextValue | null>(null);

export function useSettings() {
  const value = use(SettingsContext);
  if (!value) throw new Error("useSettings must be used inside SettingsProvider");
  return value;
}

/** The texts of the interface in the language of the user. */
export const useText = () => texts[useSettings().preferences.language];

export function SettingsProvider({
  initial,
  children,
}: {
  initial: Settings;
  children: ReactNode;
}) {
  const notify = useNotify();
  const [theme, setTheme] = useState(() =>
    initial.theme ? refreshPreset(initial.theme) : defaultTheme,
  );
  const [preferences, setPreferences] = useState(initial.preferences);
  const [profile, setProfile] = useState(initial.profile);
  const [customCss, setCustomCss] = useState(initial.customCss);
  const { backgroundsDir, defaultGamesDir } = initial;

  const { language } = preferences;
  const latestLanguage = useRef(language);
  useLayoutEffect(() => {
    latestLanguage.current = language;
    document.documentElement.lang = language;
  }, [language]);

  const savers = useMemo(() => {
    const onError = (error: unknown) =>
      notify(`${texts[latestLanguage.current].notSaved} ${errorText(error)}`);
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

  const { glassWindow, glassTint } = preferences;
  useEffect(() => {
    const root = document.documentElement;
    let current = true;
    if (!glassWindow) root.removeAttribute("data-glass-window");
    backend
      .setWindowGlass(glassWindow)
      // Without the system effect the window must stay opaque.
      .then(() => current && root.toggleAttribute("data-glass-window", glassWindow))
      .catch((error) => notify(errorText(error)));
    return () => {
      current = false;
    };
  }, [glassWindow, notify]);

  useLayoutEffect(() => {
    document.documentElement.style.setProperty("--glass-tint", `${glassTint}%`);
  }, [glassTint]);

  const value = useMemo<SettingsContextValue>(
    () => ({
      theme,
      preferences,
      profile,
      customCss,
      backgroundsDir,
      defaultGamesDir,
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
      async saveProfile(next) {
        await backend.saveProfile(next);
        setProfile(next);
      },
    }),
    [theme, preferences, profile, customCss, backgroundsDir, defaultGamesDir, savers],
  );

  // A way back when custom CSS has hidden the interface.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (!event.ctrlKey || !event.shiftKey || event.code !== "KeyD") return;
      event.preventDefault();
      const enabled = !value.preferences.customCssEnabled;
      value.setPreferences({ customCssEnabled: enabled });
      notify(enabled ? texts[language].customCssOn : texts[language].customCssOff);
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [value, notify, language]);

  return <SettingsContext value={value}>{children}</SettingsContext>;
}
