---
title: Compiling and running
subtitle: What you can find out before takeoff
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

Before takeoff, the pilot and the copilot go through a checklist out loud. Fuel. Doors. Flaps. If a single item fails, the plane doesn't move. Nobody says “we'll look at it once we're in the air”.

The checklist can't prevent everything: a storm can't be checked from the ground. But everything that **can** be checked beforehand is checked beforehand. Because on the ground a failure is a delay, and in the air it's something else.

## The question

Which errors in a program can be found before running it? And what happens with the ones that can't?

## The idea

A computer's processor doesn't understand Rust. It understands **machine code**: very simple instructions, written as numbers. Someone has to translate the whole program, and that someone is the Rust **compiler**, which is called `rustc`.

But `rustc` is not just a translator. Before translating, it **goes through the checklist**: that no semicolon is missing, that you aren't mixing things that can't be mixed and, above all, that you aren't misusing memory. If anything fails, there is no program.

That is why there are two moments, and it pays not to mix them up.

1. **Compiling.** `rustc` reads `program.rs`, checks it and, if everything is fine, creates a new file, `program`, with the machine code.
2. **Running.** You start `program`. The compiler is gone.

In a Linux or Mac terminal, the two moments are two commands:

```text
rustc --edition 2024 program.rs
./program
```

The first one compiles. `--edition 2024` chooses the **edition** of Rust, the version of the rules the program is written with; the 2024 one is the most recent. The second one runs it: `./` means “the one in this folder”.

:::{important} A compile error is not a runtime error
If `rustc` finds an error, there is no program: not a single line has run, and the plane is still on the ground. A runtime error happens while the program is running. Rust is designed so that almost all of them are of the first kind.
:::

## Building it

### 1 · Hello, world

The smallest program that does something you can see.

- `fn main()` is the **main function**. `fn` is short for *function*. Every Rust program starts at `main`, wherever it is in the file. What it does goes between braces.
- `println!` prints a line to the terminal. The `!` is part of its name: it says that it's a **macro**, a piece of code that the compiler swaps for another one before translating. For now, just don't forget it.

Each statement ends with a semicolon.

:::{tip} Predict
How many lines are going to run? What is in memory in the meantime?
:::

```rust
fn main() {
    println!("Hello, world");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/01-compilar-1.json","config":{"etiqueta":"println!","idea":"The compiler checks and translates the whole file before running anything. Then the program starts at main.","titulo":"Hello, world"}}
```

One line runs, the one with `println!`. The other two mark where `main` starts and where it ends.

On the stack there is just one frame, the one for `main`, and it's empty: this program has no variables. It will have some in chapter 2.

Look at the terminal. Before `./program` comes the command that compiles, and the compiler says nothing. Silence means the whole checklist has been gone through without a single failure.

### 2 · Printing numbers

`println!` prints numbers too. In the text you put `{}` where each value goes, and the values come afterward, separated by commas, in the same order.

:::{tip} Predict
What is `7 / 2` in Rust?
:::

```rust
fn main() {
    println!("{} + {} = {}", 2, 3, 2 + 3);
    println!("7 / 2 = {}", 7 / 2);
    println!("7.0 / 2.0 = {}", 7.0 / 2.0);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/01-compilar-2.json","config":{"etiqueta":"{}","idea":"Each {} in the text is replaced by the next value. The calculation is done before printing.","titulo":"Numbers in println!"}}
```

`7 / 2` gives **3**. `7` and `2` are integers, and dividing two integers gives an integer: the decimals are dropped, without rounding. `7.0` and `2.0` are numbers with decimals, and the result is 3.5.

The same `{}` works for both: it's `println!` that looks at what kind of number it has been given.

### 3 · One semicolon short

Now for an error. The semicolon of the first `println!` is missing.

:::{tip} Predict
Which line will the compiler say the error is on?
:::

```rust
fn main() {
    println!("Hello, world")
    println!("Goodbye, world");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/01-compilar-3.json","config":{"etiqueta":"does not compile","idea":"If something isn't written properly, there is no program to run. Move forward to see what the compiler has seen.","titulo":"A compile error","traduce":{"unexpected token":"this isn't what should come here"}}}
```

The compiler has been reading along. At the end of line 2 it was expecting a `;`, and what it found was the `println` on line 3. This is how to read its message:

- `error:` and what is wrong: `` expected `;`, found `println` ``.
- `--> program.rs:2:29` is the place: the file, the line and the column.
- Below that it copies the lines, marks the spot with `^` and even suggests the fix: `` help: add `;` here ``.

In this book you'll see the messages word for word, just as on your computer. Get used to reading them all the way through. Rust's messages are written to help you, and in many of them the solution is on the last line.

### 4 · Mixing kinds of numbers

Another error, and this one isn't about how it's written: the line is written perfectly well. The problem is what it asks for.

:::{tip} Predict
In many languages, `7 / 2.0` gives 3.5. What will Rust do?
:::

```rust
fn main() {
    println!("7 / 2.0 = {}", 7 / 2.0);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/01-compilar-4.json","config":{"etiqueta":"E0277","idea":"An integer and a number with decimals are different things. Rust doesn't convert one into the other unless you tell it to.","titulo":"Dividing an integer by a decimal number","traduce":{"cannot divide `{integer}` by `{float}`":"an integer can't be divided by a number with decimals"}}}
```

`` cannot divide `{integer}` by `{float}` ``: it doesn't know how to divide an integer by a number with decimals. It could guess that you want 3.5, as C and Python do. Rust prefers not to guess: if you want decimals, write `7.0 / 2.0`.

This error has a code, **E0277**. With it you can ask for a long explanation, with examples:

```text
rustc --explain E0277
```

:::{important} The compiler doesn't guess
It's the rule that comes up most often in this book. When something can be understood in two ways, Rust doesn't choose for you: it asks. At first it seems fussy. Later you notice that each complaint is an error you didn't have to hunt for.
:::

### 5 · A failure in mid-flight

Not everything can be checked on the ground. Some programs pass the checklist and fail when they run: a file is missing, or someone types letters where a number was expected. When a Rust program gets into a situation where it can't go on, it **panics**. The `panic!` macro makes that happen on purpose.

```rust
fn main() {
    println!("Taking off");
    panic!("Something went wrong");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/01-compilar-5.json","config":{"etiqueta":"panic!","idea":"The program compiles without any trouble. The failure is in what it does, and you only see it when it runs.","titulo":"Panic"}}
```

The compiler said nothing: the program is written properly. When it runs, line 2 prints, and on line 3 the program stops. The message says where, `program.rs:3:5`, and why, `Something went wrong`.

When any program ends, it leaves a number for whoever started it: the **exit code**. 0 means that everything went well. A panic leaves **101**. In the terminal, `echo $?` shows the code of the last program.

### 6 · Cargo: the site manager

`rustc` compiles one file. A real program has many, uses code written by other people, gets tested and gets published. All of that is handled by **Cargo**, which is installed along with Rust. `rustc` is the bricklayer; Cargo, the site manager who knows who to call and when.

This command creates a new project:

```text
cargo new hello
```

And this is what it creates:

```text
hello
├── Cargo.toml        the project's card: its name, its version, its edition
└── src
    └── main.rs       your program
```

`main.rs` already comes with a greeting in it. Inside the `hello` folder, a single command compiles and runs:

```text
$ cargo run
   Compiling hello v0.1.0 (/tmp/mirar-y-ver-rs-en/hello)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.16s
     Running `target/debug/hello`
Hello, world!
```

If you repeat it without changing anything, the `Compiling` line no longer appears: Cargo knows there is no need. There is another command you'll use all the time:

```text
cargo check
```

It goes through the checklist and doesn't create the program. It's the fastest way to ask the compiler whether you're on the right track.

In this book, the programs fit in one file, and that's why you'll see them with `rustc`. For your own, use Cargo.

::::{div}
:class: afondo
### 7 · What happens inside `rustc`

Between the text and the program there are several stages, and you can look at them one by one.

1. **Expanding the macros.** `println!` is replaced by the code it stands for. Hello, world ends up like this:

   ```text
   fn main() { { ::std::io::_print(format_args!("Hello, world\n")); }; }
   ```

2. **Turning it into MIR.** It's an intermediate form, a very simple one, in which everything is small steps. You can see it with `rustc --edition 2024 --emit mir program.rs`:

   ```text
   bb0: {
       _2 = Arguments::<'_>::from_str(const "Hello, world\n") -> [return: bb1, unwind continue];
   }

   bb1: {
       _1 = std::io::_print(move _2) -> [return: bb2, unwind continue];
   }
   ```

   A word appears that you'll be hearing a lot about: `move`. The MIR is what the **borrow checker** works on, the part of the compiler that watches over memory. It's the star of Part II, and chapter 17 opens it up to see how it works.

3. **Translating to machine code.** That's the job of **LLVM**, the same translator used by Clang, a C compiler.

4. **Linking.** It joins your code to the Rust standard library and creates the executable.

The result is bigger than you'd expect: about 4.5 MB for a greeting. Inside are the part of the standard library it needs and a lot of information for debugging. `cargo build --release` compiles with the result in mind rather than speed of compilation, and gets it down to about 435 kB.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Getting it going | `rustc program.rs` and then `./program` | `gcc program.c -o program` and then `./program` | `python3 program.py` |
| When it's translated | Beforehand, all of it | Beforehand, all of it | While it runs |
| Printing a line | `println!("Hello, world");` | `printf("Hello, world\n");` | `print("Hello, world")` |
| `7 / 2` | 3 | 3 | 3.5 |
| `7 / 2.0` | Doesn't compile | 3.5 | 3.5 |

Checked with Rust 1.100, GCC 15.2 and Python 3.13. C turns the 7 into 7.0 without saying anything; Python always divides with decimals; Rust asks you to say it yourself.
:::

## Connections

- Translating beforehand or translating on the go is the difference between a compiler and an **interpreter**, like the one in the [Python book](https://python.antonychanes.com/en/).
- Checking everything before running is also what [Lean 4](https://lean.antonychanes.com) (in Spanish) does, and it takes the idea to the extreme: there, what the compiler checks is that a mathematical proof is correct.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/chapters/compiling","texto":"The same path, with GCC. There the compiler translates and warns; you answer for the memory."},
{"libro":"cpp","ruta":"/chapters/compiling","texto":"It starts where C ends: it also compiles beforehand, and it adds ways for memory to free itself."},
{"libro":"haskell","ruta":"/capitulos/ghci","texto":"Another very demanding compiler. Besides the types, it keeps watch over which functions can print to the terminal and which can't."},
{"libro":"go","ruta":"/capitulos/compilar","texto":"The opposite bet: a small language that compiles so fast it almost seems like an interpreter."}
]}
```

## What is still missing

The programs in this chapter don't store anything: the stack has a frame, but it's empty. To store a number you need a **variable**. And here Rust springs its first surprise: a variable, unless you say otherwise, **can't vary**. Why would anyone want a variable that doesn't change?

## Exercises

1. **Your own greeting.** Change Hello, world so that it prints two lines: `Hello, I'm`, and your name on the second one. Do it with two `println!` calls. Can it be done with just one? Hint: inside a string, `\n` is a line break.

2. **No line break.** There is another macro, `print!`, without the `ln`. Change `println!` to `print!` in Hello, world and run it in a terminal. Where does the next thing the terminal prints appear?

3. **Divisions.** What does `println!("{} {} {}", 10 / 4, 10 % 4, 10.0 / 4.0);` print? The `%` operator gives the remainder of the integer division. Predict it before checking.

4. **Without the exclamation mark.** What happens if you write `println("Hello, world");`, without the `!`? Read the message down to the last line: what does it suggest?

5. **One placeholder too many.** Does `println!("{} {}", 2);` compile? Why do you think that's a stroke of luck?

6. **On the ground or in the air?** Without running anything, say which of these failures the compiler finds and which ones you only see when the program runs: (a) a brace is missing; (b) the file the program wants to read doesn't exist; (c) `7 / 2.0`; (d) `panic!("the end")`.

::::{div}
:class: afondo
7. **What never runs.** Add a line `println!("Landing");` after the `panic!` in section 5. The program compiles, but the compiler warns you. About what? How is a warning different from an error?

8. **Choosing the exit code.** `std::process::exit(3)` ends the program on the spot with code 3. Write a program that says `Something went wrong` and ends that way. How is what you see in the terminal different from a panic?
::::

## Answers

1. With two: `println!("Hello, I'm");` and `println!("Tony");`. With just one: `println!("Hello, I'm\nTony");`. They print the same thing.
2. The program prints `Hello, world` without ending the line, and the next thing the terminal prints (the prompt, such as `$`) appears right after it.
3. `2 2 2.5`. `10 / 4` is a division between integers and gives 2; the remainder, `10 % 4`, is also 2; `10.0 / 4.0` has decimals and gives 2.5.
4. It doesn't compile: `` cannot find function `println` in this scope ``, error E0423. There is no function with that name, but there is a macro, and the compiler knows it: at the end it says `` use `!` to invoke the macro `` and shows you the corrected line.
5. No: `2 positional arguments in format string, but there is 1 argument`. There are two placeholders and only one value. It's a stroke of luck because it's found on the ground. In C, a `printf` with one placeholder too many compiles, and when it runs it prints whatever it finds lying around.
6. The compiler finds (a) and (c). The other two you only see when the program runs: (b) because it depends on which files are on that computer that day, and (d) because the program is written properly; what stops it is what it does.

::::{div}
:class: afondo
7. It warns that the line will never run: `warning: unreachable statement`. Nothing comes after a `panic!`. An **error** prevents the program from being created; a **warning** points out something suspicious, but the program is created and works.
8. The program is:

   ```text
   fn main() {
       println!("Something went wrong");
       std::process::exit(3);
   }
   ```

   With `exit` only what you've printed yourself appears, and `echo $?` gives 3. With a panic, the message saying which line it happened on appears too, and the code is 101. `exit` is a planned way out; a panic is a failure.
::::
