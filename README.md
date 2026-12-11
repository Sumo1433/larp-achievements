<div align="center">
  <img src="docs/banner.png" width="100%" alt="SumoNoir Achievements: three unlock notifications over an evening seaside town">
  <h1>SumoNoir Achievements</h1>
  <p>Unlock notifications, a progress list and the game's 100% checklist, right in the game.</p>
  <p>
    <a href="https://github.com/Sumo1433/SumoNoir-Achievements/releases"><img src="https://img.shields.io/badge/version-3.0.0-b88cf0" alt="Version 3.0.0"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-e8bc62" alt="License: MIT"></a>
    <img src="https://img.shields.io/badge/platform-Windows-648ed6" alt="Platform: Windows">
  </p>
  <p><a href="README.ru.md">Русский</a> · <a href="https://github.com/Sumo1433/SumoNoir-Achievements/releases">Download</a> · <a href="CHANGELOG.md">Changelog</a></p>
</div>

A Windows mod by **SumoNoir** for the PC ports of GTA VI that load mods from a `mods` folder. When you earn an achievement, a notification pops up with a sound. Press **F11** to see what you have, when you got it and how far along the rest are.

## How it grew

| Version | What it was about |
|---|---|
| 1.0 | The idea: Xbox-style unlock notifications and a progress list, with the achievement icons built into the DLL. |
| 2.0 and 2.1 | Playing it safe: no game art or text inside the DLL any more. Names come as a separate pack, icons are an optional download, the mod got a look of its own. 2.1 keeps its data next to the game's saves. |
| 3.0 | The project opens up: three themes with animation, PlayStation controllers, settings in the game, your own keys and buttons, and a 100% tab with the game's checklist. |

The full list of changes is in [CHANGELOG.md](CHANGELOG.md).

## Contents

- [Three themes](#three-themes)
- [100% completion](#100-completion)
- [Where it works](#where-it-works)
- [Installation and icons](#installation-and-icons)
- [Controls](#controls)
- [Settings](#settings)
- [Data and backups](#data-and-backups)
- [Troubleshooting](#troubleshooting)
- [Custom packs and translations](#custom-packs-and-translations)
- [Building](#building)
- [Credits and license](#credits-and-license)

## Three themes

Each theme has its own notification, list and sound. Switch between them in the Settings tab: a sample notification shows the change at once.

| Theme | Look | Notification |
|---|---|---|
| Own | Night violet, gold, a star medal, two columns | Bottom centre, rises in |
| Xbox style | Graphite, green, G scores, two columns | Bottom centre, unfolds from a circle |
| PlayStation style | Midnight blue, white, one long list, metal trophies | Top right, slides in from the side |

### Own

![Own theme: the list with two unlocked achievements and the unlock notification](docs/own-showcase.en.png)

<details><summary>Animation</summary>

![Own theme: opening the list, changing tabs, settings and the notification](docs/own-motion.en.png)

</details>

### Xbox style

![Xbox style: the list with G scores and the notification](docs/xbox-showcase.en.png)

<details><summary>Animation</summary>

![Xbox style: opening the list, changing tabs, settings and the notification](docs/xbox-motion.en.png)

</details>

### PlayStation style

![PlayStation style: the long list with trophies and the notification](docs/playstation-showcase.en.png)

<details><summary>Animation</summary>

![PlayStation style: opening the list, changing tabs, settings and the notification](docs/playstation-motion.en.png)

</details>

The Xbox and PlayStation themes are the mod's own drawings in the spirit of those consoles. They use no platform logos or fonts. Trophy tiers come from the achievement's score: bronze, silver from 20 G, gold from 40 G.

The pictures are real renders of the mod with sample progress. The background is an illustration.

## 100% completion

![The 100% tab: completion from the save and the checklist in three groups](docs/hundred.en.png)

The big number is the completion share from **the game's newest save**, the same one the game shows. It is not the same as the share of achievements in the header.

Below it is the game's own checklist in its three groups: Story & Tasks, Exploration & Activities, and Discovery, 35 lines in all. Each group shows its share of the 100%. Done lines get a check mark.

| You see | It means |
|---|---|
| `41 / 100` | The mod knows the count and the goal |
| `50+ / 70` | At least 50: the achievement that counts it stops at 50 |
| `? / 100` | The mod cannot read this count yet |
| `?` instead of the big number | No game save was found |

Counts come from the achievements' progress, so a few lines are known and the rest show `?`. Locked achievements that count something show it too, like `90 / 250` stunts. The checklist goals and shares are from [GTABase](https://www.gtabase.com/articles/gta-6/gta-6-100-completion-guide-interactive-checklist).

## Where it works

The mod needs a port that loads DLLs from a `mods` folder and runs the game's own libHttpClient.

| Port | Version checked | Mods folder |
|---|---|---|
| larp | 1.3.0 | `Larp\mods`, or `mods` beside `larp.exe` |

This list grows as more ports are checked. If yours is missing and it works, or does not, open an [issue](https://github.com/Sumo1433/SumoNoir-Achievements/issues) with your `achievements.log`.

## Installation and icons

1. Download the archive from [Releases](https://github.com/Sumo1433/SumoNoir-Achievements/releases).
2. Find your port's `mods` folder (see [Where it works](#where-it-works)). Create it if it is not there.
3. Copy everything from the archive's `mods` folder into it:

   ```text
   mods\
     Achievements.dll
     get-icons.bat
     achievements\
   ```

4. Start the game and load a save.

Updating from an older version: replace the files. The DLL keeps its name, `Achievements.dll`, so there is never a second copy. Progress and settings are kept.

After a save loads, the game reports the progress you already have. The mod takes it in quietly, without notifications. Without the `achievements` folder the mod still works and shows simple built-in names.

**Icons are optional.** Run `get-icons.bat` in `mods` to download them from [larp-achievements-icons](https://github.com/Sumo1433/larp-achievements-icons) into `mods\achievements\icons`. Without them each theme draws its own medal or trophy.

To remove the mod, delete `Achievements.dll`, the `achievements` folder and `get-icons.bat` from `mods`. Your progress and settings stay in the data folder until you delete it.

## Controls

While the list is open, the game gets no presses. The hints at the bottom follow what you used last: keyboard, Xbox or PlayStation controller.

| Action | Keyboard | Xbox | PlayStation |
|---|---|---|---|
| Open or close the list | F11, or your keys | LB + RB + ↓, or your buttons | L1 + R1 + ↓, or your buttons |
| Next / previous tab | Tab / Shift+Tab | RB / LB | R1 / L1 |
| Turn the page | PgUp / PgDn | D-pad ← / → | D-pad ← / → |
| Pick a setting | ↑ / ↓ | D-pad ↑ / ↓ | D-pad ↑ / ↓ |
| Change it | ← / → | D-pad ← / → | D-pad ← / → |
| Do the action, record keys | Enter | A | Cross |
| Close | Esc | B | Circle |

Xbox controllers work through XInput. DualSense, DualSense Edge and DualShock 4 are read directly, with no Steam or DS4Windows needed. You can plug a controller in while playing.

### Your own keys

In Settings, pick **List key** and press Enter (A, Cross). Then press one key or up to three together, like **Ctrl+Shift+A**, and let go. Esc cancels.

On their own, Esc, Tab, Enter, Backspace, PgUp/PgDn, the arrows, Ctrl/Shift/Alt and F6 to F10 are taken by the list or by the port, so they work only as part of a combination.

### Your own controller buttons

In Settings, pick **Pad buttons** and press Enter (A, Cross). Let go, then hold 2 or 3 buttons together and let go. Esc cancels.

One button alone is not taken: the game uses them all. L3+R3 and LB+RB+View are not taken either, the game and larp use them. The triggers (LT/RT, L2/R2) cannot be used yet.

## Settings

![The Settings tab](docs/settings.en.png)

Everything here also lives in `config.ini` in the data folder. A change in the game is written there at once.

| `config.ini` key | Values | Default |
|---|---|---|
| `theme` | `own`, `xbox`, `playstation` | `own` |
| `language` | `auto`, `ru`, `uk`, `en`, `de`, `fr`, `es`, `it`, `pl`, `pt-BR`, `tr`, `zh-CN`, `zh-TW` | `auto` |
| `place` | `auto`, `top-left`, `top`, `top-right`, `bottom-left`, `bottom`, `bottom-right` | `auto` |
| `toast_seconds` | 2 to 15 | `5.5` |
| `scale` | `0.6` to `2.0` | `1.0` |
| `sound` | `on`, `off` | `on` |
| `volume` | 0 to 100 | `80` |
| `hidden` | `hide`, `show` | `hide` |
| `key` | One key or up to three joined with `+`, like `Ctrl+Shift+A` | `F11` |
| `pad` | 2 or 3 buttons joined with `+`, like `LB+RB+Down`; PlayStation names work too | `LB+RB+Down` |

`language = auto` follows Windows and falls back to English. `place = auto` puts the notification where the theme wants it. `hidden = show` shows the names of hidden achievements before you unlock them.

## Data and backups

| How the port runs | Data folder |
|---|---|
| With `LARP_DATA_DIR` set (larp's batch files do this) | `achievements` inside it, usually `Larp\data\achievements` |
| Without it | `%LOCALAPPDATA%\larp\achievements` |

The folder holds `progress.txt`, `config.ini`, `achievements.log`, your own `icons\`, and `progress.backup-*.txt` copies.

**Reset progress** needs a second press within 5 seconds. It first saves a copy, and does nothing if the copy cannot be made. **Bring back progress** loads the newest copy. After either one, the progress the game sends next is taken quietly.

On the first start in a new folder, the mod copies progress, settings and your icons over from the older folder. The old files stay where they were.

## Troubleshooting

Open `achievements.log` in the data folder. The first lines say which folder the mod picked and why.

| Problem | What to check |
|---|---|
| No log at all | The DLL must sit right in `mods`. The port must not be started with `LARP_NO_MODS=1` |
| `libHttpClient imports never bound` | The port does not run the game's libHttpClient, so the mod cannot hear the game |
| `is already taken by another mod` | Another achievements mod sits in `mods`. Keep one of them |
| Medals instead of pictures | Run `get-icons.bat` and check `mods\achievements\icons` |
| `?` on the 100% tab | The mod cannot read that count. It does not mean zero |

The mod reads the progress messages the game passes to libHttpClient and sends them on unchanged. It makes no network requests of its own and never changes your saves. Only `get-icons.bat` downloads anything, and only when you run it.

## Custom packs and translations

The pack is plain text, editable in any editor. Fields are separated by a tab.

```text
achievements\
  list.tsv         id <TAB> 1 if hidden, else 0
  names.en.tsv     id <TAB> name <TAB> description
  names.ru.tsv     the same in Russian; other language tags work too
  icons\5.png      the picture for achievement 5: PNG, JPEG or WebP
  pack.ini         name = what the pack is called
```

A missing translation falls back to English, then Russian. The mod looks for the pack in `mods\achievements`, then in `pack` inside the data folder. Pictures in the data folder's `icons` win over the pack's.

## Building

You need Rust on Windows.

```powershell
cargo build --release
cargo test --release
cargo clippy --release --all-targets
```

The DLL ends up in `target\release\achievements.dll`. To render the interface without the game:

```powershell
cargo run --release --example preview -- out pack/achievements en C:/path/to/icons --animate
```

The icons folder is optional. `--animate` also writes the animations. [render-assets.ps1](docs/render-assets.ps1) builds the README pictures from these renders.

## Credits and license

Made by **SumoNoir** ([Sumo1433](https://github.com/Sumo1433)). Thanks to the port developers, and to [GTABase](https://www.gtabase.com/articles/gta-6/gta-6-100-completion-guide-interactive-checklist) for the checklist data. Where the pack's texts come from: [CREDITS.txt](pack/achievements/CREDITS.txt).

Code, medal, design and sounds: [MIT](LICENSE), © 2026 SumoNoir. If you use this code, keep the copyright line and the license with it. Game names, characters, places and the separately downloaded icons belong to their owners. This is an unofficial mod, not tied to Rockstar Games, Take-Two, Microsoft or Sony.
