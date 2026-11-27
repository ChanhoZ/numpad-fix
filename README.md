# numpad-fix

**English** | [한국어](README.ko.md)

A tiny Windows tray utility that keeps the **numeric keypad always typing digits** and makes **Shift + Numpad send real numpad keys** (`SHIFT-NUMPAD1` and so on). It is a single standalone executable written in Rust — nothing to install.

**Why it exists:** the idea came while playing World of Warcraft, where Shift + Numpad key bindings simply did not work — the game kept receiving `END`, `DOWN` and other arrow keys instead. With numpad-fix running, Shift + Numpad combinations can be bound in the game like any other key.

## The problem

With Num Lock on, pressing Shift + a numpad key makes Windows silently release Shift and turn the numpad key into a navigation key (End, Down, PgDn, …). So in a game, Shift + Num1 arrives as `END` instead of `SHIFT-NUMPAD1`, and collides with whatever you bound to the arrow keys.

## How it fixes it

1. It keeps Num Lock **off**. With Num Lock off, Windows leaves Shift alone. The Num Lock key is blocked, and if another program turns Num Lock on, it is switched off again shortly.
2. It recognizes numpad keys by their keyboard scan codes and sends the original digit keys instead. Shift, Ctrl and Alt stay exactly as you hold them. The dedicated arrow, Home and End keys are not touched.

One key press in, one key press out — a 1:1 remap. There are no macros (no single key that triggers several actions).

## Usage

1. Download `numpad-fix.exe` from [Releases](../../releases), put it in any folder and run it.
2. An icon appears in the system tray (blue = on, gray = off). On Windows 11 it may start inside the hidden icons (`^`); drag it onto the taskbar for easy access. Right-click menu:
   - **On** — toggle on/off (double-clicking the icon does the same). Turning it off restores the Num Lock state from just before it was turned on, and the Num Lock key works normally again.
   - **Run at Windows startup** — when checked, it starts automatically at sign-in (registered under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`).
   - **Language (언어)** — Automatic (follows the Windows display language: Korean on Korean Windows, English otherwise), English, or 한국어. Picking English or 한국어 saves the choice under `HKCU\Software\numpad-fix`; picking Automatic removes it again.
   - **Exit**
3. Autostart follows **the location of the exe you ran last**. If you move the exe, run it once from the new place. Conversely, running a copy from another folder moves the autostart entry there.

## Good to know

- **The Num Lock indicator stays off while it is on.** The numpad still types digits.
- **Using the numpad as arrows / Home / End is not possible while it is on.** Turn it off from the tray when you need that.
- **When you lock the screen, Num Lock is restored to its previous state** so you can type a PIN on the numpad at the lock screen. It is switched off again after you unlock.
- **In windows of programs running as administrator, the numpad sends navigation keys.** Windows does not let a normal program change key input going to elevated windows. Turn it off from the tray while you use such a window.
- **If you kill it from Task Manager**, Num Lock stays off. Press the Num Lock key once to get it back.
- **It never uses the network.** No information is sent anywhere.
- This is not an official statement about any game's policy. 1:1 key remapping is generally considered acceptable.

## Uninstall

There is no installer, so removing it is simple:

1. In the tray menu, uncheck **Run at Windows startup**. This removes the autostart entry.
2. In **Language (언어)**, pick **Automatic**. This removes the saved language setting.
3. Click **Exit**. Num Lock returns to its previous state.
4. Delete `numpad-fix.exe`.

If you deleted the exe without unchecking autostart first, open `Win+R` → `regedit` → `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run` and delete the `numpad-fix` value, or disable it in Task Manager's "Startup apps" tab. The language setting, if any, is the `HKEY_CURRENT_USER\Software\numpad-fix` key.

## Code signing policy

Release binaries are currently **not code-signed**, so Windows SmartScreen may show a warning the first time you run the exe ("More info" → "Run anyway"). You can check that your download matches the release with `numpad-fix.exe.sha256`. Team roles, what would be signed, and the privacy policy are described in [`CODE_SIGNING_POLICY.md`](CODE_SIGNING_POLICY.md).

## Building from source

You need Rust (1.85 or newer), the Visual Studio C++ build tools and the Windows SDK. The build fails if the SDK resource compiler (`rc.exe`) cannot be found, because the icon, version information and manifest are embedded into the exe.

```
cargo build --release
```

The output is `target/release/numpad-fix.exe`. Release binaries are built by GitHub Actions directly from the source in this repository (`.github/workflows/build.yml`). Each release also includes `numpad-fix.exe.sha256` so you can verify the download.

## License

MIT — see the `LICENSE` file.
