# Reverso Linux

A tiny, fast desktop translator for Linux, built on [Reverso](https://www.reverso.net).
It opens a small always-on-top window with the translation, frequency-ranked options,
and side-by-side usage examples.

![Screenshot](./assets/screenshot_hyprland.png)

## Features

- **Persistent source & target language** — saved to `~/.config/reverso-linux/config`
- **Searchable language menu** — type to filter by name or code; `↑`/`↓` and `Enter` select
- **Translation options** for short text (1–3 words) with frequency counts
- **Usage examples** — mixed examples appear immediately when the response provides them; click a chip for option-specific examples
- **Full Unicode** — Arabic/Hebrew RTL and mixed-direction text, CJK, combining marks
- **IME support** — composing text is drawn inline and committed through the platform IME
- **Selection-based invocation** — `--selection` translates the text currently selected in another app (no `wl-paste` needed)
- **HiDPI aware**, works on both Wayland and X11
- **17 languages**: english, russian, ukrainian, french, german, spanish, italian,
  portuguese, polish, dutch, arabic, hebrew, japanese, turkish, chinese, romanian, swedish

## Dependencies

Runtime: Pango, Cairo, Fontconfig, libcurl.

Rendering Arabic, Hebrew or CJK text needs the corresponding system fonts. Most
desktop installations already have them; on a minimal system install e.g.
`noto-fonts noto-fonts-cjk` (Arch) or `fonts-noto-core fonts-noto-cjk` (Debian).

Arch Linux:

```sh
sudo pacman -S --needed base-devel rust pango cairo curl
```

Debian/Ubuntu:

```sh
sudo apt install build-essential cargo pkg-config \
  libpango1.0-dev libcairo2-dev libfontconfig1-dev libcurl4-openssl-dev \
  libwayland-dev libxkbcommon-dev libx11-dev libxcb1-dev
```

## Build & Install

```sh
cargo build --release
sudo install -Dm755 target/release/reverso-linux /usr/local/bin/reverso-linux
```

To uninstall:

```sh
sudo rm /usr/local/bin/reverso-linux
```

The version string comes from `git describe --tags --match 'v*'`. When building
from a source tarball, set `APP_VERSION`:

```sh
APP_VERSION=x.y.z cargo build --release
```

## Usage

```sh
reverso-linux hello world             # translate arguments
reverso-linux --selection             # translate the current text selection
wl-paste -p | reverso-linux           # translate piped text
reverso-linux -t french hello world   # set the target language
reverso-linux -h                      # help
reverso-linux -v                      # version
```

Keyboard and mouse:

- **Enter** — translate
- **Esc** — close (or dismiss the language dropdown)
- **Ctrl+A / C / V / X** — select all, copy, paste, cut
- **Ctrl+← / →** — move by word; add **Shift** to select by word
- **Double-click** — select a word; **triple-click** — select all
- **Middle-click** — paste the current PRIMARY selection at the cursor
- Copying also updates PRIMARY, so the selection can be pasted into other apps
- Open a language menu and type to filter; **↑/↓** moves the highlight, **Enter** selects, **Esc** closes
- Click a translation chip to show its examples; click it again to return to the mixed view
- Mouse wheel — scroll the results and examples

If there is no text on stdin and no arguments, the program exits without opening a
window (matching the old CLI behaviour).

## Hyprland

Add to `~/.config/hypr/hyprland.conf`:

```
bind = SUPER, Z, exec, reverso-linux --selection

# Keep the popup floating and centered instead of tiling it.
windowrule = float on, match:class ^(reverso-linux)$
windowrule = center on, match:class ^(reverso-linux)$
```

Press **Win+Z** to translate text you've selected in another app. Use any key
instead of `Z` — the shortcut belongs to your compositor, the app only reads the
selection when it's launched with `--selection`. On X11 the same command reads
the PRIMARY selection via arboard.

## Configuration

`~/.config/reverso-linux/config` (or `$XDG_CONFIG_HOME/reverso-linux/config`):

```
target_lang=russian
last_source_lang=english
```

## Android

A native Android client lives in [`android/`](./android). It is a separate
Compose app, so the Linux build above is unchanged.

- Select text in any app, open the text-selection menu, and choose
  **Translate with Reverso**. The selected text is translated immediately in a
  floating popup.
- The app also registers as a share target for `text/plain`.
- Tap anywhere outside the popup (or press Back) to close it.
- Source/target languages are remembered between launches. First-run defaults
  match the desktop app: English → Russian.

### Optional floating button

Android puts third-party text-selection actions in the overflow menu, so
**Translate with Reverso** is not always directly visible. For one-tap access,
enable the optional floating button:

1. Open Reverso and tap the gear icon in the popup header.
2. Tap **Enable floating button** and turn on **Reverso floating button** in
   Android's accessibility settings.

Then select text in any app and tap the small **Reverso** pill that appears.
It opens the same translation popup. The pill hides when you tap outside it or
clear the selection, and it ignores password fields and Reverso's own windows.
The accessibility permission is used only to read the selected text; nothing is
sent until you tap the pill. You can turn the service off at any time in
Settings → Accessibility.

Build (requires Android SDK platform 35 and build-tools 35):

```sh
cd android
./gradlew assembleDebug
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

Set `ANDROID_HOME` or create `android/local.properties` with
`sdk.dir=/path/to/android-sdk` if Gradle cannot find the SDK.

The Android app requires Android 8.0 (API 26) or newer.
