<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logos/LogoH-escuro.svg">
    <img src="logos/LogoH.svg" alt="RustSimu" width="480">
  </picture>
</p>

<p align="center"><a href="README.md">Português (Portugal)</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <strong>Español</strong> · <a href="README.en.md">English</a></p>

# RustSimu

Dibuje el esquema, presione `F5` y vea funcionar el circuito: los contactores se cierran, los motores giran, los cilindros avanzan y las protecciones se disparan.

RustSimu es un editor y simulador libre de circuitos de **mando y potencia**, **neumática** e **hidráulica**. La misma aplicación sirve para computadora (Windows, Linux y macOS), tableta y teléfono (Android), y también se abre en el navegador, sin instalar nada. Está escrito en Rust, con la interfaz en [Slint](https://slint.dev), e inspirado en CADe_SIMU.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="Docs/imagens/es/app-escuro.webp">
    <img src="Docs/imagens/es/app-claro.webp" alt="Un arranque estrella-triángulo en simulación en RustSimu" width="820">
  </picture>
</p>

<p align="center"><a href="https://caiojordao84.github.io/RustSimu/">Abrir en el navegador</a> · <a href="#descargar">Descargar</a> · <a href="#qué-hace">Qué hace</a> · <a href="#formatos-de-archivo">Formatos</a> · <a href="#atajos">Atajos</a> · <a href="#compilar-desde-el-código">Compilar</a> · <a href="Docs/README.md">Documentación</a></p>

**Nuevo en la 0.0.4A:** RustSimu en el navegador, tensiones y corrientes calculadas, aire y aceite con presión y caudal, instrumentos de medición, electrónica, máquinas de corriente continua, sensores analógicos con lazos de control, regla de sensores en el cilindro e imágenes en la hoja. Vea [todo lo que cambió](CHANGELOG.md) (en portugués).

## Probar en el navegador

Abra **[caiojordao84.github.io/RustSimu](https://caiojordao84.github.io/RustSimu/)** en un navegador reciente. Es la misma aplicación, con los mismos componentes y la misma simulación.

- **Los proyectos quedan en el navegador, en ese dispositivo.** No se envían a ningún lado. Si borra los datos del sitio, se pierden: use **Archivo > Guardar una copia** (o, en el teléfono, **Guardar en el dispositivo…**) para tener un archivo propio.
- Algunos atajos del navegador no se pueden usar, como `Ctrl + N` y `Ctrl + W`. Los que cambian están en la lista de `F1`.
- Un proyecto pesado se simula más rápido en el programa instalado.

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

### Simular

<p align="center"><img src="Docs/imagens/es/ar.webp" alt="Un cilindro de aire retrocediendo durante la simulación, con el mando eléctrico al lado" width="760"></p>

- **Mando y potencia:** alimentación trifásica, monofásica y de corriente continua; contactores, temporizadores, relés, sensores, variadores de frecuencia y arrancadores suaves.
- **Valores calculados:** la tensión, la corriente y la potencia de cada componente, en continua, alterna y trifásica, con capacitores, semiconductores y fusibles que se funden según su curva.
- **Instrumentos de medición:** voltímetro, amperímetro, multímetro, vatímetro y osciloscopio, con la pantalla en marcha durante la simulación.
- **Motores:** sentido de giro, estrella-triángulo, Dahlander, rotor bobinado, corriente continua y motor paso a paso.
- **Protecciones:** los interruptores, los fusibles y el contactor disyuntor actúan en cortocircuito, y el diferencial en fuga a tierra. El relé térmico se dispara a mano, para probar.
- **Neumática e hidráulica:** aire y aceite en circuitos separados, con cilindros, bombas, válvulas y presostatos. El color del tubo muestra la presión, y la lectura aparece al pasar el ratón.
- **Señales analógicas:** sensores de presión, caudal y posición, válvulas proporcionales y controladores PID, para cerrar el lazo de un cilindro.
- **Regla de distancias:** ponga los sensores donde quiera a lo largo de la carrera del cilindro.
- **Todo conectado:** el TAG une solenoides, finales de carrera y presostatos al mando eléctrico, incluso en hojas diferentes.
- **Panel de simulación:** los mandos y las protecciones de todas las hojas están a mano, con el estado de los aparatos a la vista. Se puede pausar y avanzar paso a paso.

<p align="center"><img src="Docs/imagens/es/malha.webp" alt="Un cilindro de aire en lazo cerrado, con el controlador, la válvula proporcional y los valores a la vista" width="760"></p>

### Dibujar rápido

<p align="center"><img src="Docs/imagens/es/blocos.webp" alt="La ventana de bloques listos, con un arranque estrella-triángulo elegido" width="760"></p>

- **Bloques listos:** coloque en la hoja un circuito entero, ya conectado y con TAGs que el proyecto aún no tiene: arranque directo, inversión de marcha, estrella-triángulo, mando con autorretención y cilindros de aire y de aceite. Guarde también los suyos. Están en **Insertar > Bloques listos**.
- **Conexiones que se hacen solas:** un componente soltado sobre los cables los corta y queda en serie, con uno o varios polos. Los bornes alineados se conectan, y al eliminar un contacto o una protección el cable se vuelve a cerrar.
- **Cables y tubos a 90°,** unidos a los bornes: acompañan al componente cuando se mueve, gira o refleja. Las tres fases se trazan de una vez, con o sin neutro.
- **Cables numerados por potencial,** con sección y longitud, y los **colores de los conductores** (L1, L2, L3, N, PE, CC+ y CC−) a su elección.
- **Cables multiconductores:** un trazo sobre los cables convierte cada uno en un conductor, con número o color.
- **Válvula configurable:** elija las vías, las posiciones, el centro y los accionamientos; el dibujo y la simulación los siguen.

### Usar sus propios símbolos

<p align="center"><img src="Docs/imagens/es/editor.webp" alt="El editor de símbolos con un pulsador abierto, en reposo y accionado" width="760"></p>

- **Editor de símbolos:** dibuje un símbolo nuevo, o corrija el de un componente, con líneas, figuras, arcos, texto y bornes, y un segundo dibujo para cuando está accionado. La [guía ilustrada (PDF)](Docs/utilizador/Guia-Editor-de-Simbolos.es.pdf) lo explica todo paso a paso y también se abre en **Ayuda**.
- **Sus bibliotecas:** agregue los símbolos de otra norma, como NEMA o ABNT, a partir de archivos `.svg`. Indique de qué componente es cada dibujo y se simula como él. La biblioteca viaja dentro del proyecto y pasa a otra computadora en un `.zip`.

### Organizar el proyecto

- **Varios proyectos abiertos** a la vez, cada uno en su pestaña. Copie de uno y pegue en otro.
- **Varias hojas por proyecto,** en un árbol por ubicación y por función, como Cuadro › Mando, con referencias cruzadas y numeración de bornes según IEC 60947-1 e IEC 81346.
- **Rótulo (cajetín) a su medida:** elija un modelo o haga el suyo en una tabla, con campos que se rellenan solos y logotipos. También importa y exporta `.titleblock` de QElectroTech.
- **Verificación del proyecto** (`F8`): cortocircuitos, circuitos sin alimentación, cables sueltos, contactos sin bobina y bornes repetidos; en aire y aceite, ramales sin presión y solenoides sin mando. Un toque lleva al componente.

### Sacar listas e informes

<p align="center"><img src="Docs/imagens/es/relatorios.webp" alt="La ventana de informes, con la lista de lo que entra y la vista previa de una página" width="760"></p>

- **Informes del proyecto:** portada, índice de hojas, listas de componentes, borneras, conexiones y cables multiconductores. Se ven antes de generar el PDF o de imprimirlos junto con las hojas, y se exportan a Excel y CSV.
- **Tabla de materiales en la hoja,** de todo el proyecto o solo de esa hoja, que se actualiza sola.
- **Catálogo de artículos:** la referencia, la marca, el precio, la ficha técnica y la foto de lo que suele comprar, para usarlos en todos los proyectos. Los precios se actualizan con la tabla del proveedor, en Excel o CSV, y la lista de componentes impresa lleva la foto y un código QR hacia la ficha técnica.

### En la computadora, la tableta y el teléfono

<p align="center">
  <img src="Docs/imagens/es/tablet.webp" alt="Una prensa hidráulica en simulación en una tableta" width="590">
  <img src="Docs/imagens/es/telefone.webp" alt="La simulación en un teléfono, con los mandos debajo de la hoja" width="190">
</p>

- **Una sola aplicación:** la disposición cambia con el tamaño de la ventana. En la computadora hay barra de menús, atajos y ratón; en los dispositivos, gestos y un menú lateral.
- **Cuatro idiomas:** español latinoamericano, portugués de Portugal y de Brasil, e inglés de EE. UU., en **Configuración**. Vea la [guía de idiomas y el glosario técnico](Docs/utilizador/Idiomas.md) (en portugués).
- **Tema claro, oscuro o del sistema.**
- **Recuperación:** si el programa se cierra de repente, ofrece el trabajo sin guardar la próxima vez que se abre.

En la computadora, los proyectos de ejemplo están en **Archivo > Ejemplos** y se abren como copia.

## Formatos de archivo

| Formato | Abrir | Guardar o exportar | Observaciones |
| --- | --- | --- | --- |
| `.toml` | Sí | Sí | Formato predeterminado, con varias hojas |
| `.json` | Sí | Sí | Con varias hojas |
| `.qet` (QElectroTech) | Sí | Sí | Con varias hojas |
| `.cad` (CADe_SIMU) | Sí | Solo exportación | Lleva una hoja, sin neumática ni hidráulica |
| `.ct` (FluidSIM) | Sí | No | Solo importación, de circuitos neumáticos y electroneumáticos |
| PDF, SVG, DXF, PNG, JPEG, BMP | No | Solo exportación | El PDF puede llevar todo el proyecto |

Al abrir un archivo de otro programa, o al exportar a `.cad`, un informe muestra qué se convirtió, qué quedó solo como dibujo y qué quedó fuera.

La carpeta [Projetos](Projetos) trae ejemplos listos: arranque directo, inversión de giro, estrella-triángulo, un ciclo electroneumático y una prensa electrohidráulica, centrales de aire y de aceite, y cilindros con posición controlada.

## Atajos

En el programa, `F1` muestra esta lista o, en el editor de símbolos, la suya. En Mac, use `Cmd` en lugar de `Ctrl`.

<details>
<summary>Ver todos los atajos</summary>

| Acción | Atajo |
| --- | --- |
| Iniciar o detener la simulación | `F5` |
| Pausar o continuar | `F6` |
| Avanzar un paso | `F7` |
| Seleccionar o cancelar la acción | `Esc` |
| Cable / tubo / texto | `W` / `P` / `T` |
| Buscar un componente | `/` |
| Repetir el último componente o el último bloque | `Enter` |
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
| Verificar el proyecto | `F8` |
| Árbol de hojas | `F9` |
| Nuevo / abrir | `Ctrl + N` / `Ctrl + O` |
| Guardar / guardar como | `Ctrl + S` / `Ctrl + Shift + S` |
| Guardar una copia | `Ctrl + Alt + S` |
| Exportar / imprimir | `Ctrl + E` / `Ctrl + P` |
| Cerrar el proyecto | `Ctrl + W` |
| Proyecto siguiente / anterior | `Ctrl + Tab` / `Ctrl + Shift + Tab` |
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
| Propiedades de la hoja | Doble clic en el rótulo |
| Desplazar la hoja | Botón central, o `Espacio` + arrastrar |
| Zoom en el cursor / desplazar en horizontal | Rueda / `Shift` + rueda |
| Selección por recuadro | Arrastrar en un espacio vacío |
| Añadir o quitar de la selección | `Ctrl` + clic |
| Arrastrar una copia | `Ctrl` + arrastrar un componente |
| Seleccionar el componente de abajo | `Alt` + clic |
| Cambiar el ancho de un panel | Arrastrar su borde |
| Línea recta, cuadrado o círculo | `Shift` al dibujar formas |

</details>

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

Para Android, `packaging/android/build-apk.sh` genera un APK de pruebas (Android 8 o posterior, arm64). Necesita el JDK y el SDK y NDK de Android.

Para la página del navegador, `packaging/web/build-web.sh` genera la carpeta `dist/web`. Necesita el destino `wasm32-unknown-unknown` de Rust y `wasm-bindgen` en la versión del `Cargo.lock`. Para verla:

```bash
python3 -m http.server -d dist/web 8080
```

Antes de enviar un cambio:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
```

El CI repite las pruebas en Linux, Windows y macOS. Las reglas de desarrollo están en [AGENTS.md](AGENTS.md), y la documentación, con las decisiones, las normas y el historial, en [Docs](Docs/README.md) (todo en portugués). Cada carpeta de código tiene su README.

## Estructura del repositorio

El **núcleo** no depende de ninguna interfaz: contiene los componentes, la simulación, los archivos y las reglas de edición. La **aplicación** en Slint lo muestra en la computadora y en los dispositivos.

```text
├── crates/rustsimu-app/        # La aplicación, en Slint
├── crates/rustsimu-core/       # Núcleo: modelo, símbolos, simulación, i18n, exportación
├── crates/fluidos/             # Cálculo de aire y de aceite
├── crates/ct-parser/           # Lector de los archivos de FluidSIM
├── simbolos/                   # Símbolos del programa: bibliotecas IEC y QET
├── Projetos/                   # Ejemplos
├── packaging/                  # Paquetes para Windows, Linux, macOS, Android y navegador
└── Docs/                       # Documentación
```

## Licencia

RustSimu es software libre, distribuido bajo la **GNU General Public License, versión 3 o posterior** (GPL-3.0-or-later). El texto completo está en [LICENSE](LICENSE).

Cualquier persona puede usar, estudiar, copiar, modificar y redistribuir el programa, incluso con fines comerciales. Quien lo distribuya, modificado o no, debe mantener la misma licencia y ofrecer el código fuente. El programa se ofrece sin garantía de ningún tipo.

Partes de terceros, con licencias propias compatibles:

- [Slint](https://slint.dev), usado bajo la GPLv3;
- símbolos de la colección de [QElectroTech](https://qelectrotech.org) (`simbolos/QET`), convertidos a `.svg`, licencia [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/);
- tipografía Inter (`assets/fonts`), licencia SIL Open Font License 1.1.
