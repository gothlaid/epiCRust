import { Checkbox, PageTitle, Section, Select } from "../components/ui";
import { useSettings } from "../state/settings";
import { filterLabels, sortLabels } from "./LibraryPage";

export function SettingsPage() {
  const { preferences, setPreferences } = useSettings();

  return (
    <div className="flex max-w-3xl flex-col gap-5">
      <PageTitle>Настройки</PageTitle>
      <Section title="Библиотека" hint="Что показывать при открытии раздела.">
        <div className="flex flex-wrap gap-5">
          <Select
            label="Игры"
            value={preferences.defaultFilter}
            options={filterLabels}
            onChange={(defaultFilter) => setPreferences({ defaultFilter })}
          />
          <Select
            label="Сортировка"
            value={preferences.defaultSort}
            options={sortLabels}
            onChange={(defaultSort) => setPreferences({ defaultSort })}
          />
        </div>
      </Section>
      <Section title="Анимация">
        <Checkbox
          label="Отключить анимацию интерфейса"
          checked={preferences.reduceMotion}
          onChange={(reduceMotion) => setPreferences({ reduceMotion })}
        />
      </Section>
    </div>
  );
}
