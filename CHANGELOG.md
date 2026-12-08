# Changelog

## 2.0.0 (December 2026)

- The libHttpClient import slots are found by name, in the mapped image or the game's file: any game build works, no exe hash.
- Works only straight with libHttpClient: when another mod already holds the calls, the mod stays off and logs why.
- Language: `config.ini`, else Windows' language (as the game does), else English; 12 languages.
- Hidden achievements stay secret until unlocked (`hidden = hide/show`).
- New look: own palette and emblem, soft shadows, completion ring, unlock dates, filters (Tab / LB+RB+up).
- Gamerscore removed.
- No game texts or art in the DLL: the real names, descriptions and icons moved to a separate content pack; without it the mod shows its own plain names (Russian, Ukrainian, English) and the list says where the pack goes.
- The release archive carries the names in Russian, English, German, French and Chinese (`pack/achievements`); `get-icons.bat` downloads the icons from a separate repository on request.
- The list footer shows gamepad buttons after a gamepad press and keys after a key press.
- The list opens with F11 (larp took F7 for its first-person view in 1.2.5); `key` in `config.ini` changes it.
- Data moved to `%LOCALAPPDATA%\larp\achievements` (1.0 progress and own icons are moved over); `config.ini` for language, hidden, sound, scale, toast time.
- Drawing is pure Rust (text through GDI), so the toast and list render the same in tests and previews.

## 1.0.0 (December 7, 2026)

- First release: Xbox-style toasts and a progress list for larp, read from the game's own `progressUpdate` reports through libHttpClient.
