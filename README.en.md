<div align="center">
  <img src="docs/banner.png" width="100%" alt="Achievements for larp">
  <h1>Achievements for larp</h1>
  <p>Unlock notifications, achievement progress and the game's completion checklist, in the game.</p>
  <p>
    <img src="https://img.shields.io/badge/version-3_in_development-b88cf0" alt="Version 3 in development">
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-e8bc62" alt="MIT"></a>
    <img src="https://img.shields.io/badge/platform-Windows-648ed6" alt="Windows">
  </p>
  <p><a href="README.md">Русский</a> · <a href="https://github.com/Sumo1433/larp-achievements/releases">Download</a> · <a href="https://github.com/larpcity/larp">larp</a></p>
</div>

A Windows mod by **SumoNoir** for [larp](https://github.com/larpcity/larp). The DLL draws its interface over the game window. A new achievement brings up a notification with sound. Press **F11** to see earned achievements, dates and available progress for the rest.

This README describes the version 3 branch. Releases may still contain an earlier version.

## Contents

- [Three themes](#three-themes)
- [100% completion](#100-completion)
- [Installation and icons](#installation-and-icons)
- [Controls](#controls)
- [Settings](#settings)
- [Data and backups](#data-and-backups)
- [Troubleshooting](#troubleshooting)
- [Custom packs and translations](#custom-packs-and-translations)
- [Building](#building)
- [Credits and license](#credits-and-license)

## Three themes

Each theme has its own notification, list and sound. The interface opens smoothly, tab changes are animated and a slow, soft reflection passes across the accents.

| Theme | Appearance | Default notification position |
|---|---|---|
| Original | Night violet, gold, a star medal, two columns | Bottom centre |
| Xbox style | Graphite, green, G scores, underlined pivots, two columns | Bottom centre, unfolds from a circle |
| PlayStation style | Midnight blue, white, one long list, metal trophies | Top right, slides in from the side |

### Original

![Original theme: real list and notification renders](docs/own-showcase.en.png)

<details><summary>See the animation</summary>

![Original opening, tabs, settings and notification, APNG](docs/own-motion.en.png)

</details>

### Xbox style

![Xbox style: real list and notification renders](docs/xbox-showcase.en.png)

<details><summary>See the animation</summary>

![Xbox style animation, APNG](docs/xbox-motion.en.png)

</details>

### PlayStation style

![PlayStation style: real list and notification renders](docs/playstation-showcase.en.png)

<details><summary>See the animation</summary>

![PlayStation style animation, APNG](docs/playstation-motion.en.png)

</details>

These are the mod's own designs inspired by console interfaces. Platform logos and proprietary fonts are not used. Trophy tiers are assigned by the mod from achievement scores: bronze, silver from 20 G and gold from 40 G.

The showcases use real interface renders with example progress data. The background is an illustration.

## 100% completion

![The completion tab](docs/hundred.en.png)

The large percentage comes from the **game's latest save**. It measures game completion, separately from the earned achievement count in the header.

All 35 items fit in three group cards: Story & Tasks, Exploration & Activities, and Discovery. Each group shows its share of the total 100%. Completed items have a check mark.

| Display | Meaning |
|---|---|
| `41 / 100` | A readable counter and its target |
| `50+ / 70` | At least 50; the source stopped counting before the checklist target |
| `? / 100` | The mod cannot read this counter yet |
| `?` in place of the overall percentage | No suitable save was found |

Available counters also appear on locked achievements, including stunts, races and WAiNK spots. Other achievements show the percentage reported by the game. Checklist requirements and weights come from [GTABase](https://www.gtabase.com/articles/gta-6/gta-6-100-completion-guide-interactive-checklist).

## Installation and icons

1. Download `Achievements.zip` for the version you want from [Releases](https://github.com/Sumo1433/larp-achievements/releases).
2. Open `Larp\mods`, created by the larp batch files. A `mods` folder beside `larp.exe` also works; create it if needed.
3. Copy everything from the archive's `mods` folder into it:

   ```text
   mods\
     Achievements.dll
     get-icons.bat
     achievements\
   ```

4. Start the game and load a save.

The game reports earlier progress after loading a save; the mod accepts it quietly. Data migration from version 1.0 is supported. Without the `achievements` pack, the mod uses simple built-in names.

**Icons are optional.** Run `get-icons.bat` from `mods` to download them from [larp-achievements-icons](https://github.com/Sumo1433/larp-achievements-icons) to `mods\achievements\icons`. Without them, the selected theme draws the mod's medal or a trophy.

To uninstall, remove `Achievements.dll`, the `achievements` folder and `get-icons.bat` from `mods`. Settings and progress remain in the data folder, which you can remove separately.

## Controls

While the list is open, button presses are blocked from reaching the game. Footer hints follow the last device used: keyboard, Xbox or PlayStation.

| Action | Keyboard | Xbox | PlayStation |
|---|---|---|---|
| Open list | F11 or your binding | LB + RB + ↓ | L1 + R1 + ↓ |
| Next / previous tab | Tab / Shift+Tab | RB / LB | R1 / L1 |
| Change page | PgUp / PgDn | D-pad ← / → | D-pad ← / → |
| Select setting | ↑ / ↓ | D-pad ↑ / ↓ | D-pad ↑ / ↓ |
| Change value | ← / → | D-pad ← / → | D-pad ← / → |
| Perform action, record binding | Enter | A | Cross |
| Close list | F11, your binding or Esc | B | Circle |

Xbox controllers use XInput. DualSense, DualSense Edge and DualShock 4 are read directly, without Steam or DS4Windows. Controllers can be connected while the mod is running.

### Bind your own key

In Settings, select the list key and press Enter or A (Cross). Press one key or up to three together, such as **Ctrl+Shift+A**. Esc cancels recording. Each part is shown as a separate key in the setting and footer.

Single Esc, Tab, Enter, Backspace, PgUp/PgDn, arrow keys, Ctrl/Shift/Alt and F6–F10 are reserved for the list or larp and cannot be recorded on their own. They can be part of a combination.

```ini
key = Ctrl+Shift+A
```

## Settings

![In-game settings](docs/settings.en.png)

Change the theme, language, notification position, duration, size, sound, volume, hidden achievements and binding in the game. The same tab offers progress reset with a backup and restoration from the latest backup. Changes are saved to `config.ini` in the data folder.

| `config.ini` key | Values | Default |
|---|---|---|
| `theme` | `own`, `xbox`, `playstation` | `own` |
| `language` | `auto`, `ru`, `uk`, `en`, `de`, `fr`, `es`, `it`, `pl`, `pt-BR`, `tr`, `zh-CN`, `zh-TW` | `auto` |
| `place` | `auto`, `top-left`, `top`, `top-right`, `bottom-left`, `bottom`, `bottom-right` | `auto` |
| `toast_seconds` | 2 to 15 seconds | `5.5` |
| `scale` | `0.6` to `2.0` | `1.0` |
| `sound` | `on`, `off` | `on` |
| `volume` | 0 to 100 | `80` |
| `hidden` | `hide`, `show` | `hide` |
| `key` | One key or up to three joined with `+` | `F11` |

Language `auto` follows Windows, falling back to English. Position `auto` uses the theme's default location. The hidden achievement switch reveals names before unlocking; they are hidden by default.

## Data and backups

| Launch method | Data folder |
|---|---|
| Larp batch files with `LARP_DATA_DIR` | `achievements` inside that directory, usually `Larp\data\achievements` |
| Direct `larp.exe` launch | `%LOCALAPPDATA%\larp\achievements` |

The folder contains `progress.txt`, `config.ini`, `achievements.log`, custom `icons\` and `progress.backup-*.txt` files created by resets. Restore loads the latest backup. Reset needs a second press within five seconds and will not proceed if a required backup cannot be made. Loading an old save can bring its progress back quietly.

Batch and direct launches can use separate data, just as larp saves do. On the first run in a new folder, the mod can copy progress, settings and custom icons from the previous location; the original files remain in place.

## Troubleshooting

Open `achievements.log` in the data folder. Its first lines identify the chosen folder.

| Problem | Check |
|---|---|
| No log file | Put the DLL directly in `mods`. Make sure the launch does not set `LARP_NO_MODS=1` |
| `no module imports libHttpClient` | The game does not expose the expected import |
| Medals instead of pictures | Run `get-icons.bat` and check `achievements\icons` |
| `?` on the completion tab | This counter cannot be read; the symbol does not mean zero progress |

The mod reads progress messages in two imported libHttpClient functions and forwards them unchanged. The mod itself sends no network requests and does not edit game saves. `get-icons.bat` downloads icons separately.

## Custom packs and translations

Edit the pack with a text editor. TSV fields are separated by a tab.

```text
achievements\
  list.tsv         id <TAB> 1 if hidden, otherwise 0
  names.ru.tsv     id <TAB> name <TAB> description
  names.en.tsv     English names; other language tags work too
  icons\5.png      achievement 5: PNG, JPEG or WebP
  pack.ini         name = pack label
```

Missing translations fall back to English, then Russian. Packs are searched in `mods\achievements`, then `pack` inside the data folder. Custom images in the data folder's `icons` take priority over pack icons.

## Building

Install Rust on Windows.

```powershell
cargo build --release
cargo test --release
cargo clippy --release --all-targets
```

Output: `target\release\achievements.dll`. Render previews without the game:

```powershell
cargo run --release --example preview -- docs/preview-en pack/achievements en C:/path/to/icons --animate
```

The icon folder is optional. `--animate` adds six-second APNGs. Ordinary PNGs, transparent renders in `raw` and `skin::list` timings are produced on every run. [render-assets.ps1](docs/render-assets.ps1) composes the banners and showcases.

## Credits and license

Author: **SumoNoir** ([Sumo1433](https://github.com/Sumo1433)). Thanks to the larp developers and [GTABase](https://www.gtabase.com/articles/gta-6/gta-6-100-completion-guide-interactive-checklist) for the game's checklist data. Pack text sources: [CREDITS.txt](pack/achievements/CREDITS.txt). Earlier version history: [CHANGELOG.md](CHANGELOG.md).

Mod code, medal, design and sound: [MIT](LICENSE), © 2026 SumoNoir. Game names, characters, locations and separately downloaded icons belong to their respective rights holders. This unofficial mod is not affiliated with Rockstar Games, Take-Two, Microsoft or Sony.
