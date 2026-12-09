---
title: Cómo leer este libro
---

Cada capítulo sigue el mismo recorrido, el del método genético-constructivo:

1. Un **punto de partida** cotidiano.
2. La **pregunta** que lo generaliza.
3. La **idea** mínima que lo sostiene.
4. La **construcción** con código.
5. Las **conexiones** con otros temas.
6. Una **grieta**: algo que el capítulo deja abierto y que lleva al siguiente.

## Las dos rutas

Lo que no es imprescindible va en apartados marcados **A fondo**, con su cápsula negra y un filete a la izquierda. Si sigues la ruta base, puedes ocultarlos con el interruptor que hay al principio de cada capítulo. Así lo que lees nunca da un salto.

```{anywidget} ../widgets/rutas.mjs
{}
```

:::{div}
:class: afondo
Esto es un apartado «A fondo». Si eliges la ruta base, desaparece de la página.
:::

## Los visualizadores

Debajo de los programas clave hay un visualizador. Así se usa:

- **Paso ▶** avanza una línea; **◀** vuelve atrás; **Reproducir** avanza solo.
- En el **programa**, la flecha marca la línea que se va a ejecutar. Todavía no se ha ejecutado: lo que ves en la memoria es lo que hay justo antes.
- La **memoria** tiene dos partes. La **pila** tiene un **marco** por cada función que está en marcha, con sus variables. El de arriba es el de la función que se está ejecutando; los de debajo esperan. El **montón** tiene los bloques de memoria que el programa ha pedido, y cada bloque dice quién es su **dueño**.
- Cada variable lleva su **tipo**, su **valor**, su **dirección** y sus **bytes**. Si ha entregado su valor a otra, sale tachada, con el nombre de la nueva dueña. Eso es lo propio de Rust, y la parte II entera trata de ello.
- La **terminal** enseña lo que verás en tu ordenador: la orden que compila el programa, lo que dice el compilador y lo que escribe el programa.
- Debajo del programa, una frase cuenta lo que ha cambiado en cada paso.

Aquí está en marcha. No hace falta que entiendas el programa: es del capítulo 6. Mira qué le pasa a `s`.

```rust
fn main() {
    let s = String::from("Vic");
    let t = s;
    println!("Hola, {t}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/00-como-leer-1.json","config":{"etiqueta":"prueba","idea":"Avanza con el botón Paso y mira la memoria.","titulo":"Un texto que cambia de dueño"}}
```

### Cuando el programa no compila

En Rust, el compilador rechaza muchos programas, y leer sus razones es media asignatura. Por eso, cuando un programa no compila, el visualizador cambia: cada paso enseña una de las cosas que ha visto el compilador, sobre la línea en la que la ha visto, hasta llegar al error.

```rust
fn main() {
    let s = String::from("Vic");
    let t = s;
    println!("Hola, {s} y {t}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/00-como-leer-2.json","config":{"etiqueta":"no compila","idea":"El mismo programa, pero usa s cuando ya ha entregado su valor. El compilador no lo deja pasar.","titulo":"El razonamiento del compilador"}}
```

## Probar tu propio código

Tienes dos formas, y las dos usan el compilador de verdad:

- **En el navegador, sin instalar nada**: el [Rust Playground](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024), la página oficial para probar Rust. Necesitas conexión: el programa se compila en su servidor.
- **En tu ordenador**: instala Rust desde [rust-lang.org](https://rust-lang.org/tools/install). El instalador, `rustup`, trae el compilador, `rustc`, y Cargo, que verás en el capítulo 1.

## Comprobado con el compilador

Todo el código del libro se ha compilado con **Rust 1.100** (edición 2024) en Linux, en un procesador x86-64, y se ha ejecutado de verdad. Cada vez que el libro cambia, GitHub vuelve a hacerlo todo. gdb, el depurador de GNU, para cada programa después de cada línea y copia la pila, el montón y lo que ha escrito. Los visualizadores no calculan nada: solo cuentan lo que han visto gdb y el compilador. Las direcciones y los bytes son los de esa ejecución. En tu ordenador serán otros, pero la historia es la misma.

:::{div}
:class: afondo
Dos detalles técnicos. Primero: para los visualizadores, los programas se compilan sin ahorrar copias (`-Zmir-opt-level=0`). Así, un valor que pasa de una variable a otra se ve como lo que es, unos bytes que se copian; normalmente, el compilador puede ahorrarse esa copia si nadie nota la diferencia. Segundo: cuando un programa se para con un pánico, el mensaje real lleva un número entre paréntesis, el del hilo, que cambia en cada ejecución. Aquí se ha quitado.
:::

## La misma idea en tres lenguajes

En algunos capítulos hay un recuadro con el mismo problema resuelto en Rust, en C y en Python. C deja la memoria en tus manos y confía en ti. Python la esconde y la recoge por ti. Rust la deja a la vista, como C, pero comprueba antes de ejecutar que no la uses mal.

## El mismo hilo en otros libros

Este libro es parte de una colección, y muchas ideas pasan de un lenguaje a otro. Al final de cada capítulo, unas fichas te llevan al mismo hilo en otro libro. Las que salen con borde discontinuo son de libros en preparación.
