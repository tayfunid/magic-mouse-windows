# Magic Mouse for Windows

A free, open-source companion app for the **Apple Magic Mouse 2** on **Windows 10 and 11**. It adjusts scrolling speed, adds natural (reversed) scrolling and smooth scrolling, and shows whether the scroll driver is working. It's a lightweight, free alternative to paid Magic Mouse utilities.

*Türkçe açıklama aşağıda.*

![Project M settings window](docs/screenshot.png)

## Features

- **Scroll speed** from 0.25× to 4×
- **Natural scrolling**: reverse vertical and/or horizontal direction, like macOS
- **Smooth scrolling** with adjustable duration
- **Magic Mouse only**: your other mice and touchpad keep their normal scrolling
- **Middle click**: press and hold a left click (adjustable hold time), or Alt + click
- **Driver status**: detects the mouse and whether Apple's scroll driver is attached, and installs a driver `.inf` you choose
- **Low battery notification** (when Windows reports the level)
- Runs quietly in the **system tray**, with optional start with Windows
- **English and Turkish** interface, following the Windows language by default
- Small and native: ~2 MB installer, ~30 MB RAM (Tauri + Rust)

## Requirements

- Windows 10 or 11, 64-bit
- Apple Magic Mouse 2 (Lightning), paired over Bluetooth
- Apple's Magic Mouse 2 driver for finger scrolling. Project M doesn't include it. You can get it from [tealtadpole/MagicMouse2DriversWin11x64](https://github.com/tealtadpole/MagicMouse2DriversWin11x64) (Boot Camp driver, signed by Microsoft).

## Install

1. Download `ProjectM-x.y.z-x64-setup.exe` from [Releases](../../releases/latest) and run it.
   Windows SmartScreen may warn about an unknown publisher because the app isn't code-signed yet. Choose **More info → Run anyway**.
2. Open Project M. On **General**, if the scroll driver is *Not installed*, select **Open setup guide**, download the driver package and extract it.
3. Select **Install driver** and choose `AppleWirelessMouse.inf`. Windows asks for administrator permission.
4. If scrolling doesn't start, remove the mouse in Bluetooth settings and pair it again, or restart Windows.

## How it works

Finger scrolling itself comes from Apple's driver, which turns touch on the mouse into wheel events. Project M sits on top of it:

- A low-level mouse hook (`WH_MOUSE_LL`) catches wheel events. Raw Input tells which device sent them, so only the Magic Mouse is affected.
- Events are scaled, reversed or spread over several short steps, then sent again with `SendInput`.
- Apple's driver only reports left and right clicks, so middle click is emulated: a left press from the Magic Mouse is held back until it's released, the pointer moves, or the hold time runs out.
- Device and driver detection uses SetupAPI. Settings are stored in `%APPDATA%\dev.projectm.app\settings.json`.

## Known limitations

- **Battery level**: with Apple's driver installed, Windows doesn't expose the Magic Mouse 2 battery level, so it usually shows as unavailable.
- **Gestures**: with Apple's driver installed, Windows doesn't report finger positions, so touch gestures (taps, swipes, back/forward) aren't possible.
- **Models**: tested with Magic Mouse 2 (Lightning). The original Magic Mouse and the USB-C model aren't detected yet.
- Some antivirus software (for example Kaspersky) adds its own mouse filter driver, which may interfere.

## Build from source

You need Node.js 22+, Rust stable (MSVC toolchain) and Visual Studio Build Tools ("Desktop development with C++").

```powershell
npm install
npm run tauri dev      # development
npm run tauri build    # installer in src-tauri/target/release/bundle/nsis
cd src-tauri; cargo test
```

## Türkçe

Apple Magic Mouse 2 için Windows 10/11'de çalışan ücretsiz ve açık kaynak yardımcı uygulama. Kaydırma hızı, ters (doğal) kaydırma, yumuşak kaydırma, orta tık (basılı tutma ya da Alt + tık), sürücü durumu ve düşük pil bildirimi sunar. Arayüz Türkçe ve İngilizce.

Parmakla kaydırma için Apple'ın Magic Mouse 2 sürücüsü gerekir: [tealtadpole/MagicMouse2DriversWin11x64](https://github.com/tealtadpole/MagicMouse2DriversWin11x64). Kurulum dosyasını [Releases](../../releases) sayfasından indirin. Uygulamada **Genel → Sürücüyü kur** ile `AppleWirelessMouse.inf` dosyasını seçin.

## License

[MIT](LICENSE). Apple, Magic Mouse and Boot Camp are trademarks of Apple Inc. This project isn't affiliated with or endorsed by Apple.
