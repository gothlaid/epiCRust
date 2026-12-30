import { Check, FileDown, FileUp, ImagePlus } from "lucide-react";
import { useState, type CSSProperties, type FormEvent } from "react";
import { backend } from "../backend";
import { ColorField } from "../components/ColorField";
import { Button, Switch, PageTitle, Section, Slider } from "../components/ui";
import { errorText, useNotify } from "../state/notifications";
import { useSettings } from "../state/settings";
import { themeVariables } from "../theme/apply";
import { accentColors, backgroundColors } from "../theme/colors";
import { presets } from "../theme/presets";
import type { Theme } from "../types";

const CSS_EXAMPLE = `/* Классы: .ec-sidebar, .ec-main, .ec-grid, .ec-card,
   .ec-game-panel, .ec-section, .ec-download, .ec-downloads, .ec-toast */
.ec-card:hover {
  transform: translateY(-4px);
}`;

export function AppearancePage() {
  const { theme, setTheme } = useSettings();
  const notify = useNotify();

  /** Any manual change turns a preset into the user's own theme. */
  const customise = (changes: Partial<Theme>) =>
    setTheme({ ...theme, id: "custom", name: "Своя тема", ...changes });

  /** A preset changes the colours but keeps the picture the user has chosen. */
  const selectPreset = (preset: Theme) => {
    const { background, bgBlur, cardOpacity } = theme;
    setTheme(background.kind === "none" ? preset : { ...preset, background, bgBlur, cardOpacity });
  };

  const importTheme = async () => {
    try {
      const imported = await backend.importTheme();
      if (!imported) return;
      setTheme(imported);
      notify(`Тема «${imported.name}» применена`);
    } catch (error) {
      notify(errorText(error));
    }
  };

  const exportTheme = async () => {
    try {
      if (await backend.exportTheme(theme)) notify("Тема сохранена в файл");
    } catch (error) {
      notify(errorText(error));
    }
  };

  return (
    <div className="flex max-w-4xl flex-col gap-5">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <PageTitle>Внешний вид</PageTitle>
        <div className="flex gap-2">
          <Button onClick={importTheme}>
            <FileUp size={16} aria-hidden />
            Импорт темы
          </Button>
          <Button onClick={exportTheme}>
            <FileDown size={16} aria-hidden />
            Экспорт темы
          </Button>
        </div>
      </div>

      <Section title="Готовые темы">
        <div className="grid grid-cols-[repeat(auto-fill,minmax(9rem,1fr))] gap-3">
          {presets.map((preset) => (
            <PresetButton
              key={preset.id}
              preset={preset}
              selected={preset.id === theme.id}
              onSelect={() => selectPreset(preset)}
            />
          ))}
        </div>
      </Section>

      <Section title="Цвета" hint="Цвет текста, панелей и границ подбирается под выбранный фон.">
        <div className="flex flex-wrap gap-8">
          <ColorField
            label="Акцент"
            value={theme.colors.accent}
            onChange={(accent) =>
              customise({ colors: { ...theme.colors, ...accentColors(accent) } })
            }
          />
          <ColorField
            label="Фон"
            value={theme.colors.bgBase}
            onChange={(base) =>
              customise({ colors: { ...theme.colors, ...backgroundColors(base) }, gradient: [] })
            }
          />
        </div>
      </Section>

      <BackgroundSection theme={theme} customise={customise} />
      <CustomCssSection />
    </div>
  );
}

function PresetButton({
  preset,
  selected,
  onSelect,
}: {
  preset: Theme;
  selected: boolean;
  onSelect(): void;
}) {
  return (
    <button
      type="button"
      aria-pressed={selected}
      onClick={onSelect}
      className="rounded-card border-2 border-transparent p-1.5 text-left text-sm font-medium transition-colors hover:border-line aria-pressed:border-accent"
    >
      {/* The preset's variables apply only inside this miniature. */}
      <span
        aria-hidden
        style={themeVariables(preset) as CSSProperties}
        className="flex h-20 gap-1.5 overflow-hidden rounded-inner border border-line bg-app bg-(image:--bg-image) p-1.5"
      >
        <span className="relative glass-flat w-1/4 rounded-inner" />
        <span className="flex flex-1 flex-col gap-1.5">
          <span className="h-1.5 w-2/3 rounded-control bg-fg" />
          <span className="h-1.5 w-1/2 rounded-control bg-muted" />
          <span className="relative glass-flat mt-auto flex h-8 items-end rounded-inner p-1.5">
            <span className="h-2 w-1/2 rounded-control bg-accent" />
          </span>
        </span>
      </span>
      <span className="mt-2 flex items-center justify-between px-1">
        {preset.name}
        {selected && <Check size={16} aria-hidden />}
      </span>
    </button>
  );
}

function BackgroundSection({
  theme,
  customise,
}: {
  theme: Theme;
  customise(changes: Partial<Theme>): void;
}) {
  const notify = useNotify();
  const { background } = theme;
  const [url, setUrl] = useState(background.kind === "url" ? background.url : "");

  /** Cards become see-through, otherwise they would hide a new picture. */
  const setBackground = (next: Theme["background"]) =>
    customise({
      background: next,
      cardOpacity:
        background.kind === "none" ? Math.min(theme.cardOpacity, 0.75) : theme.cardOpacity,
    });

  const pickFile = async () => {
    try {
      const file = await backend.pickBackground();
      if (file) setBackground({ kind: "file", file });
    } catch (error) {
      notify(errorText(error));
    }
  };

  const applyUrl = async (event: FormEvent) => {
    event.preventDefault();
    const address = url.trim();
    if (!address.startsWith("https://")) {
      notify("Адрес картинки должен начинаться с https://");
      return;
    }
    try {
      const image = new Image();
      image.src = address;
      await image.decode();
      setBackground({ kind: "url", url: address });
    } catch {
      notify("По этому адресу не удалось загрузить картинку");
    }
  };

  return (
    <Section title="Фон приложения">
      <div className="flex flex-wrap items-center gap-3">
        <Button onClick={pickFile}>
          <ImagePlus size={16} aria-hidden />
          Выбрать картинку
        </Button>
        <form onSubmit={applyUrl} className="flex min-w-72 flex-1 gap-2">
          <input
            type="text"
            inputMode="url"
            aria-label="Адрес картинки"
            placeholder="https://example.com/image.jpg"
            value={url}
            onChange={(event) => setUrl(event.target.value)}
            className="field min-w-0 flex-1 px-3 py-2 text-sm"
          />
          <Button type="submit" disabled={!url.trim()}>
            Применить
          </Button>
        </form>
        {background.kind !== "none" && (
          <Button onClick={() => customise({ background: { kind: "none" } })}>Убрать</Button>
        )}
      </div>
      <div className="mt-6 grid gap-6 sm:grid-cols-3">
        <Slider
          label="Размытие фона"
          value={theme.bgBlur}
          max={40}
          unit=" px"
          onChange={(bgBlur) => customise({ bgBlur })}
        />
        <Slider
          label="Непрозрачность карточек"
          value={Math.round(theme.cardOpacity * 100)}
          max={100}
          unit="%"
          onChange={(percent) => customise({ cardOpacity: percent / 100 })}
        />
        <Slider
          label="Скругление"
          value={theme.radius}
          max={28}
          unit=" px"
          onChange={(radius) => customise({ radius })}
        />
      </div>
    </Section>
  );
}

function CustomCssSection() {
  const { customCss, setCustomCss, preferences, setPreferences } = useSettings();

  return (
    <Section
      title="Свой CSS"
      hint="Применяется поверх темы сразу и сохраняется автоматически. Если интерфейс сломался, нажмите Ctrl+Shift+D, чтобы отключить свои стили. Правило @import не поддерживается."
    >
      <Switch
        label="Применять свой CSS"
        checked={preferences.customCssEnabled}
        onChange={(customCssEnabled) => setPreferences({ customCssEnabled })}
      />
      <textarea
        aria-label="Свой CSS"
        value={customCss}
        onChange={(event) => setCustomCss(event.target.value)}
        placeholder={CSS_EXAMPLE}
        rows={12}
        spellCheck={false}
        className="field mt-3 block w-full resize-y p-3 font-mono text-sm select-text"
      />
    </Section>
  );
}
