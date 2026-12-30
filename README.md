# epiCRust

Скелет кроссплатформенного лаунчера игр на Tauri v2, React, TypeScript и Tailwind CSS. Данные об играх и загрузки пока имитируются.

## Запуск

Нужны Node.js 22+, стабильный Rust и [системные зависимости Tauri](https://v2.tauri.app/start/prerequisites/). На Windows это Microsoft C++ Build Tools с компонентом «Разработка классических приложений на C++».

```sh
npm install
npm run tauri dev     # приложение
npm run dev           # только интерфейс, http://localhost:1420
npm run tauri build   # установщик
```

В браузере вместо Rust работает замена на `localStorage`, поэтому интерфейс можно менять без Rust.

На Windows держите проект в папке с коротким путём: сборка Rust создаёт глубоко вложенные файлы и может упереться в ограничение в 260 символов. Если путь длинный, задайте короткий каталог сборки: `$env:CARGO_TARGET_DIR = "C:\epicrust-target"`.

Проверки:

```sh
npm run build         # цвета, типы, сборка
cd src-tauri
cargo check
cargo test
```

## Структура

```
src-tauri/src/
  api/        трейт EpicClient и клиент с мок-данными (mock_library.json)
  library/    типы игр, статусы установки, локальный кэш
  config/     настройки, тема, свой CSS и фоновые картинки на диске
  commands.rs команды для фронтенда
src/
  backend/    вызовы команд Tauri и замена для браузера
  theme/      пресеты, расчёт цветов, применение CSS-переменных
  state/      настройки, библиотека и загрузки, уведомления
  components/ общие элементы интерфейса
  pages/      разделы приложения
```

## Темы

Цвета заданы только в `src/theme`. Компоненты берут их из CSS-переменных через утилиты Tailwind (`bg-surface`, `text-muted`, `border-line`); стандартная палитра Tailwind отключена. `npm run check:colors` останавливает сборку, если цвет записан прямо в компоненте.

| Переменная | Назначение |
| --- | --- |
| `--bg-base`, `--bg-surface`, `--bg-elevated` | фон окна, панелей и элементов на них |
| `--text-primary`, `--text-muted` | основной и второстепенный текст |
| `--accent`, `--accent-hover`, `--accent-text` | акцент и текст на нём |
| `--border-color` | границы |
| `--card-opacity`, `--bg-blur`, `--radius` | непрозрачность карточек, размытие фона, скругление |
| `--bg-image`, `--bg-scrim` | фоновая картинка или градиент и затемнение поверх картинки |

Свой CSS применяется последним. Для него есть постоянные классы: `.ec-sidebar`, `.ec-main`, `.ec-grid`, `.ec-card`, `.ec-game-panel`, `.ec-section`, `.ec-download`, `.ec-downloads`, `.ec-toast`. Ctrl+Shift+D отключает свой CSS, если он сломал интерфейс.

При экспорте локальная фоновая картинка записывается внутрь JSON-файла темы, поэтому тему можно передать другому человеку.

## Подключение Epic Games

Реализуйте трейт `EpicClient` из `src-tauri/src/api/mod.rs` и замените `MockEpicClient` в `lib.rs`. Команды и интерфейс менять не придётся. Загрузки сейчас имитирует `src/state/library.tsx`: их нужно будет перенести в Rust.
