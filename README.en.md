# Achievements for larp

[Русский](README.md)

A mod for [larp](https://github.com/larpcity/larp) that shows the game's achievements the way they look on Xbox. When the game awards an achievement, a toast with its icon, name and gamerscore shows at the bottom of the screen for a few seconds, with a chime. F7 opens a list of all 54 achievements with progress.

The achievement names in the mod are in Russian.

![Toast](docs/toast.png)

![List](docs/list.png)

## How it works

On Xbox the game reports achievement progress to Xbox Live by itself: the achievement number and how many percent are done. larp has no network, so these requests go nowhere. The mod reads them before they are sent and shows the result. The game itself is not changed: the mod swaps only two libHttpClient import slots these requests pass through and hands every call on unchanged.

When a save is loaded, the game sends all of its progress again. So the mod also picks up what you earned before installing it, about half a minute after the save loads.

## Requirements

- larp with a `mods` folder (tested on v1.2.3).
- The game build whose `game_scarlett_master.exe` SHA-256 starts with `e95020b2fa4a721d`. To check in PowerShell:

  ```powershell
  (Get-FileHash "path\to\game\game_scarlett_master.exe").Hash.Substring(0,16)
  ```

  On any other build the mod touches nothing: it switches itself off and writes the reason to its log.
- The game window in windowed or borderless mode (larp has no other).

## Install

1. Download `Achievements.zip` from [Releases](https://github.com/Sumo1433/larp-achievements/releases) and unpack it.
2. Put `Achievements.dll` into the `mods` folder next to larp (`Larp\mods` in the larp release; create it if it is missing).
3. Start the game as usual and load a save.

To remove the mod, take `Achievements.dll` out of `mods`. Progress stays in the data folder (see below).

## Controls

| Action | Keyboard | Gamepad |
|---|---|---|
| Open or close the list | F7 | hold LB + RB and press D-pad down |
| Turn pages | PgUp / PgDn | D-pad left / right |

The list shows while the game window is active. The keys also reach the game.

## Icons

Icons are built into the mod. Any of them can be replaced: put a picture into `%LOCALAPPDATA%\victory\Achievements\icons` named by the achievement number from the table below, for example `50.png`. PNG, JPG and WebP work; square ones look best. Restart the game afterwards.

## Data

Folder `%LOCALAPPDATA%\victory\Achievements`:

- `progress.txt`: progress, one line per achievement: number, percent, unlock time (Unix). Delete it and the next save load sends the progress again; the mod records it without toasts.
- `achievements.log`: the mod's log. Look here if something does not work.
- `icons`: your own icons in place of the built-in ones (optional).

## Building

Needs Rust (stable). No dependencies.

```
cargo build --release
```

Output: `target\release\achievements.dll`.

- `cargo test`: tests for request parsing, progress and icon names.
- `cargo run --release --example render -- <folder>`: draws the toast and the list to BMP files, to check the look without the game.

## Limits

- Tied to one game build: the import slot addresses are in the code.
- The toast and the list are drawn in a separate window over the game. Capturing the game window (for example in OBS) will not show them; capturing the screen will.
- Achievement numbers were matched to names by the order of the [fan wiki list](https://gta.fandom.com/ru/wiki/Достижения_и_трофеи_в_GTA_VI) and checked against the progress the game sends: story chapters come in order and the gamerscore adds up to 1000.

## Achievement list

Names are in Russian, as in the mod.

| # | Name | G | Condition |
|---|---|---|---|
| 1 | Как в раю | 5 | Выполнить задание «Крупный улов». |
| 2 | Потерянный рай | 20 | Завершить 1-ю главу. |
| 3 | С****и, жопы, наркоденьги | 20 | Завершить 2-ю главу. |
| 4 | Вайс-Сити, детка! | 20 | Завершить 3-ю главу. |
| 5 | Я на вершине мира, мам | 20 | Завершить 4-ю главу. |
| 6 | Важно вовремя соскочить | 50 | Выполнить последнее задание. |
| 7 | Ты веришь мне? | 10 | Выполнить задание «Утренний моцион». |
| 8 | Сорвать банк | 25 | Выполнить задание «Ограбление картеля». |
| 9 | Дела семейные | 15 | Выполнить задание «Недетские забавы». |
| 10 | Смени пластинку | 15 | Выполнить задание «Гвоздь программы». |
| 11 | Предполётная подготовка | 25 | Выполнить задание «Разборка в МАВС». |
| 12 | Снежная буря | 25 | Выполнить задание «Операция "Звериная ярость"». |
| 13 | Долгая дорога | 100 | Пройти игру на 100%. |
| 14 | Лихачи и трюкачи | 40 | Выполнить 250 трюков. |
| 15 | Широкий круг интересов | 20 | Попробовать каждый из видов занятий один раз. |
| 16 | Стрелок | 40 | Золотая медаль во всех испытаниях на стрельбище. |
| 17 | Top Fun | 15 | Победить во всех гонках Top Fun. |
| 18 | Зарабатывать надо деньги, а не признание | 20 | Победить в 20 разных гонках. |
| 19 | Снасть в масть | 10 | Победить Кэла в рыболовном состязании. |
| 20 | Умелые руки | 10 | Завершить игру на игровом автомате. |
| 21 | Путь к реабилитации | 15 | Выполнить последнее задание, связанное с Энди. |
| 22 | Нам понадобится лодка побольше | 15 | Выполнить последнее задание, связанное с Кентоном. |
| 23 | Одинокий ездок | 15 | Выполнить последнее задание, связанное с Билли. |
| 24 | Чудаки и прочие незнакомцы | 30 | Выполнить 8 цепочек заданий рядовых жителей Леониды. |
| 25 | Спрос и предложение | 20 | Выполнить последнее задание, связанное с Рэнди. |
| 26 | Кручу-верчу! | 15 | Выполнить последнее задание, связанное с Тайроном. |
| 27 | Больше позитива | 10 | Помедитировать во всех местах для этого в Леониде. |
| 28 | Честная игра | 15 | Поохотиться на уникальное животное по просьбе Брета. |
| 29 | Колоду не трожь | 30 | Собрать 3 набора коллекционных карточек. |
| 30 | Зондирование | 30 | Задействовать приложение WAiNK в 100 местах. |
| 31 | И напоследок | 5 | Пройти 50 испытаний. |
| 32 | Знойная парочка | 20 | С партнёром сбросить 4 звезды розыска и уйти от погони. |
| 33 | Терапевтический шопинг | 20 | С партнёром ограбить 3 магазина подряд, не теряя розыск. |
| 34 | Намётанный глаз | 20 | Найти 100 транспортных средств. |
| 35 | Скорострел | 10 | Уложить 5 врагов за одно применение боевой концентрации. |
| 36 | Поймай меня, если сможешь | 10 | Совершить незапланированный вылет из МАВС. |
| 37 | С танками на ты | 10 | В этих «носорогах» жарковато. |
| 38 | Невидимка | 10 | Ограбить ювелирный магазин, избежав обнаружения. |
| 39 | Обналичивание по максимуму | 40 | Ограбить 5 банковских хранилищ и сбежать. |
| 40 | Классический блиц | 10 | Ограбить бронефургон и сбежать. |
| 41 | Штат приятных эмоций | 20 | Побывать во всех уголках Леониды. |
| 42 | Борьба с вредителями | 20 | Ограбить притон каждой из банд. |
| 43 | В начале… | 5 | Выпить коктейль с видом на Оушен-Бич. |
| 44 | Капитальный ремонт | 5 | Выехать из автосалона, разбив витрину. |
| 45 | Идём в боулинг | 5 | Зачистить боулинг-клуб, принадлежащий «кольтам». |
| 46 | Личный рекорд | 5 | Набор на двоих. |
| 47 | Судите по делам | 5 | Принятые решения (хорошие и плохие). |
| 48 | Просто не повезло | 5 | Попытка номер два. |
| 49 | Истина где-то рядом | 5 | Что это вообще было? |
| 50 | Кегли | 5 | Ударить прохожих, проезжая мимо. |
| 51 | Цент доллар бережёт | 20 | Заработать 250 000$, отмывая меченые купюры через знакомых. |
| 52 | Транжира | 15 | Потратить 100 000$ в магазинах. |
| 53 | Коробочки | 15 | Приобрести все гаражи, выставленные на продажу. |
| 54 | Я скоро буду, ждите | 15 | Зарегистрировать 10 ТС через приложение Scooter Bros. |

## License

Code: MIT, by SumoNoir.
Achievement names and conditions: [fan wiki](https://gta.fandom.com/ru/wiki/Достижения_и_трофеи_в_GTA_VI), CC BY-SA 3.0.
The icons in `icons` come from the same place and belong to the game's rights holders; MIT does not cover them.
