<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logos/LogoH-escuro.svg">
    <img src="logos/LogoH.svg" alt="RustSimu" width="480">
  </picture>
</p>

<p align="center"><a href="README.md">Português (Portugal)</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.es.md">Español</a> · <strong>English</strong></p>

# RustSimu

Draw the schematic, press `F5` and watch the circuit work: contactors pull in, motors turn, cylinders extend and protective devices trip.

RustSimu is a free, open-source editor and simulator for **control and power**, **pneumatic** and **hydraulic** circuits. The same app runs on computers (Windows, Linux and macOS), tablets and phones (Android), and it also opens in the browser with nothing to install. It is written in Rust, with a [Slint](https://slint.dev) interface, and inspired by CADe_SIMU.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="Docs/imagens/en/app-escuro.webp">
    <img src="Docs/imagens/en/app-claro.webp" alt="A star-delta starter being simulated in RustSimu" width="820">
  </picture>
</p>

<p align="center"><a href="https://caiojordao84.github.io/RustSimu/">Open in the browser</a> · <a href="#download">Download</a> · <a href="#what-it-does">What it does</a> · <a href="#file-formats">Formats</a> · <a href="#shortcuts">Shortcuts</a> · <a href="#build-from-source">Build</a> · <a href="Docs/README.md">Documentation</a></p>

**New in 0.0.4A:** RustSimu in the browser, calculated voltages and currents, air and oil with pressure and flow, measuring instruments, electronics, DC machines, analog sensors with control loops, a sensor ruler on the cylinder and pictures on the sheet. See [everything that changed](CHANGELOG.md) (in Portuguese).

## Try it in the browser

Open **[caiojordao84.github.io/RustSimu](https://caiojordao84.github.io/RustSimu/)** in a recent browser. It is the same app, with the same parts and the same simulation.

- **Your projects stay in the browser, on that device.** They are not sent anywhere. Clearing the site data deletes them: use **File > Save a copy** (or, on a phone, **Save to device…**) to keep your own file.
- Some browser shortcuts cannot be used, such as `Ctrl + N` and `Ctrl + W`. The `F1` list shows the ones that change.
- A heavy project simulates faster in the installed program.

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

### Simulate

<p align="center"><img src="Docs/imagens/en/ar.webp" alt="An air cylinder retracting during the simulation, next to its electrical control" width="760"></p>

- **Control and power:** three-phase, single-phase and DC supplies; contactors, timers, relays, sensors, variable-frequency drives and soft starters.
- **Calculated values:** the voltage, current and power of each part, in DC, AC and three-phase, with capacitors, semiconductors and fuses that blow along their own curve.
- **Measuring instruments:** voltmeter, ammeter, multimeter, wattmeter and oscilloscope, with a live screen during the simulation.
- **Motors:** direction of rotation, star-delta, Dahlander, wound rotor, DC and stepper motors.
- **Protection:** circuit breakers, fuses and the contactor circuit breaker act on short circuits, and the RCD on earth leakage. The thermal relay is tripped by hand, so you can try it out.
- **Pneumatics and hydraulics:** air and oil in separate circuits, with cylinders, pumps, valves and pressure switches. The tube color shows the pressure, and the reading appears on hover.
- **Analog signals:** pressure, flow and position sensors, proportional valves and PID controllers, to close the loop on a cylinder.
- **Distance rule:** place the sensors anywhere along the cylinder stroke.
- **All connected:** the TAG links solenoids, limit switches and pressure switches to the electrical control, even across sheets.
- **Simulation panel:** the controls and protective devices of every sheet are at hand, with the state of the devices in view. You can pause and advance step by step.

<p align="center"><img src="Docs/imagens/en/malha.webp" alt="An air cylinder in a closed loop, with the controller, the proportional valve and the values in view" width="760"></p>

### Draw quickly

<p align="center"><img src="Docs/imagens/en/blocos.webp" alt="The ready-made blocks window, with a star-delta starter selected" width="760"></p>

- **Ready-made blocks:** place a whole circuit on the sheet, already wired and with tags the project does not use yet: direct-on-line starter, reversing starter, star-delta, latching control, and air and oil cylinders. Save your own too. They are under **Insert > Ready-made blocks**.
- **Connections that make themselves:** drop a part on the wires and it cuts them and sits in series, with one pole or several. Aligned terminals connect, and deleting a contact or a protective device closes the wire again.
- **Wires and tubes at 90°,** attached to the terminals: they follow the part when it is moved, rotated or mirrored. All three phases can be drawn at once, with or without neutral.
- **Wires numbered by potential,** with cross-section and length, and **conductor colors** (L1, L2, L3, N, PE, DC+ and DC−) of your choice.
- **Cables:** draw a line across the wires and each one becomes a core, marked by number or color.
- **Configurable valve:** choose the ports, positions, center and actuators; the drawing and the simulation follow.

### Use your own symbols

<p align="center"><img src="Docs/imagens/en/editor.webp" alt="The symbol editor with a pushbutton open, at rest and actuated" width="760"></p>

- **Symbol editor:** draw a new symbol, or fix the one a part has, with lines, shapes, arcs, text and terminals, plus a second drawing for when it is actuated. The [illustrated guide (PDF)](Docs/utilizador/Guia-Editor-de-Simbolos.en.pdf) explains everything step by step and also opens from **Help**.
- **Your own libraries:** add the symbols of another standard, such as NEMA or ABNT, from `.svg` files. Say which part each drawing stands for and it simulates like that part. The library travels inside the project and moves to another computer as a `.zip`.

### Organize the project

- **Several projects open** at once, each in its own tab. Copy from one and paste into another.
- **Several sheets per project,** in a tree by location and function, such as Panel › Control, with cross-references and terminal numbering based on IEC 60947-1 and IEC 81346.
- **Title blocks made to measure:** pick a template or build your own in a table, with logos and fields that fill themselves in. It also imports and exports QElectroTech `.titleblock` files.
- **Project check** (`F8`): short circuits, circuits with no supply, loose wires, contacts without a coil and repeated terminals; for air and oil, branches with no pressure and solenoids with no command. One tap takes you to the part.

### Get lists and reports

<p align="center"><img src="Docs/imagens/en/relatorios.webp" alt="The reports window, with the list of what is included and a page preview" width="760"></p>

- **Project reports:** cover, sheet index, parts lists, terminal strips, connections and cables. Preview them, then save or print them with the sheets as a PDF, or export them to Excel and CSV.
- **Parts table on the sheet,** for the whole project or just that sheet, that updates itself.
- **Product catalog:** the part number, brand, price, datasheet and photo of what you usually buy, shared by all your projects. Prices update from your supplier's price list, in Excel or CSV, and the printed parts list shows the photo and a QR code that opens the datasheet.

### On computers, tablets and phones

<p align="center">
  <img src="Docs/imagens/en/tablet.webp" alt="A hydraulic press being simulated on a tablet" width="590">
  <img src="Docs/imagens/en/telefone.webp" alt="The simulation on a phone, with the controls below the sheet" width="190">
</p>

- **A single app:** the layout changes with the window size. On a computer you get the menu bar, shortcuts and mouse; on devices, gestures and a side menu.
- **Four languages:** US English, European and Brazilian Portuguese, and Latin American Spanish, under **Settings**. See the [language guide and technical glossary](Docs/utilizador/Idiomas.md) (in Portuguese).
- **Light, dark or system theme.**
- **Recovery:** if the program closes unexpectedly, your unsaved work is offered the next time it opens.

On a computer, the example projects are under **File > Examples** and open as copies.

## File formats

| Format | Open | Save or export | Notes |
| --- | --- | --- | --- |
| `.toml` | Yes | Yes | Default format, with several sheets |
| `.json` | Yes | Yes | With several sheets |
| `.qet` (QElectroTech) | Yes | Yes | With several sheets |
| `.cad` (CADe_SIMU) | Yes | Export only | Holds one sheet, without pneumatics or hydraulics |
| `.ct` (FluidSIM) | Yes | No | Import only, for pneumatic and electropneumatic circuits |
| PDF, SVG, DXF, PNG, JPEG, BMP | No | Export only | The PDF can hold the whole project |

When you open a file from another program, or export to `.cad`, a report shows what was converted, what was kept only as a drawing and what was left out.

The [Projetos](Projetos) folder has ready-made examples: direct-on-line starting, reversing, star-delta, an electropneumatic cycle and an electrohydraulic press, air and oil power units, and cylinders with controlled position.

## Shortcuts

In the program, `F1` shows this list or, in the symbol editor, its own. On a Mac, use `Cmd` instead of `Ctrl`.

<details>
<summary>Show all shortcuts</summary>

| Action | Shortcut |
| --- | --- |
| Start or stop the simulation | `F5` |
| Pause or resume | `F6` |
| Advance one step | `F7` |
| Select or cancel the action | `Esc` |
| Wire / tube / text | `W` / `P` / `T` |
| Search for a part | `/` |
| Repeat the last part or block | `Enter` |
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
| Check the project | `F8` |
| Sheet tree | `F9` |
| New / open | `Ctrl + N` / `Ctrl + O` |
| Save / save as | `Ctrl + S` / `Ctrl + Shift + S` |
| Save a copy | `Ctrl + Alt + S` |
| Export / print | `Ctrl + E` / `Ctrl + P` |
| Close the project | `Ctrl + W` |
| Next / previous project | `Ctrl + Tab` / `Ctrl + Shift + Tab` |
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
| Sheet properties | Double-click the title block |
| Pan the sheet | Middle button, or `Space` + drag |
| Zoom at the cursor / pan horizontally | Wheel / `Shift` + wheel |
| Box selection | Drag on an empty area |
| Add to or remove from the selection | `Ctrl` + click |
| Drag a copy | `Ctrl` + drag a part |
| Select the part underneath | `Alt` + click |
| Resize a panel | Drag its edge |
| Straight line, square or circle | `Shift` while drawing shapes |

</details>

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

For Android, `packaging/android/build-apk.sh` builds a test APK (Android 8 or later, arm64). It needs the JDK and the Android SDK and NDK.

For the browser page, `packaging/web/build-web.sh` builds the `dist/web` folder. It needs the Rust target `wasm32-unknown-unknown` and `wasm-bindgen` in the `Cargo.lock` version. To view it:

```bash
python3 -m http.server -d dist/web 8080
```

Before submitting a change:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
```

CI repeats the tests on Linux, Windows and macOS. The development rules are in [AGENTS.md](AGENTS.md), and the documentation, with the decisions, the standards and the history, in [Docs](Docs/README.md) (all in Portuguese). Each code folder has its own README.

## Repository layout

The **core** does not depend on any interface: it holds the parts, the simulation, the files and the editing rules. The Slint **app** shows it on computers and devices.

```text
├── crates/rustsimu-app/        # The app, in Slint
├── crates/rustsimu-core/       # Core: model, symbols, simulation, i18n, export
├── crates/fluidos/             # Air and oil calculations
├── crates/ct-parser/           # FluidSIM file reader
├── simbolos/                   # Built-in symbols: the IEC and QET libraries
├── Projetos/                   # Examples
├── packaging/                  # Packages for Windows, Linux, macOS, Android and the browser
└── Docs/                       # Documentation
```

## License

RustSimu is free software, distributed under the **GNU General Public License, version 3 or later** (GPL-3.0-or-later). The full text is in [LICENSE](LICENSE).

Anyone may use, study, copy, modify and redistribute the program, including commercially. Whoever distributes it, modified or not, must keep the same license and make the source code available. The program comes with no warranty of any kind.

Third-party parts, under their own compatible licenses:

- [Slint](https://slint.dev), used under the GPLv3;
- symbols from the [QElectroTech](https://qelectrotech.org) collection (`simbolos/QET`), converted to `.svg`, [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/) license;
- the Inter typeface (`assets/fonts`), SIL Open Font License 1.1.
