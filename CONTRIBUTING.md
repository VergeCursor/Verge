# Contributing

Welcome! You can contribute without owning an iPad. Documentation, accessibility, input tests and clipboard fixtures are good places to start.

## Your first pull request

1. Look through the [starter tasks](docs/starter-issues/README.md) and check open issues for work already underway. Comment on the issue you want to tackle or propose a small change.
2. Fork the repository, clone your fork and create a branch with `git switch -c improve-pointer-hint`. Choose a branch name that describes your change.
3. Follow the [Windows prerequisites](README.md#requirements). Pick the smallest test path below for your change. Documentation edits need no compiler.
4. Review `git diff` for unrelated changes or private data. Commit the relevant files and open a pull request against `main`. Link the issue, explain the user-visible effect and list what you tested.

If you get stuck, share the failing step and a redacted error. We can help narrow down the problem. Please keep feedback specific and respectful. Contributions are submitted under the [MIT license](LICENSE). Include origin and licensing details for any new asset.

## Test without hardware

| Change | PowerShell from the repository root |
| --- | --- |
| Controller or settings | `./build.ps1 -Test` |
| Try the controls without installing input hooks | `& ".\iPad USB\ipad-settings.exe" --preview` |
| First Python setup and full suite | `./build.ps1 -Test -WithSync` |
| Python tests after setup | `./.venv/Scripts/python.exe -B -m unittest` |
| Markdown | Preview headings, links and code samples |

Preview is temporary. It skips writing preferences and does not forward input. Check interface changes in both themes and at the smallest window size. Use synthetic examples for clipboard and log tests.

The [installer notes](installer/README.md) describe clean builds and release checks. To inspect the guide without any iPad actions, append `--setup` to the preview command above.

## Code map

| Path | Responsibility |
| --- | --- |
| [setup guide](settings/src/guide.rs) and [prepare_ipad.py](prepare_ipad.py) | First-run instructions, explicit developer checks and image mounting |
| [installer](installer) | Embedded runtime, notices and MSI authoring |
| [src/input.rs](src/input.rs) | Windows hooks, key mapping and edge crossing |
| [src/main.rs](src/main.rs) | USB discovery, session lifecycle and input delivery |
| [src/hid.rs](src/hid.rs) and [src/wheel.rs](src/wheel.rs) | Report encoding and scroll timing |
| [src/config.rs](src/config.rs) | Parser shared by the controller and settings |
| [settings/src](settings/src) | Settings window, theme, shaders and controls |
| [src/bridge.rs](src/bridge.rs) and [bridge.py](bridge.py) | Optional helper lifecycle, audio and clipboard |
| [ipad_usb.py](ipad_usb.py) and [volume.py](volume.py) | USB selection and volume button handling |

Use `cargo fmt`, `cargo fmt --manifest-path settings/Cargo.toml` and `rustfmt --edition 2024 src/config.rs` for Rust changes. Keep Python compatible with 3.11. Avoid blocking work in input hooks. Include a regression test when fixing a reproducible bug. Keep sync opt-in and preserve F12 recovery.

## Device tests

Automated tests do not need an iPad. For live changes use a disposable note and harmless sample content. Quit existing copies first. The `inspect` argument only queries services. The `test` argument moves the pointer. The `smoke` and `trial` modes install live input hooks for 6 and 180 seconds.

- Check startup without a device, connection and reconnection. Unplug during input and confirm Windows recovers.
- Try all four edges, including slow crossings, quick reversals, clicking, dragging and continuous scrolling. Count visible crossings on both screens.
- Verify F12, Resume and exit with both pause policies. Check that disabled sharing stays off. Try both Ctrl mappings and a paused startup.
- Test text and images in both directions. Play PC and iPad sound together. Check speaker leakage and switching outputs.

Report hardware model, OS versions, display scaling, steps and observed behavior. Follow the [privacy guidelines](SECURITY.md).

## Before release

Test a clean installation on another PC. Confirm supported devices from hardware results. Review tracked files, dependency notices, artwork rights, the private reporting channel and the final project name. Keep local configuration, Apple files, developer images and binaries out of the source tree.
