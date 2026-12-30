import { backend } from "../backend";
import { Button, PageTitle, Section, Select, Slider, Switch } from "../components/ui";
import { errorText, useNotify } from "../state/notifications";
import { languageNames } from "../i18n";
import { useSettings, useText } from "../state/settings";

export function SettingsPage() {
  const { preferences, setPreferences, defaultGamesDir } = useSettings();
  const t = useText();
  const notify = useNotify();

  const pickGamesDir = async () => {
    try {
      const gamesDir = await backend.pickGamesDir();
      if (gamesDir) setPreferences({ gamesDir });
    } catch (error) {
      notify(errorText(error));
    }
  };

  return (
    <div className="flex max-w-3xl flex-col gap-5">
      <PageTitle>{t.pages.settings}</PageTitle>
      <Section title={t.language} hint={t.languageHint}>
        <Select
          label={t.interfaceLanguage}
          value={preferences.language}
          options={languageNames}
          onChange={(language) => setPreferences({ language })}
        />
      </Section>
      <Section title={t.glassWindow} hint={t.glassWindowHint}>
        <div className="flex flex-col gap-5">
          <Switch
            label={t.glassWindowOn}
            checked={preferences.glassWindow}
            onChange={(glassWindow) => setPreferences({ glassWindow })}
          />
          {preferences.glassWindow && (
            <Slider
              label={t.glassTint}
              min={30}
              max={90}
              value={preferences.glassTint}
              unit="%"
              onChange={(glassTint) => setPreferences({ glassTint })}
            />
          )}
        </div>
      </Section>
      <Section title={t.gamesFolder} hint={t.gamesFolderHint}>
        <div className="flex flex-wrap items-center gap-3 text-sm">
          <span className="min-w-0 flex-1 break-all select-text">
            {preferences.gamesDir ?? defaultGamesDir}
          </span>
          {preferences.gamesDir && (
            <Button onClick={() => setPreferences({ gamesDir: null })}>{t.defaultFolder}</Button>
          )}
          <Button onClick={pickGamesDir}>{t.choose}</Button>
        </div>
      </Section>
      <Section title={t.cloudSavesTitle} hint={t.cloudSavesHint}>
        <Switch
          label={t.cloudSavesOn}
          checked={preferences.syncSaves}
          onChange={(syncSaves) => setPreferences({ syncSaves })}
        />
      </Section>
      <Section title={t.pages.library} hint={t.libraryHint}>
        <div className="flex flex-wrap gap-5">
          <Select
            label={t.games}
            value={preferences.defaultFilter}
            options={t.filters}
            onChange={(defaultFilter) => setPreferences({ defaultFilter })}
          />
          <Select
            label={t.sorting}
            value={preferences.defaultSort}
            options={t.sorts}
            onChange={(defaultSort) => setPreferences({ defaultSort })}
          />
        </div>
      </Section>
      <Section title={t.animation}>
        <Switch
          label={t.reduceMotion}
          checked={preferences.reduceMotion}
          onChange={(reduceMotion) => setPreferences({ reduceMotion })}
        />
      </Section>
    </div>
  );
}
