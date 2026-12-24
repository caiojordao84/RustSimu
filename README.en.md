<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logos/LogoH-escuro.svg">
    <img src="logos/LogoH.svg" alt="RustSimu" width="480">
  </picture>
</p>

<p align="center"><a href="README.md">Português (Portugal)</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.es.md">Español</a> · <strong>English</strong></p>

# RustSimu

Editor and simulator for **control and power**, **pneumatic** and **hydraulic** circuits, written in Rust with a [Slint](https://slint.dev) interface and inspired by CADe_SIMU. The same app runs on computers (Windows, Linux and macOS), tablets and phones (Android).

Draw the schematic, press `F5` and watch the circuit work: contactors pull in, motors turn, cylinders extend and protective devices trip.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="Docs/imagens/app-escuro.png">
    <img src="Docs/imagens/app-claro.png" alt="A star-delta starter being simulated in RustSimu" width="760">
  </picture>
</p>

## Download

Packages are on the [releases page](https://github.com/caiojordao84/RustSimu/releases). You do not need Rust installed.

> [!NOTE]
> From version 0.0.2 on, the packages contain this app. Earlier ones, up to v0.4.0-demo, contain the old interface, built with Iced.

| System | File | How to use it |
| --- | --- | --- |
| Windows | `RustSimu-windows-x86_64-setup.exe` | Per-user installer, no administrator password |
| Windows | `RustSimu-windows-x86_64-portable.zip` | Extract everything, even to a USB drive, and open `RustSimu.exe` |
| Linux | `RustSimu-linux-x86_64.AppImage` | `chmod +x` and run |
| Linux | `.deb`, `.rpm`, `.tar.gz` | Debian 12 and Ubuntu 22.04 or later, Fedora and openSUSE, or the portable version |
| macOS 11 or later | `RustSimu-macos-universal.dmg` | Drag to Applications (Apple Silicon and Intel) |
| Android 8 or later | `RustSimu-android-arm64.apk` | See [Install on Android](#install-on-android) (64-bit devices) |

**If the system warns you the first time you open it:**

- **Windows (SmartScreen):** click "More info", then "Run anyway". Smart App Control on Windows 11 does not offer that option and blocks programs without a digital signature.
- **School computers with AppLocker:** ask the administrator to run the installer once and choose to install for all users.
- **macOS:** try to open it once, then go to System Settings → Privacy & Security → "Open Anyway". Up to macOS 14, right-click and choose "Open".

### Install on Android

RustSimu is not on the Play Store. Install it from the APK file:

1. On the phone or tablet, open the [releases page](https://github.com/caiojordao84/RustSimu/releases) and download `RustSimu-android-arm64.apk`.
2. Open the file from the notification or the Files app.
3. Android asks for permission: tap **Settings**, turn on **Allow from this source** and go back.
4. Tap **Install**. If Play Protect says it does not know the app, choose to install anyway.
5. After installing, you can turn the permission off in Settings → Apps → Special app access → Install unknown apps.

Menu names vary a little between brands.

**If Android says the developer is not verified:** Google is introducing [new rules](https://developer.android.com/developer-verification), starting with Brazil, Indonesia, Singapore and Thailand. There are two ways to install:

- **On the device:** turn on Developer options (tap the build number seven times in About phone), open **Apps from unverified developers** and follow the steps. Android asks you to restart and wait one day.
- **With a computer, no waiting:** turn on USB debugging, connect the device and run `adb install -r RustSimu-android-arm64.apk`.

**Updating:** install the new APK over the old one; your projects stay. If you see "App not installed", the earlier version has a different signature and must be uninstalled first. **Uninstalling deletes the projects saved in the app:** use **Save to device…** on each one before that.

## What it does

### Simulation

- **Control and power:** three-phase, single-phase and DC supplies; contactors, timers, relays, sensors, variable-frequency drives and soft starters.
- **Motors:** direction of rotation, star-delta, Dahlander, wound rotor, DC and stepper motors.
- **Protection:** circuit breakers, fuses and the contactor circuit breaker act on short circuits, the RCD acts on earth leakage, and the thermal relay and the contactor circuit breaker can be tripped during the simulation.
- **Pneumatics and hydraulics:** air and oil in separate circuits, with cylinders, pumps, valves and pressure switches. The tube color shows the pressure, and the reading appears on hover.
- **Mixed circuits:** the TAG links solenoids, limit switches and pressure switches to the electrical control, even across sheets.
- **Simulation panel:** the controls and protective devices of every sheet are at hand, with the state of the devices on the open sheet always in view. You can pause and advance step by step.

### Drawing

- **Searchable library:** built-in electrical, pneumatic and hydraulic parts, plus more symbols that appear when you search.
- **Configurable valve:** choose ports, positions, centers and actuators in the properties; the drawing and the simulation follow.
- **Wires and tubes at 90°,** attached to the terminals. They follow the part when it is moved, rotated or mirrored.
- **Conductor colors** (L1, L2, L3, N, PE, DC+ and DC−) of your choice.
- **Several sheets per project,** with cross-references and terminal numbering based on IEC 60947-1 and IEC 81346.
- **Automatic parts list,** with model, brand, price, subtotals and total. Exports to CSV or along with the PDF.

### Computer, tablet and phone

<img src="Docs/imagens/app-telefone.png" alt="The simulation on a phone" width="220" align="right">

- **A single app:** the layout changes with the window size. On a computer you get the menu bar, shortcuts and mouse; on devices, gestures and a side menu.
- **Four languages:** US English, European and Brazilian Portuguese, and Latin American Spanish, under **Settings**. See the [language guide and technical glossary](Docs/Idiomas.md) (in Portuguese).
- **Light, dark or system theme.**
- **Recovery:** if the program closes unexpectedly, your unsaved work is offered the next time it opens.

For now, the symbol editor and `.lib` libraries exist only in the previous interface. The example projects are under **File > Examples** and open as copies.

<br clear="right">

## File formats

| Format | Open | Save or export | Notes |
| --- | --- | --- | --- |
| `.toml` | Yes | Yes | Default format, with several sheets |
| `.json` | Yes | Yes | With several sheets |
| `.qet` (QElectroTech) | Yes | Yes | With several sheets |
| `.cad` (CADe_SIMU) | Yes | Export only | Holds one sheet, without pneumatics or hydraulics |
| `.ct` (FluidSIM) | Yes | No | Import only, for pneumatic circuits |
| PDF, SVG, DXF, PNG, JPEG, BMP | No | Export only | The PDF can hold the whole project |

When you open a file from another program, or export to `.cad`, a report shows what was converted, what was kept only as a drawing and what was left out.

The [Projetos](Projetos) folder has ready-made examples: direct-on-line starting, reversing, star-delta, an electropneumatic cycle and an electrohydraulic press.

## Shortcuts

In the program, `F1` shows this list. On a Mac, use `Cmd` instead of `Ctrl`.

| Action | Shortcut |
| --- | --- |
| Start or stop the simulation | `F5` |
| Pause or resume | `F6` |
| Advance one step | `F7` |
| Select or cancel the action | `Esc` |
| Wire / tube / text | `W` / `P` / `T` |
| Search for a part | `/` |
| Repeat the last part | `Enter` |
| Rotate / rotate the other way | `R` / `Shift + R` |
| Mirror horizontally / vertically | `H` / `V` |
| Move the selection 1 / 5 steps | Arrows / `Shift` + arrows |
| Delete | `Delete` or `Backspace` |
| Undo / redo | `Ctrl + Z` / `Ctrl + Y` or `Ctrl + Shift + Z` |
| Cut / copy / paste | `Ctrl + X` / `Ctrl + C` / `Ctrl + V` |
| Paste in the same position | `Ctrl + Shift + V` |
| Duplicate | `Ctrl + D` |
| Group / ungroup | `Ctrl + G` / `Ctrl + Shift + G` |
| Select all / none | `Ctrl + A` / `Ctrl + Shift + A` |
| Copy / paste the TAG and terminals | `Ctrl + Alt + C` / `Ctrl + Alt + V` |
| Find cross-references | `Ctrl + F` |
| New / open | `Ctrl + N` / `Ctrl + O` |
| Save / save as | `Ctrl + S` / `Ctrl + Shift + S` |
| Save a copy | `Ctrl + Alt + S` |
| Export / print | `Ctrl + E` / `Ctrl + P` |
| Close the project | `Ctrl + W` |
| New sheet | `Ctrl + T` |
| Previous / next sheet | `Ctrl + PgUp` / `Ctrl + PgDn` |
| Fit sheet | `F` or `Ctrl + 9` |
| Fit drawing | `Ctrl + 8` |
| Zoom to 100% | `Ctrl + 0` |
| Zoom in / out | `Ctrl + +` / `Ctrl + -` |
| Shortcut list | `F1` |

With the mouse:

| Action | Shortcut |
| --- | --- |
| Context menu, or cancel the current action | Right button |
| Edit the TAG and value | Double-click a part |
| Pan the sheet | Middle button, or `Space` + drag |
| Zoom at the cursor / pan horizontally | Wheel / `Shift` + wheel |
| Box selection | Drag on an empty area |
| Add to or remove from the selection | `Ctrl` + click |
| Drag a copy | `Ctrl` + drag a part |
| Select the part underneath | `Alt` + click |
| Straight line, square or circle | `Shift` while drawing shapes |

## Build from source

1. Install [Rust](https://rustup.rs), version 1.96 or later.
2. On Linux, install the system libraries:

   ```bash
   # Debian, Ubuntu
   sudo apt install pkg-config libxkbcommon-dev libfontconfig1-dev
   # Fedora
   sudo dnf install pkgconf-pkg-config libxkbcommon-devel fontconfig-devel
   # Arch Linux
   sudo pacman -S pkgconf libxkbcommon fontconfig
   ```

3. In the project folder, build and open the app (`rustsimu-app`):

   ```bash
   cargo run --release
   ```

For Android, `packaging/android/build-apk.sh` builds a test APK (Android 8 or later, arm64). It needs the JDK and the Android SDK and NDK. The previous interface opens with `cargo run --release -p cade-simu-rs --bin cade-simu-rs`.

Before submitting a change:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

CI repeats the tests on Linux, Windows and macOS. The development rules are in [AGENTS.md](AGENTS.md), and the history and known limits in [Docs/Plano-Reconstrucao.md](Docs/Plano-Reconstrucao.md) (both in Portuguese).

## Repository layout

The **core** does not depend on any interface: it holds the parts, the simulation, the files and the editing rules. The Slint **app** shows it on computers and devices. The previous Iced interface stays until the new one can do everything.

```text
├── crates/rustsimu-app/        # The app, in Slint
├── crates/rustsimu-core/       # Core: model, symbols, simulation, i18n, export
├── crates/ct-parser/           # FluidSIM reader and air and oil calculations
├── src/                        # Previous desktop interface, in Iced
├── vendor/iced_tiny_skia/      # Software renderer for Iced, with fixes
├── symbols_qet/                # SVG symbols and catalog
├── Projetos/                   # Examples
├── packaging/                  # Packages for Windows, Linux, macOS and Android
├── tests/                      # Integration tests
└── Docs/                       # Documentation
```

## License

RustSimu is free software, distributed under the **GNU General Public License, version 3 or later** (GPL-3.0-or-later). The full text is in [LICENSE](LICENSE).

Anyone may use, study, copy, modify and redistribute the program, including commercially. Whoever distributes it, modified or not, must keep the same license and make the source code available. The program comes with no warranty of any kind.

Third-party parts, under their own compatible licenses:

- [Slint](https://slint.dev), used under the GPLv3;
- symbols from the [QElectroTech](https://qelectrotech.org) collection, which keep the license of the original collection;
- `vendor/iced_tiny_skia`: a fixed copy of the [Iced](https://github.com/iced-rs/iced) renderer, MIT license;
- the Inter typeface (`assets/fonts`), SIL Open Font License 1.1.
