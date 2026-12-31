# Privacy policy

epiCRust has no servers of its own. It has no analytics, no advertising and no crash reports, and its authors receive no data from it.

## What it connects to

| Service | When | What is sent |
| --- | --- | --- |
| **Epic Games** | When you sign in, and when the app loads your library, covers and the store, or installs and starts games | What Epic needs for this: your sign-in session, account id and the ids of your games |
| **Epic cloud saves** | When you sync a game that supports them. Automatic syncing can be turned off in the settings | The save files of that game |
| **api.legendary.gl** | From time to time, when [legendary](https://github.com/legendary-gl/legendary) checks for its updates and loads settings for installing some games | An ordinary web request with the version of legendary, and the id of the game when its settings are loaded |
| **EA App and Ubisoft Connect** | Only when you open or activate one of their games (version 0.1.2 and later) | A link with your Epic account name, account id and a one-time sign-in code |
| **The address of a background picture** | Only if you enter one | An ordinary web request |

As with any connection, these services see your IP address. They handle data under their own policies: [Epic Games](https://www.epicgames.com/site/privacypolicy), [EA](https://www.ea.com/legal/privacy-and-cookie-policy), [Ubisoft](https://www.ubisoft.com/legal/documents/privacypolicy/en-US). The installer downloads WebView2 from Microsoft if Windows does not have it.

Games are separate programs. What they send is up to their publishers.

## What stays on your computer

- Your Epic sign-in session, in the file `legendary/user.json` in the app's data folder. It is not encrypted, so do not share this file. epiCRust does not read or store your password: you type it on Epic's own page.
- Your settings, theme, profile name and picture, list of games, download queue and copies of cloud saves.
- Cookies of the Epic store, kept apart from your browser.

## Deleting your data

Signing out in the app deletes the session and the store cookies. When you uninstall epiCRust, you can choose to delete the rest of its data too. Installed games stay on the disk.

## Questions

Please [open an issue](https://github.com/gothlaid/epiCRust/issues). Do not include passwords, codes or the `user.json` file.
