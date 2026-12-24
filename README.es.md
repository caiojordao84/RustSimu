<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logos/LogoH-escuro.svg">
    <img src="logos/LogoH.svg" alt="RustSimu" width="480">
  </picture>
</p>

<p align="center"><a href="README.md">Português (Portugal)</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <strong>Español</strong> · <a href="README.en.md">English</a></p>

# RustSimu

Editor y simulador de circuitos de **mando y potencia**, **neumática** e **hidráulica**, escrito en Rust con interfaz en [Slint](https://slint.dev) e inspirado en CADe_SIMU. La misma aplicación sirve para computadora (Windows, Linux y macOS), tableta y teléfono (Android).

Dibuje el esquema, presione `F5` y vea funcionar el circuito: los contactores se cierran, los motores giran, los cilindros avanzan y las protecciones se disparan.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="Docs/imagens/app-escuro.png">
    <img src="Docs/imagens/app-claro.png" alt="Un arranque estrella-triángulo en simulación en RustSimu" width="760">
  </picture>
</p>

## Descargar

Los paquetes están en la [página de versiones](https://github.com/caiojordao84/RustSimu/releases). No hace falta tener Rust instalado.

> [!NOTE]
> A partir de la versión 0.0.2, los paquetes traen esta aplicación. Los anteriores, hasta la v0.4.0-demo, traen la interfaz antigua, hecha en Iced.

| Sistema | Archivo | Cómo usarlo |
| --- | --- | --- |
| Windows | `RustSimu-windows-x86_64-setup.exe` | Instalador por usuario, sin contraseña de administrador |
| Windows | `RustSimu-windows-x86_64-portable.zip` | Extraiga todo, incluso en una memoria USB, y abra `RustSimu.exe` |
| Linux | `RustSimu-linux-x86_64.AppImage` | `chmod +x` y ejecute |
| Linux | `.deb`, `.rpm`, `.tar.gz` | Debian 12 y Ubuntu 22.04 o posteriores, Fedora y openSUSE, o versión portátil |
| macOS 11 o posterior | `RustSimu-macos-universal.dmg` | Arrastre a Aplicaciones (Apple Silicon e Intel) |
| Android 8 o posterior | `RustSimu-android-arm64.apk` | Vea [Instalar en Android](#instalar-en-android) (dispositivos de 64 bits) |

**Si el sistema avisa la primera vez que lo abre:**

- **Windows (SmartScreen):** haga clic en «Más información» y en «Ejecutar de todas formas». El Control inteligente de aplicaciones de Windows 11 no ofrece esa opción y bloquea programas sin firma digital.
- **Computadoras escolares con AppLocker:** pida al administrador que ejecute el instalador una vez y elija instalar para todos los usuarios.
- **macOS:** intente abrirlo una vez y vaya a Configuración del Sistema → Privacidad y seguridad → «Abrir de todos modos». Hasta macOS 14, basta con hacer clic derecho y elegir «Abrir».

### Instalar en Android

RustSimu no está en Play Store. Se instala con el archivo APK:

1. En el teléfono o la tableta, abra la [página de versiones](https://github.com/caiojordao84/RustSimu/releases) y descargue `RustSimu-android-arm64.apk`.
2. Abra el archivo desde la notificación o desde la aplicación Archivos.
3. Android pide autorización: toque **Ajustes**, active **Permitir desde esta fuente** y vuelva atrás.
4. Toque **Instalar**. Si Play Protect avisa que no conoce la aplicación, elija instalar de todos modos.
5. Después de instalar, puede quitar la autorización en Ajustes → Aplicaciones → Acceso especial → Instalar aplicaciones desconocidas.

Los nombres de los menús cambian un poco según la marca.

**Si Android dice que el desarrollador no está verificado:** Google está introduciendo [nuevas reglas](https://developer.android.com/developer-verification), empezando por Brasil, Indonesia, Singapur y Tailandia. Hay dos formas de instalar:

- **En el dispositivo:** active las Opciones para desarrolladores (toque siete veces el número de compilación, en Acerca del teléfono), abra **Apps de desarrolladores no verificados** y siga los pasos. Android pide reiniciar y esperar un día.
- **Con una computadora, sin espera:** active la depuración USB, conecte el dispositivo y ejecute `adb install -r RustSimu-android-arm64.apk`.

**Actualizar:** instale el APK nuevo encima; los proyectos se conservan. Si aparece «Aplicación no instalada», la versión anterior tiene otra firma y hay que desinstalarla. **Desinstalar borra los proyectos guardados en la aplicación:** antes use **Guardar en el dispositivo…** en cada uno.

## Qué hace

### Simulación

- **Mando y potencia:** alimentación trifásica, monofásica y de corriente continua; contactores, temporizadores, relés, sensores, variadores de frecuencia y arrancadores suaves.
- **Motores:** sentido de giro, estrella-triángulo, Dahlander, rotor bobinado, corriente continua y motor paso a paso.
- **Protecciones:** los interruptores, los fusibles y el contactor disyuntor actúan en cortocircuito, el diferencial actúa en fuga a tierra, y el relé térmico y el contactor disyuntor pueden dispararse durante la simulación.
- **Neumática e hidráulica:** aire y aceite en circuitos separados, con cilindros, bombas, válvulas y presostatos. El color del tubo muestra la presión, y la lectura aparece al pasar el ratón.
- **Circuitos mixtos:** el TAG une solenoides, finales de carrera y presostatos al mando eléctrico, incluso en hojas diferentes.
- **Panel de simulación:** los mandos y las protecciones de todas las hojas están a mano, con el estado de los aparatos de la hoja abierta siempre a la vista. Se puede pausar y avanzar paso a paso.

### Dibujo

- **Biblioteca con búsqueda:** componentes eléctricos, neumáticos e hidráulicos propios, y más símbolos que aparecen al buscar.
- **Válvula configurable:** vías, posiciones, centros y accionamientos elegidos en las propiedades; el dibujo y la simulación los siguen.
- **Cables y tubos a 90°,** unidos a los bornes. Acompañan al componente cuando se mueve, gira o refleja.
- **Colores de los conductores** (L1, L2, L3, N, PE, CC+ y CC−) a su elección.
- **Varias hojas por proyecto,** con referencias cruzadas y numeración de bornes según IEC 60947-1 e IEC 81346.
- **Lista de componentes automática,** con modelo, marca, precio, subtotales y total. Se exporta a CSV o junto con el PDF.

### Computadora, tableta y teléfono

<img src="Docs/imagens/app-telefone.png" alt="La simulación en un teléfono" width="220" align="right">

- **Una sola aplicación:** la disposición cambia con el tamaño de la ventana. En la computadora hay barra de menús, atajos y ratón; en los dispositivos, gestos y un menú lateral.
- **Cuatro idiomas:** español latinoamericano, portugués de Portugal y de Brasil, e inglés de EE. UU., en **Configuración**. Vea la [guía de idiomas y el glosario técnico](Docs/Idiomas.md) (en portugués).
- **Tema claro, oscuro o del sistema.**
- **Recuperación:** si el programa se cierra de repente, ofrece el trabajo sin guardar la próxima vez que se abre.

Por ahora, el editor de símbolos y las bibliotecas `.lib` solo existen en la interfaz anterior. Los proyectos de ejemplo están en **Archivo > Ejemplos** y se abren como copia.

<br clear="right">

## Formatos de archivo

| Formato | Abrir | Guardar o exportar | Observaciones |
| --- | --- | --- | --- |
| `.toml` | Sí | Sí | Formato predeterminado, con varias hojas |
| `.json` | Sí | Sí | Con varias hojas |
| `.qet` (QElectroTech) | Sí | Sí | Con varias hojas |
| `.cad` (CADe_SIMU) | Sí | Solo exportación | Lleva una hoja, sin neumática ni hidráulica |
| `.ct` (FluidSIM) | Sí | No | Solo importación de circuitos neumáticos |
| PDF, SVG, DXF, PNG, JPEG, BMP | No | Solo exportación | El PDF puede llevar todo el proyecto |

Al abrir un archivo de otro programa, o al exportar a `.cad`, un informe muestra qué se convirtió, qué quedó solo como dibujo y qué quedó fuera.

La carpeta [Projetos](Projetos) trae ejemplos listos: arranque directo, inversión de giro, estrella-triángulo, un ciclo electroneumático y una prensa electrohidráulica.

## Atajos

En el programa, `F1` muestra esta lista. En Mac, use `Cmd` en lugar de `Ctrl`.

| Acción | Atajo |
| --- | --- |
| Iniciar o detener la simulación | `F5` |
| Pausar o continuar | `F6` |
| Avanzar un paso | `F7` |
| Seleccionar o cancelar la acción | `Esc` |
| Cable / tubo / texto | `W` / `P` / `T` |
| Buscar un componente | `/` |
| Repetir el último componente | `Enter` |
| Girar / girar al revés | `R` / `Shift + R` |
| Reflejar en horizontal / en vertical | `H` / `V` |
| Mover la selección 1 / 5 pasos | Flechas / `Shift` + flechas |
| Eliminar | `Delete` o `Backspace` |
| Deshacer / rehacer | `Ctrl + Z` / `Ctrl + Y` o `Ctrl + Shift + Z` |
| Cortar / copiar / pegar | `Ctrl + X` / `Ctrl + C` / `Ctrl + V` |
| Pegar en la misma posición | `Ctrl + Shift + V` |
| Duplicar | `Ctrl + D` |
| Agrupar / desagrupar | `Ctrl + G` / `Ctrl + Shift + G` |
| Seleccionar todo / nada | `Ctrl + A` / `Ctrl + Shift + A` |
| Copiar / pegar el TAG y los bornes | `Ctrl + Alt + C` / `Ctrl + Alt + V` |
| Buscar referencias cruzadas | `Ctrl + F` |
| Nuevo / abrir | `Ctrl + N` / `Ctrl + O` |
| Guardar / guardar como | `Ctrl + S` / `Ctrl + Shift + S` |
| Guardar una copia | `Ctrl + Alt + S` |
| Exportar / imprimir | `Ctrl + E` / `Ctrl + P` |
| Cerrar el proyecto | `Ctrl + W` |
| Nueva hoja | `Ctrl + T` |
| Hoja anterior / siguiente | `Ctrl + PgUp` / `Ctrl + PgDn` |
| Ajustar a la hoja | `F` o `Ctrl + 9` |
| Ajustar al dibujo | `Ctrl + 8` |
| Zoom al 100 % | `Ctrl + 0` |
| Ampliar / reducir | `Ctrl + +` / `Ctrl + -` |
| Lista de atajos | `F1` |

Con el ratón:

| Acción | Atajo |
| --- | --- |
| Menú contextual, o cancelar la acción en curso | Botón derecho |
| Editar el TAG y el valor | Doble clic en un componente |
| Desplazar la hoja | Botón central, o `Espacio` + arrastrar |
| Zoom en el cursor / desplazar en horizontal | Rueda / `Shift` + rueda |
| Selección por recuadro | Arrastrar en un espacio vacío |
| Añadir o quitar de la selección | `Ctrl` + clic |
| Arrastrar una copia | `Ctrl` + arrastrar un componente |
| Seleccionar el componente de abajo | `Alt` + clic |
| Línea recta, cuadrado o círculo | `Shift` al dibujar formas |

## Compilar desde el código

1. Instale [Rust](https://rustup.rs), versión 1.96 o posterior.
2. En Linux, instale las bibliotecas del sistema:

   ```bash
   # Debian, Ubuntu
   sudo apt install pkg-config libxkbcommon-dev libfontconfig1-dev
   # Fedora
   sudo dnf install pkgconf-pkg-config libxkbcommon-devel fontconfig-devel
   # Arch Linux
   sudo pacman -S pkgconf libxkbcommon fontconfig
   ```

3. En la carpeta del proyecto, compile y abra la aplicación (`rustsimu-app`):

   ```bash
   cargo run --release
   ```

Para Android, `packaging/android/build-apk.sh` genera un APK de pruebas (Android 8 o posterior, arm64). Necesita el JDK y el SDK y NDK de Android. La interfaz anterior se abre con `cargo run --release -p cade-simu-rs --bin cade-simu-rs`.

Antes de enviar un cambio:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

El CI repite las pruebas en Linux, Windows y macOS. Las reglas de desarrollo están en [AGENTS.md](AGENTS.md), y el historial y los límites conocidos, en [Docs/Plano-Reconstrucao.md](Docs/Plano-Reconstrucao.md) (ambos en portugués).

## Estructura del repositorio

El **núcleo** no depende de ninguna interfaz: contiene los componentes, la simulación, los archivos y las reglas de edición. La **aplicación** en Slint lo muestra en la computadora y en los dispositivos. La interfaz anterior, en Iced, se mantiene hasta que la nueva lo tenga todo.

```text
├── crates/rustsimu-app/        # La aplicación, en Slint
├── crates/rustsimu-core/       # Núcleo: modelo, símbolos, simulación, i18n, exportación
├── crates/ct-parser/           # Lector de FluidSIM y cálculo de aire y aceite
├── src/                        # Interfaz anterior para computadora, en Iced
├── vendor/iced_tiny_skia/      # Renderizador por software de Iced, con correcciones
├── symbols_qet/                # Símbolos SVG y catálogo
├── Projetos/                   # Ejemplos
├── packaging/                  # Paquetes para Windows, Linux, macOS y Android
├── tests/                      # Pruebas de integración
└── Docs/                       # Documentación
```

## Licencia

RustSimu es software libre, distribuido bajo la **GNU General Public License, versión 3 o posterior** (GPL-3.0-or-later). El texto completo está en [LICENSE](LICENSE).

Cualquier persona puede usar, estudiar, copiar, modificar y redistribuir el programa, incluso con fines comerciales. Quien lo distribuya, modificado o no, debe mantener la misma licencia y ofrecer el código fuente. El programa se ofrece sin garantía de ningún tipo.

Partes de terceros, con licencias propias compatibles:

- [Slint](https://slint.dev), usado bajo la GPLv3;
- símbolos de la colección de [QElectroTech](https://qelectrotech.org), que mantienen la licencia de la colección original;
- `vendor/iced_tiny_skia`: copia corregida del renderizador de [Iced](https://github.com/iced-rs/iced), licencia MIT;
- tipografía Inter (`assets/fonts`), licencia SIL Open Font License 1.1.
