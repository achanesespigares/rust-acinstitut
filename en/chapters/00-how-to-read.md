---
title: How to read this book
---

Every chapter follows the same path, the one used in the genetic-constructive method:

1. An everyday **starting point**.
2. The **question** that generalizes it.
3. The minimal **idea** that holds it up.
4. The **building**, with code.
5. The **connections** with other topics.
6. **What is still missing**: something the chapter leaves open, which leads to the next one.

## The two routes

What isn't essential goes in sections marked **In depth**, with a black label and a line down the left side. If you follow the core route, you can hide them with the switch at the start of each chapter. That way, what you read never skips a step.

```{anywidget} ../widgets/rutas.mjs
{}
```

:::{div}
:class: afondo
This is an “In depth” section. If you choose the core route, it disappears from the page.
:::

## The viewers

Below the key programs there is a viewer. This is how you use it:

- **Step ▶** moves forward one line; **◀** goes back; **Play** moves forward on its own.
- In the **program**, the arrow marks the line that is about to run. It hasn't run yet: what you see in memory is what is there just before.
- **Memory** has two parts. The **stack** has one **frame** for each function that is running, with its variables. The top one belongs to the function that is running right now; the ones below it are waiting. The **heap** has the blocks of memory the program has asked for, and each block says who its **owner** is.
- Each variable shows its **type**, its **value**, its **address** and its **bytes**. If it has handed its value over to another one, it appears crossed out, with the name of the new owner. That is what sets Rust apart, and the whole of Part II is about it.
- The **terminal** shows what you'll see on your own computer: the command that compiles the program, what the compiler says and what the program prints.
- Below the program, a sentence tells you what has changed at each step.

Here is one at work. You don't need to understand the program: it comes from chapter 6. Watch what happens to `s`.

```rust
fn main() {
    let s = String::from("Vic");
    let t = s;
    println!("Hello, {t}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/00-como-leer-1.json","config":{"etiqueta":"try it","idea":"Move forward with the Step button and watch memory.","titulo":"A string that changes owners"}}
```

### When the program doesn't compile

In Rust, the compiler rejects many programs, and reading its reasons is half the subject. That's why, when a program doesn't compile, the viewer changes: each step shows one of the things the compiler has seen, on the line where it saw it, until it gets to the error.

```rust
fn main() {
    let s = String::from("Vic");
    let t = s;
    println!("Hello, {s} and {t}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/00-como-leer-2.json","config":{"etiqueta":"does not compile","idea":"The same program, but it uses s when it has already handed over its value. The compiler won't let it through.","titulo":"How the compiler reasons"}}
```

## Trying out your own code

There are two ways, and both use the real compiler:

- **In the browser, with nothing to install**: the [Rust Playground](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024), the official page for trying out Rust. You need a connection: the program is compiled on its server.
- **On your own computer**: install Rust from [rust-lang.org](https://rust-lang.org/tools/install). The installer, `rustup`, brings the compiler, `rustc`, and Cargo, which you'll meet in chapter 1.

## Checked with the compiler

All the code in the book has been compiled with **Rust 1.100** (2024 edition) on Linux, on an x86-64 processor, and it has actually been run. Every time the original Spanish edition changes, GitHub does it all again. gdb, the GNU debugger, stops each program after every line and copies the stack, the heap and what the program has printed. The viewers don't work anything out: they only tell you what gdb and the compiler have seen. The addresses and the bytes are the ones from that run. On your computer they'll be different, but the story is the same.

:::{div}
:class: afondo
Two technical details. First: for the viewers, the programs are compiled without saving any copies (`-Zmir-opt-level=0`). That way, a value that passes from one variable to another is seen for what it is, a few bytes being copied; normally, the compiler can skip that copy if nobody would notice the difference. Second: when a program stops with a panic, the real message has a number in parentheses, the thread's number, which changes from one run to the next. Here it has been removed.
:::

## The same idea in three languages

Some chapters have a box with the same problem solved in Rust, in C and in Python. C leaves memory in your hands and trusts you. Python hides it and cleans it up for you. Rust leaves it in plain sight, like C, but before running anything, it checks that you aren't misusing memory.

## The same thread in other books

This book is part of a collection, and many ideas travel from one language to another. At the end of each chapter, a few cards take you to the same thread in another book. The ones marked “(in Spanish)” haven't been translated yet.
