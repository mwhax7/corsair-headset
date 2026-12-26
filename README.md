# corsair-headset

macOS and Windows system-tray app for Corsair wireless headsets. Shows battery, controls EQ/sidetone/LEDs. No vendor software needed.

## Install

```
brew tap jlevere/tap
brew install corsair-headset
brew services start corsair-headset
```

Builds from source. The service starts at login automatically.

### Windows

Download `Corsair-Headset-<version>-windows.zip` from the GitHub Releases page, extract it, and run `corsair-tray.exe`.

To build from source:

```powershell
cargo build --release -p corsair-tray
```

The executable is written to `target\release\corsair-tray.exe`.

### From source

```
nix build .#app
nix flake check
```

## What it does

- Battery % in menu bar (hides when dongle is unplugged)
- EQ presets (Pure Direct, Bass Boost, Clear Chat, FPS Competition, Movie Theater)
- LED color control
- Sidetone on/off
- Auto-sleep timer
- Low battery notifications
- Reconnects automatically on dongle replug
- macOS settings persist in `~/Library/Application Support/Corsair Headset/settings.toml`
- Windows settings persist in `%APPDATA%\Corsair Headset\settings.toml`

## Supported devices

Tested on VOID RGB Elite Wireless. Should work with other Legacy protocol headsets (VOID Pro, HS60, HS70). Bragi protocol devices (HS80, HS55) have protocol support but need hardware testing.

VOID Elite USB and VOID Elite Surround USB adapters are detected as Legacy devices, including PID `1b1c:0a53`.

## Crates

```
corsair-proto      HID protocol codec (Legacy, Bragi, CxAudio)
corsair-transport  async hidapi transport
corsair-tray       menu bar app
corsair-cli        command-line tool
```
