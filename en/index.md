---
title: Mirar y ver · Rust
subtitle: how your code thinks
---

A book for learning Rust by watching how each program thinks: line by line, with its memory in view and **knowing at every moment who owns each piece of data**. (*Mirar y ver* is Spanish for “to look and to see”.) It is part of a collection, with the books on [Python](https://python.antonychanes.com/en/), [R](https://r.antonychanes.com/en/), [Julia](https://julia.antonychanes.com/en/), SageMath, Lean 4, MATLAB, [SQL](https://sql.antonychanes.com/en/) and [C](https://c.antonychanes.com/en/), and it is made with the same method. Each idea starts from an everyday situation, is built with code and is checked by watching it run.

Almost every language chooses between two paths. In some, like C, memory is your business: you're fast, and one slip costs you dearly. In others, like Python, someone cleans up after you: it's comfortable, and it takes time. Rust found a third path. **Every piece of data has an owner**; when the owner disappears, the data is freed. And the one who makes sure that nobody cheats is the compiler, before the program starts running.

That idea, **ownership**, is the one that beginners find hardest, because you can't see it: it happens inside the compiler. In this book you can see it.

The whole book uses **Rust 1.100**, with the 2024 edition. You don't need to know C: what Rust takes from it is explained here.

## One book, two routes

Like the IB programs, with their standard level and their higher level, this book has **two routes** that live side by side on the same pages.

- The **core route** is the one everyone follows: the idea with a worked example, the program shown line by line and the exercises. It works for class and for learning on your own.
- The **In depth** sections carry a black label. They tell you what the compiler does internally and how professionals work with Rust. You can skip them without losing the thread.

Choose your route here. The whole book remembers your choice, and you can change it whenever you like from any chapter.

```{anywidget} ./widgets/rutas.mjs
{}
```

## What is in it

Twenty-seven chapters: five parts and two projects at the end, counting the words of *Don Quixote* and building a fast module for Python. Start with [How to read this book](chapters/00-how-to-read.md).

| Part | Chapters |
|---|---|
| I · First steps | [Compiling and running](chapters/01-compiling.md) · [Variables and types: `let` and `mut`](chapters/02-variables.md) · [Expressions, conversions and overflow](chapters/03-expressions.md) · [Deciding and repeating](chapters/04-deciding.md) · [Functions and the stack](chapters/05-functions.md) |
| II · Who owns each piece of data | [Ownership: exactly one owner](chapters/06-ownership.md) · [Borrowing: `&` and `&mut`](chapters/07-borrowing.md) · [Slices: `String`, `&str` and `&[T]`](chapters/08-slices.md) · [`struct` and methods](chapters/09-structs.md) · [Lifetimes](chapters/10-lifetimes.md) |
| III · Giving shape to data | [`enum` and `match`](chapters/11-enums.md) · [`Option` and `Result`: errors without surprises](chapters/12-option.md) · [Collections: `Vec` and `HashMap`](chapters/13-collections.md) · [Traits and generics](chapters/14-traits.md) · [Closures and iterators](chapters/15-closures.md) · [`Box`, `Rc` and `RefCell`](chapters/16-box.md) |
| IV · Rust on the inside | [How the borrow checker reasons](chapters/17-borrow-checker.md) · [Abstracting without paying](chapters/18-abstraction.md) · [Threads, channels and `Mutex`](chapters/19-threads.md) · [`async` and `await`](chapters/20-async.md) · [`unsafe` and Miri](chapters/21-unsafe.md) |
| V · Working like a professional | [Modules, crates and Cargo](chapters/22-modules.md) · [Tests and Clippy](chapters/23-testing.md) · [Rust from Python and with C](chapters/24-boundary.md) · [Performance: measuring](chapters/25-measuring.md) |
| Projects | [Counting words, from C to Rust](chapters/26-words.md) · [A fast module for Python](chapters/27-module.md) |

And for your own programs, there is the [lab](chapters/lab.md): you write, you press **Run**, and the official online compiler, the Rust Playground, answers with the errors drawn on your code, as in the chapters.

:::{note} How to cite this book
Chanes Espigares, A. (2026). *Mirar y ver · Rust · cómo piensa tu código* (version 0.1.0). AC Institut. [https://doi.org/10.5281/zenodo.25641614](https://zenodo.org/records/25641614)

That reference is for the original Spanish edition; you're reading its English translation. The version cited is stored on Zenodo and doesn't change. To recommend the book, use [https://doi.org/10.5281/zenodo.25641613](https://zenodo.org/records/25641613), which always leads to the latest one.
:::

:::{note} License
Text, diagrams and design: [CC BY-NC-ND 4.0](https://creativecommons.org/licenses/by-nc-nd/4.0/deed.en) © Antonio Chanes Espigares. In addition, the example programs in the book may be freely copied, changed and shared for learning or teaching.
:::
