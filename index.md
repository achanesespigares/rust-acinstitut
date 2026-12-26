---
title: Mirar y ver · Rust
subtitle: cómo piensa tu código
---

Un libro para aprender Rust viendo cómo piensa cada programa: línea a línea, con la memoria a la vista y **sabiendo en todo momento de quién es cada dato**. Es parte de una colección, con los libros de Python, R, Julia, SageMath, Lean 4, MATLAB, SQL y C, y está hecho con el mismo método. Cada idea parte de una situación cotidiana, se construye con código y se comprueba visualizando la ejecución.

Casi todos los lenguajes eligen entre dos caminos. En unos, como C, la memoria es cosa tuya: eres rápido, y un descuido se paga caro. En otros, como Python, alguien recoge por ti: es cómodo, y cuesta tiempo. Rust encontró un tercer camino. **Cada dato tiene un dueño**; cuando el dueño desaparece, el dato se libera. Y quien vigila que nadie haga trampas es el compilador, antes de que el programa se ponga en marcha.

Esa idea, la **propiedad**, es la que más cuesta a quien empieza, porque no se ve: ocurre dentro del compilador. En este libro se ve.

Todo el libro usa **Rust 1.100**, con la edición 2024. No hace falta saber C: lo que Rust toma de él se explica aquí.

## Un libro, dos rutas

Como los programas del IB con su nivel medio y su nivel superior, este libro tiene **dos rutas** que conviven en las mismas páginas.

- La **ruta base** es la que sigue todo el mundo: la idea con un ejemplo hecho, el programa visualizado línea a línea y los ejercicios. Sirve para clase y para aprender solo.
- Los apartados **A fondo** llevan una cápsula negra. Cuentan qué hace el compilador por dentro y cómo se trabaja con Rust como profesional. Se pueden saltar sin perder el hilo.

Elige aquí tu ruta. La elección se recuerda en todo el libro, y puedes cambiarla cuando quieras desde cualquier capítulo.

```{anywidget} ./widgets/rutas.mjs
{}
```

## Lo que hay ahora

Puedes leer [Cómo leer este libro](capitulos/00-como-leer.md) y la parte I completa: [Compilar y ejecutar](capitulos/01-compilar.md), [Variables y tipos](capitulos/02-variables.md), [Expresiones, conversiones y desbordamiento](capitulos/03-expresiones.md), [Decidir y repetir](capitulos/04-decidir.md) y [Funciones y la pila](capitulos/05-funciones.md). También la parte II, el corazón del libro: [La propiedad: un solo dueño](capitulos/06-propiedad.md), [Prestar: `&` y `&mut`](capitulos/07-prestar.md), [Trozos: `String`, `&str` y `&[T]`](capitulos/08-trozos.md), [`struct` y métodos](capitulos/09-struct.md) y [Tiempos de vida](capitulos/10-vidas.md). Y la parte III: [`enum` y `match`](capitulos/11-enum.md), [`Option` y `Result`](capitulos/12-option.md), [`Vec` y `HashMap`](capitulos/13-colecciones.md), [Traits y genéricos](capitulos/14-traits.md), [Closures e iteradores](capitulos/15-closures.md) y [`Box`, `Rc` y `RefCell`](capitulos/16-box.md). Y la parte IV: [Cómo razona el verificador de préstamos](capitulos/17-verificador.md), [Abstraer sin pagar](capitulos/18-abstraer.md), [Hilos, canales y `Mutex`](capitulos/19-hilos.md), [`async` y `await`](capitulos/20-async.md) y [`unsafe` y Miri](capitulos/21-unsafe.md). Y la parte V, completa: [Módulos, crates y Cargo](capitulos/22-modulos.md), [Pruebas y Clippy](capitulos/23-pruebas.md), [Rust desde Python y con C](capitulos/24-frontera.md) y [Rendimiento: medir](capitulos/25-medir.md). Y los dos proyectos: [Contar palabras, de C a Rust](capitulos/26-palabras.md) y [Un módulo rápido para Python](capitulos/27-modulo.md). El libro está completo. Este es su índice:

| Parte | Capítulos |
|---|---|
| I · Primeros pasos | **Compilar y ejecutar** · **Variables y tipos: `let` y `mut`** · **Expresiones, conversiones y desbordamiento** · **Decidir y repetir** · **Funciones y la pila** |
| II · De quién es cada dato | **La propiedad: un solo dueño** · **Prestar: `&` y `&mut`** · **Trozos: `String`, `&str` y `&[T]`** · **`struct` y métodos** · **Tiempos de vida** |
| III · Dar forma a los datos | **`enum` y `match`** · **`Option` y `Result`: errores sin sorpresas** · **Colecciones: `Vec` y `HashMap`** · **Traits y genéricos** · **Closures e iteradores** · **`Box`, `Rc` y `RefCell`** |
| IV · Rust por dentro | **Cómo razona el verificador de préstamos** · **Abstraer sin pagar** · **Hilos, canales y `Mutex`** · **`async` y `await`** · **`unsafe` y Miri** |
| V · Trabajar como profesional | **Módulos, crates y Cargo** · **Pruebas y Clippy** · **Rust desde Python y con C** · **Rendimiento: medir** |
| Proyectos | **Contar palabras, de C a Rust** · **Un módulo rápido para Python** |

Y para tus propios programas, el [Laboratorio](capitulos/laboratorio.md): escribes, pulsas **Ejecutar**, y el compilador oficial en línea, el Rust Playground, te contesta con los errores dibujados sobre tu código, como en los capítulos.

:::{note} Cómo citar este libro
Chanes Espigares, A. (2026). *Mirar y ver · Rust · cómo piensa tu código* (versión 0.1.0). AC Institut. [https://doi.org/10.5281/zenodo.25641614](https://zenodo.org/records/25641614)

Esa versión está guardada en Zenodo y no cambia. Para recomendar el libro, usa [https://doi.org/10.5281/zenodo.25641613](https://zenodo.org/records/25641613), que lleva siempre a la última.
:::

:::{note} Licencia
Texto, diagramas y diseño: [CC BY-NC-ND 4.0](https://creativecommons.org/licenses/by-nc-nd/4.0/deed.es) © Antonio Chanes Espigares. Además, los programas de ejemplo del libro pueden copiarse, modificarse y compartirse libremente para aprender o enseñar.
:::
