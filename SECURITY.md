# Privacy and security

Use only with an iPad and Windows account you trust. Developer services give a paired computer significant access to the device. Keep the repository and its Python environment in a directory other users cannot modify.

The controller installs Windows keyboard and mouse hooks. While the pointer is on the iPad it forwards input over USB. It uses the local Apple device multiplexer on loopback port 27015. The app has no cloud account or telemetry service.

Clipboard sync can replace the clipboard on either device. Copied passwords, codes or images can reach the other device and its clipboard history or cloud sync. Disable sharing before copying sensitive material. Turning it off does not erase earlier copies.

Audio uses an audio-only CoreDevice stream and shared Windows playback. Volume handling reads the iPad system log stream in memory for button and level events and sends compensating volume changes. It can change the physical speaker level. Do not rely on this feature for private listening. The app does not save audio, log lines or clipboard content. Local settings include the selected edge, pointer preferences and sharing choices.

F12 pauses input. Sharing stays on by default. Enable **Pause clipboard and audio with input** in App settings to also stop the helper when paused. Shutdown and reconnection are asynchronous. Turning off both sharing options or exiting the tray also stops the helper. Disconnect the cable to immediately break the USB connection.

## Setup and downloads

Normal input, clipboard and audio use the local USB connection. Choosing Get Apple Devices opens the Microsoft Store listing in a browser. Show Developer Mode queries the trusted device and can reveal the Developer Mode switch. Enabling Developer Mode is a separate decision on the iPad.

Download and mount uses pymobiledevice3 and the [DeveloperDiskImage repository](https://github.com/doronz88/DeveloperDiskImage) on GitHub. This contacts external services and can send hardware identifiers and personalization data to Apple for signing. Image downloads may remain in the shared developer cache. The helper requests no replacement of existing images. The installer contains no device images or trust records.

Uninstalling does not revoke trust, disable Developer Mode, erase shared developer caches or remove Apple software. You can turn off Developer Mode in Privacy & Security on the iPad and restart it. The MSI installs per Windows user under Local App Data. Keep that directory private.

## Reporting

Contact jisakai privately about vulnerabilities. If no private channel is listed, request one without posting exploit details. Omit device identifiers, pairing records, certificates, raw device logs, copied contents and recordings from public reports.
