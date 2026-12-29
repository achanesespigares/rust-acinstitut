---
title: Lab
---

Here you write your own programs and see what the compiler thinks of them. There are three places to run them, from the most convenient to the most complete. Start with the first one.

## 1 · Right here

Choose an example from the book or write your own, and press **Run**. There is nothing to install.

```{anywidget} ../widgets/laboratorio.mjs
{"config":{"idea":"","ejemplo":"06-propiedad-4"}}
```

The program doesn't run in your browser. It travels to the [Rust Playground](https://play.rust-lang.org), the online compiler run by the Rust project itself, and there it is compiled by the real stable Rust, the same one as in this book. The name of the version appears at the top of the viewer, on the label.

What the Playground sends back is text, the same text you would see in your terminal. The lab reads that text, picks out each error, with its marks and its labels, and draws it on your code with the viewer from the chapters. If it doesn't compile, you go through it mark by mark, like the errors in the book. The labels that the book has already explained are shown in plain words.

A program that reads text could get it wrong without anyone noticing. That's why it is checked with all the programs in the book. Each one is compiled twice: once with the text output, the Playground's, and once with rustc's data, which says exactly where each mark is. What the lab gets from the text has to match what the data says. Today's figure is below the viewer.

The buttons do the same thing as these commands on your computer:

| Button | On your computer | What it does |
|---|---|---|
| **Run** | `cargo run` | Compiles and runs. If it compiles with warnings, you go through them. If the program panics, the line is marked. |
| **Clippy** | `cargo clippy` | The red pen from chapter 23: the notes in the margin. |
| **Miri** | `cargo +nightly miri run` | The device that beeps, from chapter 21: it runs the program watching every access to memory. |
| **Format** | `cargo fmt` | Writes the program the way everyone writes it in Rust. |

What the lab doesn't have is the step-by-step memory of the chapters. For that you need gdb, which can only run the program on your computer. That's how the traces in the chapters were made.

The Playground sets some limits too, so that nobody misuses it and there is always room for everyone. Your program can't connect to the internet, and it gets only a little time and a little memory. And from this page it can't read what you type on the keyboard. That's why the examples that read the input or a file, like *Don Quixote* in chapter 26, aren't on the list. What it does have is the hundred most downloaded *crates* on crates.io, such as `rand`, `semver` and `tokio`, which you can use with a `use`.

## 2 · On the Playground

To work there with everything it has, use the link below the buttons. It opens the [Rust Playground](https://play.rust-lang.org) with your program, in stable Rust, *debug* mode and the 2024 edition, like the book.

There you can choose the version of Rust (stable, beta or nightly), compile with optimizations (*release*), type to the program while it runs, see the assembly from chapter 18 or the MIR from chapter 17, and share your program with a link. What it doesn't have is the viewer.

## 3 · On your computer

To work as in the book, with Cargo, gdb and your own files, install Rust with [rustup](https://rustup.rs), the official installer.

- **Linux and macOS**: type `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh` in the terminal and follow the instructions.
- **Windows**: download `rustup-init.exe` from [rustup.rs](https://rustup.rs) and run it. It may ask you to install the Visual Studio build tools first: the page itself tells you how. If you use WSL, Linux inside Windows, follow the steps for Linux.

rustup installs stable Rust with Cargo, Clippy and rustfmt. To have the same version as the book, type `rustup toolchain install 1.100.1`. And for Miri, which lives in the nightly version, `rustup toolchain install nightly --component miri`.

After that, each program is a Cargo project:

```bash
cargo new my_program
cd my_program
cargo run
```

Write your program in `src/main.rs`. `cargo clippy` goes over it with the red pen and `cargo +nightly miri run` runs it with Miri. And to see it from the inside, as in the viewers, use gdb with the wrapper that comes with Rust: `rust-gdb target/debug/my_program`.
