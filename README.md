<p align="center"><img src="docs/banner.webp" alt="epiCRust – a lightweight launcher for your Epic Games library"></p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10-f08a4b?style=flat-square&labelColor=1b2027" alt="Windows 10">
  <img src="https://img.shields.io/badge/Tauri-2-f08a4b?style=flat-square&labelColor=1b2027&logo=tauri&logoColor=white" alt="Tauri 2">
  <img src="https://img.shields.io/badge/Rust-stable-f08a4b?style=flat-square&labelColor=1b2027&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/React-19-f08a4b?style=flat-square&labelColor=1b2027&logo=react&logoColor=white" alt="React 19">
</p>

<p align="center">
  Installs, updates and runs your Epic games.<br>
  The official Epic Games Launcher is not required.
</p>

<p align="center"><b><a href="https://github.com/gothlaid/epiCRust/releases/latest">Download for Windows</a></b></p>

<p align="center">
  <a href="#compared-with-epic-games-launcher">Comparison</a> ·
  <a href="#features">Features</a> ·
  <a href="#screenshots">Screenshots</a> ·
  <a href="#install">Install</a> ·
  <a href="#questions">Questions</a> ·
  <a href="README.ru.md">Русский</a>
</p>

## Compared with Epic Games Launcher

<img src="docs/compare.webp" alt="Launch to sign-in screen: 0.5 s against 7.6 s. Memory when idle: 120 MB against 421 MB. Disk space: 28 MB against 1179 MB.">

With a library of 128 games, epiCRust shows it less than a second after launch and uses 178 MB of memory.

<details>
<summary>All the numbers and how they were measured</summary>

| | epiCRust | Epic Games Launcher | Difference |
| --- | --- | --- | --- |
| Launch to sign-in screen | **0.5 s** | 7.6 s | 15× faster |
| Same, first launch in the series | **0.9 s** | 17.2 s | 19× faster |
| Until the window appears | **0.1 s** | 3.1 s | over 30× faster |
| Memory when idle | **120 MB** | 421 MB | 3.5× less |
| Disk space | **28 MB** | 1179 MB | 42× less |

- One laptop: Intel Core i5-12450H, 16 GB of memory, SSD, Windows 10. Another computer will give different numbers.
- Both launchers were signed out. The time runs from starting the program to the frame where the sign-in form or button appears. Epic loads its form from the internet, so its time also depends on the connection.
- The usual launch time is the median after the first launch: five launches of epiCRust and three of Epic Games Launcher. The first launch in the series was measured once for each, without restarting the computer before it.
- Memory is the total private memory of all the launcher's processes, including WebView2 for epiCRust. Epic Online Services, which Epic Games Launcher starts (about 90 MB more), are not counted.
- WebView2, which draws the epiCRust interface, is not included in the size: Windows usually has it already.
- The launcher does not affect how fast the games themselves run. Game download speed was not compared.
- Measured on December 31, 2026 with version 0.1.0.

</details>

## Features

- **Library.** Shows your Epic games, and installs, updates, runs and removes them together with their add-ons.
- **Downloads.** A queue with pause. Downloads continue after a restart.
- **Cloud saves.** Syncs before and after you play. Asks you if the saves changed both on this computer and in the cloud.
- **Store.** Opens the Epic store right in its own window.
- **Appearance.** Ready-made themes, your own colors and background, a transparent window, custom CSS.
- **Languages.** English and Russian.

## Screenshots

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/game.webp" alt="Game page"><p align="center">Game page</p></td>
    <td width="50%"><img src="docs/screenshots/downloads.webp" alt="Download queue"><p align="center">Downloads</p></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/themes.webp" alt="Appearance settings"><p align="center">Appearance</p></td>
    <td><img src="docs/screenshots/library-sunset.webp" alt="Library in the Sunset theme"><p align="center">Sunset theme</p></td>
  </tr>
</table>

<sub>The downloads and the list of installed games in the screenshots are examples. Cover art belongs to the publishers of the games.</sub>

## Install

Download the installer from the [latest release](https://github.com/gothlaid/epiCRust/releases/latest) and run it. It does not need administrator rights.

The installer is not signed with a certificate yet, so Windows may warn you about an unknown publisher. To continue, choose "More info", then "Run anyway".

<details>
<summary>Run from source</summary>

You need Node.js 22+, stable Rust and the [Tauri system dependencies](https://v2.tauri.app/start/prerequisites/).

```sh
npm install
npm run tauri dev     # run the app
npm run installer     # build the installer
```

The checks, project structure, themes and the Epic integration are described in [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) (in Russian).

</details>

## Questions

<details>
<summary><b>Do I need Epic Games Launcher installed?</b></summary>

No. You only need an Epic account: you sign in once, right in epiCRust. If the official launcher is installed, its games appear in the library too.

</details>

<details>
<summary><b>What does not work?</b></summary>

Games that Epic runs through the EA and Ubisoft launchers. Add-ons and cloud saves have only been tested with test data so far.

</details>

<details>
<summary><b>Which systems does it run on?</b></summary>

It has been tested on Windows 10. The code is written for Windows 11, macOS and Linux too, but has not been tested there yet.

</details>

## Authors

<table>
  <tr>
    <td align="center"><a href="https://github.com/gothlaid"><img src="https://github.com/gothlaid.png?size=160" width="80" alt=""><br><b>gothlaid</b></a></td>
    <td align="center"><a href="https://github.com/rahatkenzhebekov"><img src="https://github.com/rahatkenzhebekov.png?size=160" width="80" alt=""><br><b>rahatkenzhebekov</b></a></td>
  </tr>
</table>

## Code signing policy

Releases are not signed yet. Who may approve releases and what gets signed is described in the [code signing policy](docs/CODE_SIGNING.md). What the app sends and stores is described in the [privacy policy](docs/PRIVACY.md).

## License

Copyright (C) 2026 gothlaid and rahatkenzhebekov. epiCRust is free software under the [GNU General Public License v3.0](LICENSE): you may use, change and share it, but versions you share must stay open under the same license.

Sign-in, the game list, installing and running games work through [legendary](https://github.com/legendary-gl/legendary) (GPL-3.0). The licenses of the other libraries are in the `licenses` folder of the installed app.

<sub>epiCRust is an unofficial project. It is not affiliated with or endorsed by Epic Games. Epic Games and Epic Games Launcher are trademarks of Epic Games, Inc.</sub>
