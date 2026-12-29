---
title: Variables and types
subtitle: What can change and what can't
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

At the door of a classroom there are two signs. A plate, screwed to the wall, says “Room 12”. Next to it, a small whiteboard says “Physics exam today”.

You read them both in the same way. But nobody treats them the same. If tomorrow the whiteboard says something else, you aren't even surprised. If tomorrow the plate says “Room 15”, something strange has happened, and you'll want to ask.

Knowing **what can change and what can't** saves you from checking the plate every day.

## The question

In a long program there are hundreds of pieces of data. How does whoever reads it know which ones are plates and which ones are whiteboards?

## The idea

A **variable** is a name for a value stored in memory. In Rust you create one with `let`:

```text
let age = 17;
```

And Rust answers the question in the simplest way: **everything is a plate, unless you say otherwise**. A variable created with `let` keeps its value. If you want a whiteboard, you say so: `let mut`. `mut` is short for *mutable*, “that can change”.

Besides a name and a value, each variable has a **type**. The type decides how many **bytes** it takes up in memory, which values fit in them and how they are read.

## Building it

### 1 · A variable

To print a variable with `println!`, just put its name between the braces.

:::{tip} Predict
Nowhere does it say what type `age` and `height` are. Does the compiler know?
:::

```rust
fn main() {
    let age = 17;
    let height = 1.72;
    println!("I'm {age} years old and {height} m tall");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/02-variables-1.json","config":{"etiqueta":"let","idea":"Each let sets aside a place in memory, gives it a name and stores a value in it.","titulo":"Two variables on the stack"}}
```

The compiler knows: it **infers** the type from the value. `17` is an integer, and the type Rust gives to integers, if nobody says otherwise, is `i32`, which takes up 4 bytes. `1.72` has decimals, and its type is `f64`, which takes up 8.

Look at the bytes of `age`: `11 00 00 00`. They are in **hexadecimal**, which counts in sixteens and uses two digits per byte. `11` in hexadecimal is 1 · 16 + 1, that is, 17.

You can also give the type yourself, after the name and with a colon: `let age: i32 = 17;`. It's the same thing.

### 2 · The plate can't be erased

Now let's try to change a variable that can't be changed.

```rust
fn main() {
    let points = 10;
    println!("You have {points} points");
    points = 12;
    println!("You have {points} points");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/02-variables-2.json","config":{"etiqueta":"E0384","idea":"let creates a plate. Trying to change it is an error, and it's found on the ground.","titulo":"Changing what doesn't change"}}
```

The compiler points to two places: line 2, where `points` gets its first value, and line 4, where you try to give it another one. And at the end it suggests the fix: `consider making this binding mutable`, with a `mut` added on line 2.

Why so strict? Because most variables in a program never change. If they are all plates except the ones you mark, then when you read someone else's program, or your own a month from now, you know which ones to keep an eye on: the ones with `mut`.

### 3 · The whiteboard: `let mut`

```rust
fn main() {
    let mut points = 10;
    println!("You have {points} points");
    points = 12;
    println!("You have {points} points");
    points = points + 5;
    println!("You have {points} points");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/02-variables-3.json","config":{"etiqueta":"mut","idea":"With mut, the variable stays in the same place in memory; what changes is the bytes that are in it.","titulo":"A variable that changes"}}
```

The address of `points` doesn't move. Its bytes change: `0a` is 10, `0c` is 12 and `11` is 17.

Look at line 6. The `=` sign isn't the equals sign from math: it's an order. “Calculate what's on the right and store it in the variable on the left.” It reads 12, adds 5 and stores 17 in the same place.

There is one thing that `mut` does **not** allow: changing type. Another integer fits in `points`, but not a string or a number with decimals. Its place in memory has a shape, and that shape never changes.

### 4 · Covering one variable with another

Rust lets you do something that, at first sight, looks like cheating: using `let` again with a name that already exists.

:::{tip} Predict
How many variables are there in memory after line 3? And what does the last line print?
:::

```rust
fn main() {
    let temperature = 25;
    let temperature = temperature * 9 / 5 + 32;
    println!("{temperature} degrees Fahrenheit");
    {
        let temperature = "hot";
        println!("It's {temperature}");
    }
    println!("{temperature}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/02-variables-4.json","config":{"etiqueta":"shadowing","idea":"A let with a repeated name doesn't change the variable: it creates a new one, which covers the previous one.","titulo":"Three variables with the same name"}}
```

There are two variables, each at its own address. The second one **covers** the first: from line 3 on, `temperature` means the new one. The old one is still in memory with its 25, but there is no longer any way to name it.

The braces on lines 5 and 8 enclose a **block**. The `temperature` created inside it, which on top of that is a string, lives only until the block closes. Then the outer one can be seen again, and the last line prints 77.

This is called **shadowing**: the new variable casts its shadow over the old one.

:::{important} Changing isn't shadowing
With `mut` there is **one** variable that changes its value: same place, same type. With shadowing there are **two** variables: two places, and maybe two types. Shadowing is for taking a step and keeping the result (25 degrees, in Fahrenheit, 77) without making up a new name.
:::

### 5 · Integers in every size

Integers come in sizes, like clothes. The name of the type says it all: a letter and a number of **bits**. A byte is 8 bits.

| Bytes | Only positive numbers and zero | Positive and negative numbers |
|---|---|---|
| 1 | `u8`: from 0 to 255 | `i8`: from −128 to 127 |
| 2 | `u16`: from 0 to 65,535 | `i16`: from −32,768 to 32,767 |
| 4 | `u32`: up to about 4.3 billion | `i32`: up to about 2.1 billion |
| 8 | `u64`: up to about 18 quintillion | `i64`: up to about 9 quintillion |

The `u` stands for *unsigned*, “with no plus or minus sign”; the `i`, for *integer*. With `n` bytes there are the same number of possible values in both columns: in the one on the right, half of them go to the negatives.

:::{tip} Predict
How do the 200 in `a`, the one in `c` and the one in `d` differ in memory? And how does `a` differ from `b`?
:::

```rust
fn main() {
    let a: u8 = 200;
    let b: i8 = -56;
    let c: u16 = 200;
    let d: i32 = 200;
    println!("{a} {b} {c} {d}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/02-variables-5.json","config":{"etiqueta":"u8 · i8 · u16 · i32","idea":"The same number can take up more bytes or fewer, and the same bytes can be different numbers. The type decides.","titulo":"The same number, in several sizes"}}
```

There are two surprises here:

- `a`, `c` and `d` are all 200, but they take up 1, 2 and 4 bytes: `c8`, `c8 00` and `c8 00 00 00`. The extra ones are zeros.
- `a` and `b` have **the same byte**, `c8`, and different values: 200 and −56. Memory doesn't say what each thing is. The type knows.

### 6 · When the number doesn't fit

What if you try to store a 300 in a `u8`, which only goes up to 255?

```rust
fn main() {
    let age: u8 = 300;
    println!("I'm {age} years old");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/02-variables-6.json","config":{"etiqueta":"doesn't fit","idea":"The compiler knows which values fit in each type. If it sees that one doesn't fit, it won't let it through.","titulo":"A 300 in a u8"}}
```

The plane doesn't take off. The note in the terminal explains it: `the literal 300 does not fit into the type u8 whose range is 0..=255`. A *literal* is a value written directly in the program, and `0..=255` means “from 0 to 255”.

In C, the same program compiles. The compiler warns you, but it stores a 44, and the program keeps going as if nothing had happened.

### 7 · Other types: decimals, truth values and letters

```rust
fn main() {
    let gravity: f64 = 9.81;
    let passed: bool = true;
    let letter: char = 'ñ';
    println!("{gravity} {passed} {letter}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/02-variables-7.json","config":{"etiqueta":"f64 · bool · char","idea":"Decimals, true or false and letters: in the end, they are all bytes.","titulo":"Decimals, truth values and letters"}}
```

- **`f64`**, a number with decimals, in 8 bytes. There is a smaller one, `f32`, with 4 bytes and fewer digits. Both almost always store an approximate value, and that has consequences you'll see in chapter 3.
- **`bool`**, true or false: `true` or `false`. It takes up one byte, `01` or `00`.
- **`char`**, a single letter, between single quotes. It takes up **4 bytes**, because any letter from any language fits there, and most emojis too. The `ñ`, a letter from Spanish, is number 241 on the worldwide list, which is called Unicode: 241 in hexadecimal is `f1`.

::::{div}
:class: afondo
### 8 · The compiler looks ahead

Earlier I said that the type of an integer, if nobody says otherwise, is `i32`. The key word is “nobody”.

```rust
fn main() {
    let n = 5;
    let m: u8 = n;
    println!("{n} {m}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/02-variables-8.json","config":{"etiqueta":"inferring","idea":"The compiler doesn't decide the type of n on line 2. It waits to see what is done with it.","titulo":"A type that is decided later"}}
```

`n` isn't an `i32`: it's a `u8`, with just one byte. Line 3 stores `n` in a variable that is a `u8`, and for that to make sense `n` has to be one too. The compiler reads the whole function before deciding. This way of inferring types comes from the family of languages that Haskell belongs to.

If there is no way to know, it asks. With `let x;` and nothing else, it says `type annotations needed`, error E0282: you need to write the type.

### 9 · Constants

Besides variables that don't change, there are **constants**:

```text
const SECONDS_PER_DAY: u32 = 24 * 60 * 60;
```

They look alike, but they aren't the same thing. A `let` variable is calculated when the program gets to its line. A constant is calculated **at compile time**, and its value is written in every place where it appears. That's why you always have to give its type, it can't depend on a variable and it can be declared outside `main`, so that every function can see it. By convention, it's written in capitals.

### 10 · Warnings teach you things too

The compiler warns you about variables that you create and don't use: `unused variable`. It's almost always an oversight. If it's on purpose, start the name with an underscore, `_spare`, and it will keep quiet. It also warns you about a `mut` that isn't needed: `variable does not need to be mutable`.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Creating a variable | `let x = 5;` | `int x = 5;` | `x = 5` |
| Can it change? | No, except with `let mut` | Yes, except with `const` | Yes, always |
| Can it change type? | No | No | Yes |
| Do you have to give the type? | No, it infers it | Yes | No |
| A 300 in one byte | Doesn't compile | Warns, and stores 44 | Its integers grow as much as needed |
| A letter takes up | 4 bytes (`char`) | 1 byte (`char`) | There is no type for a single letter |

Checked with Rust 1.100, GCC 13 and Python 3.13.
:::

## Connections

- Rust infers types, so you write almost as little as in [Python](https://python.antonychanes.com/en/). But once inferred they don't change, as in [C](https://c.antonychanes.com/en/).
- In math, it's normal for things not to change. When you write “let $x = 5$”, nobody expects $x$ to be 12 three lines later.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/chapters/variables","texto":"The same bytes, seen from below. There, a variable without a value contains leftovers of whatever was there before."},
{"libro":"haskell","ruta":"/capitulos/nombres","texto":"The plate, taken to the extreme: there is no `mut`. No variable ever changes, and even so you can program anything."},
{"libro":"cpp","ruta":"/chapters/variables","texto":"The opposite of Rust: everything can change, and to keep something from changing you write `const`."},
{"libro":"go","ruta":"/capitulos/variables","texto":"`x := 5` infers the type too. And if you don't give a variable a value, Go gives it a zero."}
]}
```

## What is still missing

The compiler saw that 300 doesn't fit in a `u8` because the number was written right in front of it. But what if the number comes from a calculation done while the program is running? A `u8` that is 255, and someone adds 1 to it. There was no way to know that on the ground. What does Rust do in the air: store a 0, keep quiet, stop?

## Exercises

1. **Does it compile?** Say which of these pieces compile and, for the ones that don't, why.

   ```text
   (a)  let x = 5;        (b)  let mut x = 5;
        x = 6;                 x = 6;

   (c)  let x = 5;        (d)  let mut x = 5;
        let x = 6;             x = 5.5;
   ```

2. **Choose the size.** Which type would you use to store each thing? (a) a person's age; (b) the temperature of a freezer, in whole degrees Celsius; (c) the world's population, about 8 billion; (d) whether it's raining today; (e) the height of a building, in meters.

3. **Count the bytes.** How many bytes do these five variables take up altogether?

   ```text
   let a: u8 = 1;
   let b: i32 = 2;
   let c: f64 = 3.0;
   let d: char = 'x';
   let e: bool = true;
   ```

4. **Repeated names.** What does this program print?

   ```text
   fn main() {
       let x = 2;
       let x = x + 1;
       {
           let x = x * 10;
           println!("{x}");
       }
       println!("{x}");
   }
   ```

5. **Swapping.** `a` is 1 and `b` is 2. Write a program that swaps their values and prints them. Hint: you'll need a third variable. Which of the three need `mut`?

6. **One byte, two numbers.** In a `u8`, the byte `c8` is 200; in an `i8`, it's −56. How are the two related? Using that, say which number an `i8` makes of the byte that is 255 in a `u8`.

::::{div}
:class: afondo
7. **Which line is the error on?** This program doesn't compile. Before trying it, say which line the compiler will point to, and why.

   ```text
   fn main() {
       let n = 300;
       let m: u8 = n;
       println!("{n} {m}");
   }
   ```

8. **A constant that isn't one.** Why doesn't this compile? How would you fix it while still using `const`?

   ```text
   fn main() {
       let hours = 24;
       const SECONDS: u32 = hours * 60 * 60;
       println!("{SECONDS}");
   }
   ```
::::

## Answers

1. (b) and (c) compile. In (a), `x` has no `mut`: error E0384. In (d) it does have it, but `mut` lets you change the value, not the type: `x` is an integer and 5.5 isn't, error E0308. In (c) nothing changes: the second `let` creates another variable that covers the first one.
2. (a) `u8`: nobody lives to be 256. (b) `i8`: you need the sign, and it goes down to −128. (c) `u64` or `i64`: a `u32` stops at about 4.3 billion. (d) `bool`. (e) `f64`, or `f32`. For (a) and (b), using `i32` isn't a mistake either: it spends 3 more bytes, and that's all.
3. 18: 1 + 4 + 8 + 4 + 1.
4. `30` and `3`. The second `let` creates an `x` that is 3. Inside the block, another one is 30, and it disappears when the block closes. Outside, the one that is 3 can be seen again.
5. This program prints `2 1`:

   ```text
   fn main() {
       let mut a = 1;
       let mut b = 2;
       let saved = a;
       a = b;
       b = saved;
       println!("{a} {b}");
   }
   ```

   The two that change, `a` and `b`, need `mut`. `saved` gets a value and never changes again: it's a plate.
6. 200 − 256 = −56. One byte has 256 values; in an `i8`, the ones above 127 are read by subtracting 256 from them. 255 is 255 − 256 = −1.

::::{div}
:class: afondo
7. On line 2, the one with the `300`: `literal out of range for u8`. Line 3 says that `m` is a `u8`, so `n` has to be one too. And 300 doesn't fit in a `u8`. The error is **found** thanks to line 3, but it **is** on line 2.
8. A constant is calculated at compile time, and `hours` is a variable, which doesn't exist until the program runs: `attempt to use a non-constant value in a constant`, error E0435. The fix is to make it a constant too: `const HOURS: u32 = 24;`.
::::
