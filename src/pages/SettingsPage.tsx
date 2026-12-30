import { backend } from "../backend";
import { Button, PageTitle, Section, Select, Slider, Switch } from "../components/ui";
import { errorText, useNotify } from "../state/notifications";
import { useSettings } from "../state/settings";
import { filterLabels, sortLabels } from "./LibraryPage";

export function SettingsPage() {
  const { preferences, setPreferences, defaultGamesDir } = useSettings();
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
      <Section
        title="Папка для игр"
        hint="Сюда ставятся новые игры. Уже установленные остаются на месте."
      >
        <div className="flex flex-wrap items-center gap-3 text-sm">
          <span className="min-w-0 flex-1 break-all select-text">
            {preferences.gamesDir ?? defaultGamesDir}
          </span>
          {preferences.gamesDir && (
            <Button onClick={() => setPreferences({ gamesDir: null })}>Вернуть обычную</Button>
          )}
          <Button onClick={pickGamesDir}>Выбрать</Button>
        </div>
      </Section>
      <Section
        title="Облачные сохранения"
        hint="Работает в играх, которые хранят сохранения в облаке Epic. Не закрывайте лаунчер раньше игры, иначе новые сохранения отправятся только при следующем запуске."
      >
        <Switch
          label="Синхронизировать до и после игры"
          checked={preferences.syncSaves}
          onChange={(syncSaves) => setPreferences({ syncSaves })}
        />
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
