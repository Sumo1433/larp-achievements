<p align="center"><img src="docs/logo.png" width="96" alt=""></p>

# Achievements for larp

[Русский](README.md)

A mod for [larp](https://github.com/larpcity/larp) that shows the game's achievements. When the game awards one, a toast with a chime appears at the bottom of the screen. F11 opens a list: what you have and when you got it, and how far along the rest are.

![Toast](docs/toast.en.png)

![List](docs/list.en.png)

## Install

1. Download `Achievements.zip` from [Releases](https://github.com/Sumo1433/larp-achievements/releases).
2. Open `Larp\mods` (larp's launchers create it). `mods` beside `larp.exe` works too; if there is no such folder, create it.
3. Copy everything from the archive's `mods` folder into it:

   ```
   mods\
     Achievements.dll
     get-icons.bat
     achievements\     names in Russian, English, German, French and Chinese
   ```

4. Start the game and load a save.

Progress you made before installing is picked up when the game sends it after a save loads, without toasts. Updating from 1.0 moves its progress over.

The mod also works without the `achievements` folder and then shows its own plain names, such as "Chapter 2 Done: finish chapter 2 of the story".

To remove the mod, take `Achievements.dll`, the `achievements` folder and `get-icons.bat` out of `mods`.

### Icons (optional)

The achievement icons are Rockstar Games artwork, so they are not part of the mod. To see them, run `get-icons.bat` from the `mods` folder. It downloads the icons from the separate [larp-achievements-icons](https://github.com/Sumo1433/larp-achievements-icons) repository into `mods\achievements\icons`. Without icons the mod shows its emblem in their place.

## Controls

| | Keyboard | Gamepad |
|---|---|---|
| Open or close the list | F11 | LB + RB + D-pad down |
| Turn pages | PgUp, PgDn | D-pad left, right |
| All, unlocked, locked | Tab | LB + RB + D-pad up |

larp uses F6 to F10, so the default is F11. You can change the key in `config.ini`.

## Settings

`config.ini` appears in the [data folder](#where-the-data-is) after the first start.

| Line | Meaning | Default |
|---|---|---|
| `language` | the mod's language: `auto`, `ru`, `uk`, `en`, `de`, `fr`, `es`, `it`, `pl`, `pt-BR`, `tr`, `zh-CN`, `zh-TW` | `auto` |
| `hidden` | `hide`: hidden achievements have no name until unlocked; `show`: show everything | `hide` |
| `sound` | the toast's chime: `on` or `off` | `on` |
| `scale` | size of the toast and the list, `0.6` to `2.0` | `1.0` |
| `toast_seconds` | how long the toast stays, `2` to `15` | `5.5` |
| `key` | the list key, `F1` to `F12` | `F11` |

`auto` follows Windows' language, like the game itself. If the mod has no such language, it uses English. To pick one yourself, set for example `language = ru`.

## If it doesn't work

Open `achievements.log` in the [data folder](#where-the-data-is): `Larp\data\achievements` when the game was started with a larp launcher, `%LOCALAPPDATA%\larp\achievements` when `larp.exe` was run directly. The first lines of the log name the folder.

- No file: larp did not load the mod. Check that `Achievements.dll` is directly in `mods`, not in a subfolder, and that larp is not run with `LARP_NO_MODS=1`.
- `already taken by another mod`: another achievements mod is installed. Keep one of them.
- `no module imports libHttpClient`: not a game this mod knows.

## Your own pack or translation

A pack is a plain folder of text files you can edit in Notepad.

```
achievements\
  list.tsv         id <TAB> 1 if the achievement is hidden, else 0
  names.en.tsv     id <TAB> name <TAB> description
  names.de.tsv     the same in another language, for any language
  icons\5.png      icon of achievement 5: PNG, JPG or WebP
  pack.ini         name = label in the list's header
```

Names missing in the mod's language come from English, then Russian. The mod looks for the pack in `mods\achievements\`, then in `pack\` in the data folder. Your own icons go in `icons\` in the data folder and win over the pack's.

## Where the data is

The mod keeps its data where larp keeps the saves:

- when `LARP_DATA_DIR` is set (larp's launchers set it), in `achievements` inside it, usually `Larp\data\achievements`;
- otherwise in `%LOCALAPPDATA%\larp\achievements`, beside `%LOCALAPPDATA%\larp\data`, where larp keeps the saves when `larp.exe` is run directly.

So a launcher start and a direct start keep separate progress, as larp's own saves do. On the first start in a new folder the mod copies progress, settings and your own icons over once from `%LOCALAPPDATA%\larp\achievements` (or the 1.0 folder); the old files stay where they are.

In the folder:

- `progress.txt`: progress, a line per achievement (id, percent, unlock time);
- `config.ini`: settings;
- `achievements.log`: the log;
- `icons\`: your own icons, if any.

## How it works

Under larp the game still sends achievement progress to Xbox Live: the achievement's id and a percent. The mod reads these requests in two libHttpClient functions, found by name in the game's import table, and passes them on unchanged. It writes nothing into the game and sends nothing over the network.

## Build

You need Rust. Build on Windows:

```
cargo build --release
```

The result is `target\release\achievements.dll`. Tests: `cargo test`.

## History

- **7 December 2026, version 1.0.** The first achievements mod for larp. Found that the game sends its progress through libHttpClient and repeats it after a save loads. Proposed to the larp developers in [larpcity/larp#2881](https://github.com/larpcity/larp/issues/2881).
- **December 2026, version 2.0.** Works on any build of the game, content moved to a pack, 12 languages, hidden achievements, a new list. Details in [CHANGELOG.md](CHANGELOG.md).

Author: **SumoNoir** ([Sumo1433](https://github.com/Sumo1433)).

## License

The mod's code, logo, design and sound: MIT, © 2026 SumoNoir.

The built-in achievement names and descriptions were written for the mod. Names of missions, characters, places and apps mentioned in them belong to the game's owners. The names in the `pack/achievements` folder come from public achievement lists, sources in its `CREDITS.txt`; the names themselves belong to the game's owners. Icons are distributed separately. The mod is unofficial and not affiliated with Rockstar Games or Take-Two.
