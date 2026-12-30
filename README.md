# Verge Cursor

**Cross the verge.**

Control native iPad apps with a Windows mouse and keyboard over USB, share your clipboard, and listen to both devices on your PC. Move across the edge of your primary display to switch devices.

**Unsigned Windows preview.** [Installer](https://github.com/VergeCursor/Verge/releases/download/v0.1.5/VergeCursor-Setup.msi) · [Portable ZIP](https://github.com/VergeCursor/Verge/releases/download/v0.1.5/VergeCursor-Portable-x64.zip) · [Checksums and source](https://github.com/VergeCursor/Verge/releases/tag/v0.1.5)

Windows may show an unknown publisher warning. Verify the download before running it. The original prototype was tested on Windows 11 with an iPad17,3 running iPadOS 27.2.

A tester confirmed the [USB-15 setup fix](#connection-and-settings) on an **iPad 10** (iPad13,18) running iPadOS 26.7.3. Version 0.1.5 lets setup finish on this model. Use the touchscreen for scrolling when the iPad does not advertise the gesture service.

![Verge Cursor with Windows and iPad Notes](site/devices.png)

[Find a good first issue](https://github.com/VergeCursor/Verge/issues?q=is%3Aissue%20is%3Aopen%20label%3A%22good%20first%20issue%22) · [Help wanted](https://github.com/VergeCursor/Verge/labels/help%20wanted) · [Test without an iPad](CONTRIBUTING.md#run-one-check)

## How it works

The iPad runs its own apps and draws its own pointer. Verge sends mouse and keyboard events to iPadOS over a USB data cable. Windows never has to render the iPad screen, and you don't need to install an app on the iPad.

### Why a Windows PC can do this

Apple provides developer services on the iPad that a trusted computer can communicate with over USB. One of them, **Universal HID**, accepts reports describing input from human interface devices such as mice and keyboards. Verge speaks that protocol from Windows.

1. **Connect.** Apple Devices supplies the Windows USB connection. After you unlock the iPad and approve trust, the [setup helper](prepare_ipad.py) can reveal the Developer Mode switch and mount a compatible developer image if needed. You enable Developer Mode on the iPad yourself. It reduces device security, so only pair with a computer you trust.
2. **Find the input service.** The [Rust controller](src/main.rs) opens a CoreDevice tunnel over USB and uses Remote Service Discovery to find `com.apple.coredevice.hid.universalhidservice`. It [registers a virtual mouse](src/hid.rs) and locates the keyboard and gesture services. This is why an iPad can appear in Apple Devices yet still be unable to accept input from Verge.
3. **Cross the edge.** [Windows input hooks](src/input.rs) detect when the pointer reaches your chosen edge. Verge hides the Windows pointer, maps its position to the iPad and forwards movement, clicks and keystrokes. It turns [wheel movement](src/wheel.rs) into a continuous scroll gesture. Crossing back releases held keys and buttons and restores the Windows pointer. F12 also pauses input.

### Clipboard and audio

The optional [sharing helper](bridge.py) uses separate CoreDevice services over the same USB cable. Both features are off by default.

- **Clipboard** watches the Windows clipboard and the iPad pasteboard for changes. It converts supported text, links and images into formats the receiving device can paste. Copying can overwrite the other device's clipboard.
- **Audio** requests an audio-only stream from the iPad, decodes it on Windows and plays it through the default output in shared mode. Windows mixes it with your PC audio. The iPad still controls its own speaker, so sound can also play there.

Everyday input and sharing stay local. Initial setup may need internet access to download a developer image and request signing from Apple. See [privacy and security](SECURITY.md) for details.

## Install on Windows

For portable use, extract the entire ZIP to a writable folder and run `Start Verge.cmd`. Keep the folder together. Quit from the tray before moving or deleting it. Settings stay in the `iPad USB` subfolder. Apple Devices and the iPad setup steps below still apply.

The x64 MSI includes the controller, setup guide, clipboard and audio helper, and its private Python runtime. The installer is an unsigned preview. Use a build you trust.

1. Quit any earlier tray copy. Open `VergeCursor-Setup.msi` and follow the Windows installer. Keep the launch option checked or open **Verge Cursor** from Start.
2. The guide checks for [Apple Devices](https://apps.microsoft.com/detail/9np83lwlpz9k). Install and open it if prompted. Connect one unlocked iPad with a USB data cable.
3. Select your iPad in Apple Devices and confirm trust on both devices. Only trust a computer you control. Enter your passcode on the iPad.
4. If asked, click **Show Developer Mode** to reveal the [Developer Mode setting](https://developer.apple.com/documentation/xcode/enabling-developer-mode-on-a-device). Developer Mode reduces device security. To proceed, turn it on under **Settings > Privacy & Security** on iPad, restart, unlock, confirm on the device and click **Check again** in Verge.
5. If required, **Download and mount** requests a compatible developer image. This needs internet access. [Read the setup privacy details](SECURITY.md) before proceeding. When connected, choose **Finish setup** and try crossing the right edge. Press F12 to return.

Already prepared devices skip completed steps. Reopen **App settings > Setup guide** after an iPad restart or update if required. The setup helper targets iPadOS 17 or later. An available input service and compatible image are still required.

### Remove the app

Right-click the tray icon and choose **Quit**. In **Windows Settings > Apps > Installed apps**, find **Verge Cursor** and select **Uninstall**. The MSI removes the app, its Start menu shortcut and local preferences. Apple Devices, your trust decision, Developer Mode, any mounted image and shared developer caches are separate. See the [installer notes](installer/README.md).

### Scoop

The project maintains a [Scoop manifest](bucket/vergecursor.json) for the portable version. Quit Verge before updating. Back up your settings first because the portable folder may be replaced.

```powershell
scoop bucket add verge https://github.com/VergeCursor/Verge
scoop install verge/vergecursor
```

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

**App settings > Hide iPad on-screen keyboard** is on by default. When the pointer enters the iPad, Verge registers a temporary USB keyboard so iPadOS can hide its software keyboard. Leaving removes the temporary keyboard. Turn this setting off to leave keyboard visibility to iPadOS on the next crossing.

Press Caps Lock while on the iPad to toggle uppercase for A–Z. Hold Shift for lowercase. This setting stays separate from the Windows Caps Lock light.

The iPad hardware keyboard layout controls the characters you type. Turn off **Use Ctrl as Command on iPad** to send native Control shortcuts. The Windows key still sends Command. If the pointer catches, move in from the edge and try again.

For a source build only, to start at sign-in, run `& ".\iPad USB\startup.ps1" enable`. Run it with `disable` before moving or removing the app.

## Optional sharing

Both features start **off**. Enable either from Sharing in the installed app or a source build with `-WithSync`. By default, pausing input leaves sharing active. Enable **Pause clipboard and audio with input** to stop the helper on pause and reconnect on resume. Changes may take a few seconds. [Review what the helper can access](SECURITY.md).

- Clipboard sync starts with a new copy. It supports Unicode text, web links, common images and some HTML and RTF formats. Files and complete formatting are unsupported.
- Audio plays through the Windows default output alongside PC sound. Toggle audio off and on after switching headphones. The slider changes only the iPad stream. Keep the iPad speaker at zero. The app tries to lower the speaker during volume-up holds and after release. This cannot block local sound. For private listening, use the Windows slider and leave the iPad volume buttons alone. The iPad indicator reports its own speaker level.
- The helper requests audio only. An observation indicator may appear on the iPad.

## Troubleshooting

### Blue outline around iPad controls

If a blue outline jumps between controls when you move the mouse, iPadOS may be showing the [Full Keyboard Access focus highlight](https://support.apple.com/guide/ipad/control-ipad-with-an-external-keyboard-ipad5f765d6f/ipados).

To remove the outline while keeping the on-screen keyboard hidden, leave **Hide iPad on-screen keyboard** on in Verge. On the iPad, open **Settings > Accessibility > Keyboards & Typing > Full Keyboard Access** and turn it off. You can also search Settings for **Full Keyboard Access**.

If you rely on Full Keyboard Access for navigation, keep it on. Turn off **Hide iPad on-screen keyboard** in Verge instead, then move back to Windows and re-enter the iPad. The on-screen keyboard may appear again.

### Connection and settings

If the image is present but setup stalls, keep the iPad unlocked. Verge checks for live input for up to 25 seconds before showing the last failed stage. **Retry connection** requests a fresh connection and rechecks image status. It never replaces a mounted image.

For the standalone **Verge Check** build, quit Verge from the tray and connect one trusted iPad. Run the checker and press Ctrl+C on the result dialog to copy the report. It reads the model, iPadOS version and input service availability without signing an image, installing a mouse or typing. A successful check confirms discovery only. The main app still has to register a mouse and receive a response.

| Code | Where setup stopped |
| --- | --- |
| USB-04 to USB-07, USB-10 | Apple service, device selection, trust or model check |
| USB-08, USB-11 | USB developer tunnel or service discovery |
| USB-09 | Universal HID absent from the service list |
| USB-12 | Input session or interface list unavailable |
| USB-13 | Mouse ID already occupied |
| USB-14 | Expected keyboard interface missing |
| USB-16, USB-17 | Mouse registration or live verification |

Older checks can report **USB-15** when an iPad offers Universal HID without a gesture interface. Verge now lets pointer and keyboard setup continue and waits for the mouse to respond before showing **Finish setup**. On these devices, use the iPad touchscreen for scrolling. Wheel settings return when you connect an iPad with gesture support.

After a USB-13 result, close other input tools and retry. If the device still reports a mouse in use, restart the iPad and rerun setup. For other failures, include the code, iPadOS and Windows versions when reporting. Leave out serial numbers and pairing records.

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
