# Credits

- [idevice](https://github.com/jkcoxson/idevice) supplies the Rust USB, Lockdown, CoreDevice and RemoteXPC clients.
- [pymobiledevice3](https://github.com/doronz88/pymobiledevice3) provides the Python USB tunnel and media, pasteboard and volume services.
- [ipb](https://github.com/ipbtools/ipb) informed absolute pointer reports and scroll phases.
- [ios-coredevice-control](https://github.com/Siegenom/ios-coredevice-control) and [phone-view](https://github.com/rchatterjee/phone-view) informed input experiments and event handling.
- The settings window, glass shaders and magnetic controls adapt Jade-MD by jisakai. The website includes Shippori Reader with its [font license](../site/OFL.txt). Flaviotte is not bundled. To use your own licensed copies, place `Shippori-Reader.ttf` and `Flaviotte.ttf` in `iPad USB/fonts/`. Without these files, the interface uses egui defaults.

Dependencies retain their own licenses. Review redistribution requirements for the exact dependencies and assets before shipping compiled packages.

The Windows MSI uses [WiX](https://wixtoolset.org/) and the [embeddable CPython runtime](https://www.python.org/downloads/windows/). Optional setup uses pymobiledevice3 to retrieve the developer image from [DeveloperDiskImage](https://github.com/doronz88/DeveloperDiskImage). Apple images are excluded from this repository and the installer. See the [packaging checklist](../installer/README.md).
