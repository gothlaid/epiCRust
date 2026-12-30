import { PageTitle, Section, Select, Slider, Switch } from "../components/ui";
import { useSettings } from "../state/settings";
import { filterLabels, sortLabels } from "./LibraryPage";

export function SettingsPage() {
  const { preferences, setPreferences } = useSettings();

  return (
    <div className="flex max-w-3xl flex-col gap-5">
      <PageTitle>Настройки</PageTitle>
      <Section
        title="Прозрачное окно"
        hint="Сквозь весь лаунчер виден рабочий стол, размытый как матовое стекло. Чем плотнее стекло, тем легче читать текст. Фоновая картинка темы в этом режиме скрыта."
      >
        <div className="flex flex-col gap-5">
          <Switch
            label="Сделать весь лаунчер прозрачным"
            checked={preferences.glassWindow}
            onChange={(glassWindow) => setPreferences({ glassWindow })}
          />
          {preferences.glassWindow && (
            <Slider
              label="Плотность стекла"
              min={30}
              max={90}
              value={preferences.glassTint}
              unit="%"
              onChange={(glassTint) => setPreferences({ glassTint })}
            />
          )}
        </div>
      </Section>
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
        <Switch
          label="Отключить анимацию интерфейса"
          checked={preferences.reduceMotion}
          onChange={(reduceMotion) => setPreferences({ reduceMotion })}
        />
      </Section>
    </div>
  );
}
