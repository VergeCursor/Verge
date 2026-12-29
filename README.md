# Verge Cursor

**Cross the verge.**

An experimental Windows tray app for sharing a mouse and keyboard with an iPad over USB. Move across your primary display’s edge to work in native iPad apps. Clipboard sharing and audio playback can use the same cable.

**Development preview.** This is a source preview. [Build from source](#build-and-start) to try it. No installer is published yet. The original prototype was tested on Windows 11 with an iPad17,3 running iPadOS 27.2. Other models, including iPad 10, can pass device discovery but still need hardware testing.

![Verge Cursor with Windows and iPad Notes](site/devices.png)

## Install on Windows

The x64 MSI includes the controller, setup guide, clipboard and audio helper, and its private Python runtime. The installer is an unsigned preview. Use a build you trust.

1. Quit any earlier tray copy. Open `VergeCursor-Setup.msi` and follow the Windows installer. Keep the launch option checked or open **Verge Cursor** from Start.
2. The guide checks for [Apple Devices](https://apps.microsoft.com/detail/9np83lwlpz9k). Install and open it if prompted. Connect one unlocked iPad with a USB data cable.
3. Select your iPad in Apple Devices and confirm trust on both devices. Only trust a computer you control. Enter your passcode on the iPad.
4. If asked, click **Check iPad** to reveal the [Developer Mode setting](https://developer.apple.com/documentation/xcode/enabling-developer-mode-on-a-device). Developer Mode reduces device security. To proceed, turn it on under **Settings > Privacy & Security** on iPad, restart and confirm on the device.
5. If required, **Download and mount** requests a compatible developer image. This needs internet access. [Read the setup privacy details](SECURITY.md) before proceeding. When connected, choose **Finish setup** and try crossing the right edge. Press F12 to return.

Already prepared devices skip completed steps. Reopen **App settings > Setup guide** after an iPad restart or update if required. The setup helper targets iPadOS 17 or later. An available input service and compatible image are still required.

### Remove the app

Right-click the tray icon and choose **Quit**. In **Windows Settings > Apps > Installed apps**, find **Verge Cursor** and select **Uninstall**. The MSI removes the app, its Start menu shortcut and local preferences. Apple Devices, your trust decision, Developer Mode, any mounted image and shared developer caches are separate. See the [installer notes](installer/README.md).

## Requirements

For a source build, start with an x64 Windows PC and the Apple setup above. A source build can open the setup guide from App settings.

- Install Rust with rustup. The included Windows GNU LLVM toolchain expects LLVM-MinGW on PATH. The CI configuration uses Visual Studio C++ Build Tools and a Windows SDK with `$env:RUSTUP_TOOLCHAIN = "stable-x86_64-pc-windows-msvc"`.
- The setup helper and optional sync need 64-bit Python 3.11 available as `python`.

## Build and start

From PowerShell in the repository root, choose one build command. Building downloads dependencies.

```powershell
# Mouse, keyboard and settings
.\build.ps1 -Test

# Include optional audio and clipboard support
.\build.ps1 -Test -WithSync
```

Start with `& ".\iPad USB\ipad-usb.exe"`. Keep the output folder in the repository. The helper looks for its Python environment and scripts one directory above the executables. Quit the tray app before rebuilding. Builds preserve settings.

For a hardware-free look at the interface, run `& ".\iPad USB\ipad-settings.exe" --preview`. Changes in preview are temporary. Add `--setup` after `--preview` to walk through simulated setup without a device.

## Everyday controls

| Action | How |
| --- | --- |
| Open settings | Click the tray icon, including in hidden icons |
| Enter the iPad | Release keys and buttons, then cross the selected edge of the primary display |
| Return to Windows | Cross the opposite edge on the iPad |
| Emergency return | **F12** returns and pauses input. Choose Resume in settings |
| Copy and paste | Ctrl+C and Ctrl+V send Command shortcuts. Windows also maps to Command and Alt maps to Option |
| Tray menu | Right-click for Open Verge Cursor, Pause or Resume, Settings and Quit. Closing settings keeps the controller running |

In **Pointer**, choose the iPad position, orientation and movement speeds. **Sharing** controls clipboard, playback and stream volume. **App settings** includes a compact theme picker, shortcut mapping, startup and pause preferences, and a hint for the current connection stage. **Start with input paused** takes effect at the next launch. Windows controls whether native rounded corners and transparency appear.

The iPad hardware keyboard layout controls the characters you type. Turn off **Use Ctrl as Command on iPad** to send native Control shortcuts. The Windows key still sends Command. If the pointer catches, move in from the edge and try again.

For a source build only, to start at sign-in, run `& ".\iPad USB\startup.ps1" enable`. Run it with `disable` before moving or removing the app.

## Optional sharing

Both features start **off**. Enable either from Sharing in the installed app or a source build with `-WithSync`. By default, pausing input leaves sharing active. Enable **Pause clipboard and audio with input** to stop the helper on pause and reconnect on resume. Changes may take a few seconds. [Review what the helper can access](SECURITY.md).

- Clipboard sync starts with a new copy. It supports Unicode text, web links, common images and some HTML and RTF formats. Files and complete formatting are unsupported.
- Audio plays through the Windows default output alongside PC sound. Toggle audio off and on after switching headphones. The slider changes only the iPad stream. Keep the iPad speaker at zero. The app tries to lower the speaker during volume-up holds and after release. This cannot block local sound. For private listening, use the Windows slider and leave the iPad volume buttons alone. The iPad indicator reports its own speaker level.
- The helper requests audio only. An observation indicator may appear on the iPad.

## Troubleshooting

If the tray stays on Waiting, open **App settings** for a connection hint. Then check the cable, trust prompt, Apple service, Developer Mode and image mount. Disconnect other Apple USB devices. For a read-only USB probe, quit the controller. Open PowerShell in the source tree or in `%LOCALAPPDATA%\Verge Cursor` for an MSI install.

```powershell
Start-Process ".\iPad USB\ipad-usb.exe" -ArgumentList inspect -Wait -RedirectStandardOutput inspect.log -RedirectStandardError inspect-error.log
Get-Content inspect.log, inspect-error.log
```

Review output locally. Share only the stage that failed and a redacted error. If settings are invalid, exit the app and rename `iPad USB\ipad.conf` to restore defaults.

To make a Windows package from source, follow the [packaging instructions](installer/README.md). See [contributing and hardware tests](CONTRIBUTING.md) and [credits](docs/credits.md). Project code is available under the [MIT license](LICENSE). This independent project is unaffiliated with Apple or Microsoft.

## Website preview

After building and verifying the installer, run this from the project root.

```powershell
python scripts/website.py target/pack/VergeCursor-Setup.msi
```

Open `target/website/index.html`. The build takes the source archive from the staged Git tree. Inspect the index before sharing. The site links to the GitHub repository and a local source archive. For a fork, pass `--repo owner/repository`. The build does not publish anything.

The renderer uses local Flaviotte.ttf and Shippori-Reader.ttf in `iPad USB/fonts`. Supply licensed copies for rendering. The monochrome artwork can be rendered with `python showcase/pilot.py` on Windows with Pillow and NumPy. To re-render the film, supply a 15-second narration WAV as the first argument and install FFmpeg. The English script and timing are in `site/pilot.vtt`.

For short feature edits, run `python showcase/posts.py`. The default exports are silent. Edit `showcase/posts.json` to arrange shots using inclusive start and exclusive end frames at 30 fps. Pass `--voices DIR` for one narration WAV per post named after its key. Each take must fit the edit. Review the timing and captions for each post before publishing.

### Offline narration

Use a separate media environment with kokoro-onnx 0.7.0 and soundfile. Put kokoro-v1.0.int8.onnx and voices-v1.0.bin from the [Kokoro ONNX model release](https://github.com/thewh1teagle/kokoro-onnx/releases/tag/model-files-v1.0) in a local models directory outside the repository. The controller does not need these packages or assets.

Run `python showcase/narrate.py PATH_TO_MODELS target/read.wav` from the repository root. It reads the English cues from site/pilot.vtt and defaults to am_puck. Add `--voice am_fenrir` to compare a second voice. Review each take before rendering with `python showcase/pilot.py target/read.wav`.
