---
title: Laboratorio
---

Aquí escribes tus propios programas y ves lo que piensa de ellos el compilador. Hay tres sitios donde ejecutarlos, de más cómodo a más completo. Empieza por el primero.

## 1 · Desde esta página

Elige un ejemplo del libro o escribe el tuyo, y pulsa **Ejecutar**. No se instala nada.

```{anywidget} ../widgets/laboratorio.mjs
{"config":{"idea":"","ejemplo":"06-propiedad-4"}}
```

El programa no se ejecuta en tu navegador. Viaja al [Rust Playground](https://play.rust-lang.org), el compilador en línea del propio proyecto Rust, y allí lo compila el Rust estable de verdad, el mismo de este libro. El nombre de la versión sale arriba del visualizador, en la etiqueta.

Lo que contesta el Playground es texto, el mismo que verías en tu terminal. El laboratorio lee ese texto, saca de él cada error con sus marcas y sus etiquetas, y lo dibuja sobre tu código con el visualizador de los capítulos. Si no compila, lo recorres marca a marca, como los errores del libro. Las etiquetas que el libro ya ha explicado salen traducidas.

Un lector de texto podría equivocarse sin que nadie lo notara. Por eso se comprueba con todos los programas del libro. Cada uno se compila dos veces: una con la salida de texto, la del Playground, y otra con los datos de rustc, que dicen exactamente dónde está cada marca. El laboratorio tiene que sacar del texto lo mismo que dicen los datos. La cifra de hoy está debajo del visualizador.

Los botones hacen lo mismo que en tu ordenador:

| Botón | En tu ordenador | Qué hace |
|---|---|---|
| **Ejecutar** | `cargo run` | Compila y ejecuta. Si compila con avisos, los recorres. Si el programa entra en pánico, marca la línea. |
| **Clippy** | `cargo clippy` | El lápiz rojo del capítulo 23: las notas al margen. |
| **Miri** | `cargo +nightly miri run` | El aparato que pita del capítulo 21: ejecuta el programa vigilando cada acceso a la memoria. |
| **Formatear** | `cargo fmt` | Escribe el programa como lo escribe todo el mundo en Rust. |

Lo que no tiene el laboratorio es la memoria paso a paso de los capítulos. Para eso hace falta gdb, que solo puede ejecutar el programa en tu ordenador. Las trazas de los capítulos se hicieron así.

El Playground también pone límites, para que nadie lo use mal y siempre haya sitio para todos. Tu programa no puede conectarse a internet, y tiene poco tiempo y poca memoria. Desde esta página, además, no puede leer lo que escribes con el teclado. Por eso los ejemplos que leen la entrada o un archivo, como el *Quijote* del capítulo 26, no están en la lista. Lo que sí tiene son los cien *crates* más descargados de crates.io, como `rand`, `semver` y `tokio`, que puedes usar con un `use`.

## 2 · En el Playground

Para trabajar allí con todo, usa el enlace que hay debajo de los botones. Abre el [Rust Playground](https://play.rust-lang.org) con tu programa, en Rust estable, modo *debug* y edición 2024, como el libro.

Allí puedes elegir la versión de Rust (estable, beta o nocturna), compilar con optimizaciones (*release*), escribirle al programa mientras se ejecuta, ver el ensamblador del capítulo 18 o el MIR del capítulo 17, y compartir tu programa con un enlace. Lo que no tiene es el visualizador.

## 3 · En tu ordenador

Para trabajar como en el libro, con Cargo, gdb y tus propios archivos, instala Rust con [rustup](https://rustup.rs), el instalador oficial.

- **Linux y macOS**: escribe en la terminal `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh` y sigue las instrucciones.
- **Windows**: descarga `rustup-init.exe` desde [rustup.rs](https://rustup.rs) y ejecútalo. Puede pedirte que instales antes las herramientas de compilación de Visual Studio: la propia página te dice cómo. Si usas WSL, Linux dentro de Windows, sigue los pasos de Linux.

rustup instala el Rust estable con Cargo, Clippy y rustfmt. Para tener la misma versión que el libro, escribe `rustup toolchain install 1.100.1`. Y para Miri, que vive en la versión nocturna, `rustup +nightly component add miri`.

Después, cada programa es un proyecto de Cargo:

```bash
cargo new mi_programa
cd mi_programa
cargo run
```

Escribe tu programa en `src/main.rs`. `cargo clippy` le pasa el lápiz rojo y `cargo +nightly miri run` lo ejecuta con Miri. Y para verlo por dentro, como en los visualizadores, usa gdb con el envoltorio que trae Rust: `rust-gdb target/debug/mi_programa`.
