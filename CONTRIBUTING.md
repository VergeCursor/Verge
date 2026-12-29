# Contributing to Verge

You can work on the controller, settings or sharing without connecting an iPad. For docs and issue forms, use a text editor and Markdown preview on any OS.

## Find a task

- [Good first issues](https://github.com/VergeCursor/Verge/issues?q=is%3Aissue%20is%3Aopen%20no%3Aassignee%20label%3A%22good%20first%20issue%22) have a small scope, a starting file and checks you can run without a device.
- [Help wanted beyond first issues](https://github.com/VergeCursor/Verge/issues?q=is%3Aissue%20is%3Aopen%20label%3A%22help%20wanted%22%20-label%3A%22good%20first%20issue%22) includes work on accessibility, state changes and failure recovery.
- Browse by [Rust](https://github.com/VergeCursor/Verge/labels/Rust), [Python](https://github.com/VergeCursor/Verge/labels/Python), [accessibility](https://github.com/VergeCursor/Verge/labels/accessibility) or [tests](https://github.com/VergeCursor/Verge/labels/tests).

Read the latest comments and [open PRs](https://github.com/VergeCursor/Verge/pulls) before starting. A short comment with your approach helps avoid duplicate work. If a ticket is already underway, consider reviewing the PR. For a larger change, discuss the design first.

See the [task directory](docs/starter-issues/README.md) for examples by area. GitHub shows current status and discussion.

## Run one check

Fork [Verge](https://github.com/VergeCursor/Verge/fork), clone your fork, then run `git switch -c describe-your-change` from the checkout. Use PowerShell on Windows x64 for code changes.

**Rust** needs rustup, Visual Studio C++ Build Tools and a Windows SDK for the same toolchain as CI. These commands select it for this PowerShell session. If you already use the repository's LLVM-MinGW toolchain, keep it.

```powershell
rustup toolchain install stable-x86_64-pc-windows-msvc --profile minimal --component rustfmt
$env:RUSTUP_TOOLCHAIN = "stable-x86_64-pc-windows-msvc"
```

**Python** needs 64-bit Python 3.11 on PATH as `python`. The Python test path creates a local virtual environment and installs the dependencies. No Rust installation is needed for Python-only changes.

| What changed | Run from the repository root |
| --- | --- |
| Windows input, USB reports, scrolling | `./build.ps1 -TestOnly Controller` |
| Settings, setup guide, theme | `./build.ps1 -TestOnly Settings` |
| Shared preferences | Run both Rust commands |
| Clipboard, audio, device selection, setup helper | `./build.ps1 -TestOnly Python` |
| All three suites | `./build.ps1 -TestOnly All` |
| One Python test class after setup | `./.venv/Scripts/python.exe -B -m unittest test_bridge.Formats` |
| Website | Open [site/index.html](site/index.html) locally. Check Setup, keyboard navigation and a narrow viewport. Downloads are assembled separately. |

The first run downloads dependencies. Test-only commands leave the running app and its preferences alone. Apple Devices, Developer Mode and the installer are only needed for their respective live checks. Use synthetic examples for clipboard and log tests.

## Preview the UI

```powershell
cargo run --release --locked --manifest-path settings/Cargo.toml -- --preview
```

Append `--setup` for the simulated setup guide. Preview skips writing preferences and forwarding input. Check both themes and minimum window size. A standalone Cargo preview may show sharing as unavailable since it runs outside the packaged folder. To test the bundled layout, quit any running copy, follow the [build instructions](README.md#build-and-start), then run `& ".\iPad USB\ipad-settings.exe" --preview`.

## Open a pull request

1. Run the relevant checks above and review `git diff --check` and `git status --short`. Keep local settings, device data and binaries out of commits.
2. Keep the change focused. Include a regression test for a reproducible bug. Commit with a message describing the behavior and push your branch to your fork.
3. Open a PR against `VergeCursor/Verge:main`. Link the issue with `Closes #123` using the actual issue number. Describe the effect and what you could verify. A clear note that no hardware was tested is useful.

If you get stuck, share the failing step and a redacted error. Follow [SECURITY.md](SECURITY.md) for sensitive reports. Contributions are submitted under the [MIT license](LICENSE). Document the origin and license of new assets.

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

For packaging and clean-install checks, see the [installer notes](installer/README.md).
