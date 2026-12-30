# epiCRust

Кроссплатформенный лаунчер для библиотеки Epic Games на Tauri v2, React, TypeScript и Tailwind CSS. Вход и список игр работают через [legendary](https://github.com/legendary-gl/legendary), установка и запуск игр ещё не готовы.

## Запуск

Нужны Node.js 22+, стабильный Rust и [системные зависимости Tauri](https://v2.tauri.app/start/prerequisites/). На Windows это Microsoft C++ Build Tools с компонентом «Разработка классических приложений на C++».

```sh
npm install
npm run tauri dev     # приложение
npm run dev           # только интерфейс, http://localhost:1420
npm run tauri build   # установщик
```

`tauri dev` и `tauri build` сами скачивают legendary в `src-tauri/binaries` и сверяют контрольную сумму. Если сначала нужен `cargo check`, выполните `npm run fetch:legendary`.

В браузере вместо Rust работает замена на `localStorage` с вымышленными играми, поэтому интерфейс можно менять без Rust.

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
  api/        трейт EpicClient, клиент legendary, игры из Epic Games Launcher
  library/    типы игр и локальный кэш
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
| `--glass-rim`, `--glass-rim-soft`, `--glass-sheen`, `--glass-shadow` | края, блик и тень стекла |
| `--glass-tint` | плотность стекла в прозрачном окне |
| `--bg-image`, `--bg-scrim` | фоновая картинка или градиент и затемнение поверх картинки |

Свой CSS применяется последним. Для него есть постоянные классы: `.ec-sidebar`, `.ec-main`, `.ec-grid`, `.ec-card`, `.ec-game-panel`, `.ec-section`, `.ec-download`, `.ec-downloads`, `.ec-toast`, `.ec-profile`, `.ec-profile-dialog`. Ctrl+Shift+D отключает свой CSS, если он сломал интерфейс.

При экспорте локальная фоновая картинка записывается внутрь JSON-файла темы, поэтому тему можно передать другому человеку.

## Epic Games

- **Вход.** Сайт Epic открывается в обычном браузере и выдаёт одноразовый код, legendary меняет его на сессию. Пароль в приложение не попадает. Сессия хранится без шифрования в папке данных приложения (`legendary/user.json`), поэтому этот файл нельзя никому отдавать.
- **Библиотека.** Список игр кэшируется, при запуске показывается сразу и обновляется в фоне. Время в игре и жанры legendary не сообщает.
- **Установленные игры** определяются по файлам Epic Games Launcher, пока только на Windows.
- **Дальше.** Установка и запуск: методы добавляются в `EpicClient` (`src-tauri/src/api/mod.rs`), имитация загрузок в `src/state/library.tsx` заменяется событиями из Rust.

legendary распространяется под GPL-3.0 и запускается отдельной программой. Текст лицензии лежит в `src-tauri/licenses` и попадает в установщик.

## Прозрачное окно и профиль

Прозрачное окно включается в «Настройках». Размытие рабочего стола делает система: Blur на Windows 10, Acrylic на Windows 11, vibrancy на macOS (`src-tauri/src/window.rs`). На Linux окно прозрачное, но без размытия. Рамки окна у приложения свои, кроме macOS: там настройки окна лежат в `tauri.macos.conf.json`.

Имя и аватарка хранятся в `profile.json` в папке настроек и никуда не отправляются. Чтобы их видели другие, нужен сервер с учётными записями.
