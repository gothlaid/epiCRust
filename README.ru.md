<p align="center"><img src="docs/banner.ru.webp" alt="epiCRust – лёгкий лаунчер для вашей библиотеки Epic Games"></p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10-f08a4b?style=flat-square&labelColor=1b2027" alt="Windows 10">
  <img src="https://img.shields.io/badge/Tauri-2-f08a4b?style=flat-square&labelColor=1b2027&logo=tauri&logoColor=white" alt="Tauri 2">
  <img src="https://img.shields.io/badge/Rust-stable-f08a4b?style=flat-square&labelColor=1b2027&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/React-19-f08a4b?style=flat-square&labelColor=1b2027&logo=react&logoColor=white" alt="React 19">
</p>

<p align="center">
  Ставит, обновляет и запускает ваши игры из Epic.<br>
  Официальный Epic Games Launcher для этого не нужен.
</p>

<p align="center"><b><a href="https://github.com/gothlaid/epiCRust/releases/latest">Скачать для Windows</a></b></p>

<p align="center">
  <a href="#сравнение-с-epic-games-launcher">Сравнение</a> ·
  <a href="#что-умеет">Что умеет</a> ·
  <a href="#как-выглядит">Как выглядит</a> ·
  <a href="#запуск-из-исходников">Запуск</a> ·
  <a href="#частые-вопросы">Вопросы</a> ·
  <a href="docs/DEVELOPMENT.md">Разработчикам</a> ·
  <a href="README.md">English</a>
</p>

## Сравнение с Epic Games Launcher

<img src="docs/compare.ru.webp" alt="Запуск до экрана входа: 0,5 с против 7,6 с. Память в простое: 120 МБ против 421 МБ. Место на диске: 28 МБ против 1179 МБ.">

С открытой библиотекой на 128 игр epiCRust показывает её меньше чем через секунду после запуска и занимает 178 МБ памяти.

<details>
<summary>Все цифры и как измеряли</summary>

| | epiCRust | Epic Games Launcher | Разница |
| --- | --- | --- | --- |
| От запуска до экрана входа | **0,5 с** | 7,6 с | в 15 раз быстрее |
| То же, первый запуск в серии | **0,9 с** | 17,2 с | в 19 раз быстрее |
| До появления окна | **0,1 с** | 3,1 с | в 30 с лишним раз быстрее |
| Память в простое | **120 МБ** | 421 МБ | в 3,5 раза меньше |
| Место на диске | **28 МБ** | 1179 МБ | в 42 раза меньше |

- Один ноутбук: Intel Core i5-12450H, 16 ГБ памяти, SSD, Windows 10. На другом компьютере цифры будут другими.
- Оба лаунчера без входа в аккаунт. Время идёт от запуска программы до кадра, на котором появилась форма или кнопка входа. Форму Epic загружает из интернета, поэтому её время зависит и от связи.
- Время обычного запуска – медиана после первого запуска: пять запусков epiCRust и три Epic Games Launcher. Первый запуск в серии – по одному разу, компьютер перед ним не перезагружали.
- Память – сумма частной памяти всех процессов лаунчера, у epiCRust вместе с WebView2. Службы Epic Online Services, которые запускает Epic Games Launcher (ещё около 90 МБ), не учтены.
- WebView2, на котором работает интерфейс epiCRust, в размер не входит: в Windows он обычно уже есть.
- Скорость самих игр от лаунчера не зависит. Скорость загрузки игр не сравнивали.
- Замеры сделаны 31 декабря 2026 года на версии 0.1.0.

</details>

## Что умеет

- **Библиотека.** Показывает игры из Epic, ставит, обновляет, запускает и удаляет их вместе с дополнениями.
- **Загрузки.** Очередь с паузой. Загрузка продолжается после перезапуска.
- **Облачные сохранения.** Синхронизирует до и после игры. Спрашивает, если сохранения изменились и здесь, и в облаке.
- **Магазин.** Открывает магазин Epic прямо в своём окне.
- **Внешний вид.** Готовые темы, свои цвета и фон, прозрачное окно, свой CSS.
- **Языки.** Русский и английский.

## Как выглядит

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/game.webp" alt="Карточка игры"><p align="center">Карточка игры</p></td>
    <td width="50%"><img src="docs/screenshots/downloads.webp" alt="Очередь загрузок"><p align="center">Загрузки</p></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/themes.webp" alt="Настройка внешнего вида"><p align="center">Внешний вид</p></td>
    <td><img src="docs/screenshots/library-sunset.webp" alt="Библиотека в теме Sunset"><p align="center">Тема Sunset</p></td>
  </tr>
</table>

<sub>Загрузки и список установленных игр на скриншотах показаны для примера. Обложки принадлежат издателям игр.</sub>

## Запуск из исходников

Нужны Node.js 22+, стабильный Rust и [системные зависимости Tauri](https://v2.tauri.app/start/prerequisites/).

```sh
npm install
npm run tauri dev     # запустить приложение
npm run installer     # собрать установщик
```

Проверки, структура проекта, темы и работа с Epic описаны в [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

## Частые вопросы

<details>
<summary><b>Нужен ли установленный Epic Games Launcher?</b></summary>

Нет. Нужен только аккаунт Epic: войти надо один раз, прямо в epiCRust. Если официальный лаунчер установлен, его игры тоже появятся в библиотеке.

</details>

<details>
<summary><b>Что не работает?</b></summary>

Игры, которые Epic запускает через лаунчеры EA и Ubisoft. Дополнения и облачные сохранения пока проверены только на тестовых данных.

</details>

<details>
<summary><b>Почему Windows предупреждает о неизвестном издателе?</b></summary>

Установщик пока не подписан сертификатом. Нажмите «Подробнее», затем «Выполнить в любом случае».

</details>

<details>
<summary><b>На каких системах работает?</b></summary>

Проверено на Windows 10. Код рассчитан на Windows 11, macOS и Linux, но там его ещё не проверяли.

</details>

## Авторы

<table>
  <tr>
    <td align="center"><a href="https://github.com/gothlaid"><img src="https://github.com/gothlaid.png?size=160" width="80" alt=""><br><b>gothlaid</b></a></td>
    <td align="center"><a href="https://github.com/rahatkenzhebekov"><img src="https://github.com/rahatkenzhebekov.png?size=160" width="80" alt=""><br><b>rahatkenzhebekov</b></a></td>
  </tr>
</table>

## Подпись и приватность

Релизы пока не подписаны. Кто разрешает выпуск и что подписывается, написано в [правилах подписи](docs/CODE_SIGNING.md). Что приложение отправляет и хранит, написано в [политике приватности](docs/PRIVACY.md). Обе страницы на английском.

## Лицензия

Copyright (C) 2026 gothlaid и rahatkenzhebekov. epiCRust – свободная программа под [GNU General Public License v3.0](LICENSE): её можно использовать, менять и распространять, но распространяемые версии должны оставаться открытыми под той же лицензией.

Вход, список, установка и запуск игр работают через [legendary](https://github.com/legendary-gl/legendary) (GPL-3.0). Лицензии остальных библиотек лежат в папке `licenses` установленной программы.

<sub>epiCRust – неофициальный проект, он не связан с Epic Games и не одобрен ею. Epic Games и Epic Games Launcher – товарные знаки Epic Games, Inc.</sub>
