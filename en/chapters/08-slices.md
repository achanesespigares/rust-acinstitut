---
title: "Slices: String, &str and &[T]"
subtitle: One shelf, not the whole storage unit
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

You ask a friend to go to your storage unit and look at some boxes. There's no need to look at all of them. You give him a note with **two numbers**: “start at box 3 and look at 7”.

Those two numbers are enough. You haven't moved anything, you haven't copied anything, and the note fits in the palm of your hand, whether it's about seven boxes or seven thousand.

Now imagine that, while your friend is on his way, you run out of room and move to a bigger unit. Your friend gets there, counts three boxes… in a storage unit that now belongs to someone else.

## The question

How do you lend a piece of something? And how do you stop it from being moved halfway through?

## The idea

A **slice** is that note: a borrow with an **address**, where it starts, and a **length**, how much it takes up.

| You write | Its type | It's a slice of… |
|---|---|---|
| `&book[3..10]` | `&str` | a string |
| `&grades[1..3]` | `&[i32]` | a row of numbers |

Since it's a borrow, it follows the two rules from chapter 7. And it's precisely those rules that prevent the relocation.

## Building it

### 1 · One shelf

:::{tip} Predict
Are the letters of “Faustus” copied? How many blocks will there be on the heap?
:::

```rust
fn main() {
    let book = String::from("Dr Faustus");
    let slice = &book[3..10];
    println!("{slice}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/08-trozos-1.json","config":{"etiqueta":"&book[3..10]","idea":"slice has no letters: it has an address and a length. The letters are still where they were.","titulo":"Seven borrowed letters"}}
```

Just one block. On the heap, the bytes that `slice` lets you see are highlighted: they are the same ones, not a copy.

Positions are counted **from 0**, so the “F” is at position 3. And as with the ranges in chapter 4, the last one isn't included: `3..10` means positions 3 to 9. If one end is missing, the slice goes all the way on that side:

| Slice | Value |
|---|---|
| `&book[3..]` | `Faustus` |
| `&book[..2]` | `Dr` |
| `&book[..]` | `Dr Faustus` |

### 2 · Strings between quotes

Now you can find out what `"Hello"` is. It's a `&str`.

```rust
fn main() {
    let greeting = "Hello";
    let other = greeting;
    println!("{greeting} and {other}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/08-trozos-2.json","config":{"etiqueta":"&str","idea":"The heap is empty. Those letters were already written inside the program.","titulo":"A string that belongs to nobody"}}
```

The heap isn't used here. At compile time, the letters of strings between quotes are stored **inside the program's own file**, and `greeting` is a borrow of that place. Nobody can change them, and they last as long as the program.

Notice too that `greeting` doesn't appear crossed out. A borrow for looking is **copied**: if someone has let you see something, you can tell another person where it is.

Now it's clear what `String::from("Ana")` does: it takes some letters that are in the program and copies them to the heap, where they are yours.

### 3 · Ask for `&str`

What type should a function ask for if it only wants to read a string?

```rust
fn shout(text: &str) {
    println!("{text}!");
}

fn main() {
    let book = String::from("Dr Faustus");
    shout("Hello");
    shout(&book);
    shout(&book[3..]);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/08-trozos-3.json","config":{"etiqueta":"text: &str","idea":"All three times, shout receives the same thing: an address and a length.","titulo":"Any string will do"}}
```

`&str`. With `&String`, as in chapter 7, it would only accept strings from the heap, and only whole ones. With `&str` it accepts everything: a string between quotes, a complete `String` or a slice. Where a `&str` is expected, Rust converts `&book` without your asking.

It's a convention that every Rust program follows: **for reading, `&str`; for keeping, `String`**.

### 4 · The relocation

Before the error, the relocation. What happens when a string grows so much that it doesn't fit in its block?

:::{tip} Predict
Look at which block `list` points to before and after line 4.
:::

```rust
fn main() {
    let mut list = String::from("tea");
    let note = String::from("buy");
    list.push_str(", milk, eggs and a dozen oranges");
    println!("{note}: {list}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/08-trozos-4.json","config":{"etiqueta":"push_str","idea":"Block 1 had 3 bytes, and right next to it is the one belonging to note. There is no room to grow.","titulo":"A bigger storage unit"}}
```

A new block is asked for, the letters are copied and **the old one is freed**. `list` doesn't mind: it's the owner, and its pointer gets updated. But imagine that another variable had been pointing to block 1…

### 5 · Why it can't happen

In chapter 7 we were left with a question: what's wrong with looking while someone else is changing things? Here is the answer.

```rust
fn main() {
    let mut book = String::from("Dr Faustus");
    let slice = &book[3..];
    book.push_str(", by Christopher Marlowe");
    println!("{slice}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/08-trozos-5.json","config":{"etiqueta":"E0502","idea":"If the string relocates on line 4, slice is left pointing to a freed block.","titulo":"Looking at an empty storage unit"}}
```

`slice` points **directly at the letters**. If the string relocates on line 4, on line 5 it would be reading a block that has already been given back. In C it compiles, and sometimes it works and sometimes it doesn't: it depends on whether there was room to grow. It's one of the hardest bugs to find, because the program can work fine for years.

In Rust you don't have to find it. The rule “many visitors or one builder” makes it impossible.

### 6 · One letter that takes up two bytes

```rust
fn main() {
    let word = String::from("née");
    let bytes = word.len();
    let letters = word.chars().count();
    println!("{bytes} bytes and {letters} letters");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/08-trozos-6.json","config":{"etiqueta":"UTF-8","idea":"Look at the bytes on the heap: 6e is the n, 65 is the e… and the é is two of them, c3 and a9.","titulo":"The “é” takes up twice as much"}}
```

In Rust, strings are always stored in **UTF-8**, the way of writing text that almost the whole web uses. English letters take up one byte; accented letters, “ñ” and “ç” take up two; the euro sign takes up three; and most emojis take up four or more.

That's why there are two different questions. `len()` says **how many bytes** it takes up, and it's instant, because that's written down on the stack. `chars().count()` counts **the letters**, and to do that it has to go through them.

### 7 · Cutting a letter in half

Slices are measured in bytes. What happens if the cut falls in the middle of the “é”?

```rust
fn main() {
    let word = String::from("née");
    println!("About to cut {word}");
    let slice = &word[0..2];
    println!("{slice}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/08-trozos-7.json","config":{"etiqueta":"panic","idea":"Bytes 0 and 1 are the n and half an é. Half a letter isn't text.","titulo":"Half an “é”"}}
```

It compiles, because the compiler doesn't know what letters there will be. But when it runs, the program panics, and the message is wonderful: byte 2 is **inside the “é”**, which takes up bytes 1 and 2.

Other languages would give you half a letter without saying a word, and on the screen you'd see one of those broken strings with strange symbols.

### 8 · A row of numbers

Slices aren't only for strings. An **array** is a row of data of the same type, one after another, and it's written between square brackets. You can lend slices of it too.

```rust
fn sum(grades: &[i32]) -> i32 {
    let mut total = 0;
    for n in grades {
        total += n;
    }
    total
}

fn main() {
    let grades = [7, 9, 4, 6];
    let t = sum(&grades[1..3]);
    println!("{t}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/08-trozos-8.json","config":{"etiqueta":"&[i32]","idea":"The function receives an address and a length. It doesn't know whether there are more numbers before or after.","titulo":"The two in the middle"}}
```

The type of `grades` is `[i32; 4]`: four integers. It lives entirely on the stack, and that's why its size is fixed and is part of the type. If `sum` asked for an `[i32; 4]`, it would only work for rows of four. By asking for `&[i32]`, it works for any length: `sum(&grades)` adds up all four.

And in `for n in grades`, `n` is a borrow of each number, one per pass.

### 9 · The box that doesn't exist

To read a single element you write its position: `grades[1]`. What if there aren't that many?

```rust
fn get(grades: &[i32], pos: usize) -> i32 {
    grades[pos]
}

fn main() {
    let grades = [7, 9, 4, 6];
    println!("{}", get(&grades, 1));
    println!("{}", get(&grades, 4));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/08-trozos-9.json","config":{"etiqueta":"panic","idea":"There are four numbers, at positions 0, 1, 2 and 3. Position 4 doesn't exist.","titulo":"One position too many"}}
```

Panic: `the len is 4 but the index is 4`. Every time you use a position, Rust checks that it exists. In C it isn't checked, and the program reads **whatever is at that spot in memory**, no matter what it is.

`usize` is the type for positions and lengths: an unsigned integer, because there are no negative boxes.

::::{div}
:class: afondo
### 10 · Growing without relocating every time

If a string relocated every time it grew, adding a thousand letters one by one would mean a thousand relocations. So, when it runs out of room, it asks for **at least double** what it had. This is what happens when you add `"Rust "`, which is 5 bytes, six times:

| Pass | Length | Capacity |
|---|---|---|
| 1 | 5 | 8 |
| 2 | 10 | 16 |
| 3 | 15 | 16 |
| 4 | 20 | 32 |
| 5 | 25 | 32 |
| 6 | 30 | 32 |

Six additions and only three requests for a block. With a thousand passes, there would be eleven. And if you know beforehand how much it's going to take up, `String::with_capacity(5000)` asks for the room just once.

### 11 · What is a letter?

Not even `chars()` always counts what you would count:

| Text | Bytes | `chars` |
|---|---|---|
| `é` | 2 | 1 |
| `é`, written as “e” plus a separate accent | 3 | 2 |
| 👍 | 4 | 1 |
| 👨‍👩‍👧 | 18 | 5 |

The family is three people joined by two invisible characters. That's why Rust doesn't let you write `text[3]`: it makes you say whether you want a byte, a character or a slice, because “letter 3” doesn't always mean something.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| A slice of a string | `&s[3..10]`, without copying | There isn't one: you copy, or keep count by hand | `s[3:10]`, which makes a copy |
| How does it know how long it is? | It's written down | By going through it until it finds a 0 | It's written down |
| “née” has a length of… | 4, in bytes | 4, in bytes | 3, in letters |
| A position that doesn't exist | Panic | Reads whatever is there | `IndexError` |
| A slice that goes past the end | Panic | Reads whatever is there | Trims it, without telling you |

Checked with Rust 1.100, GCC 13 and Python 3.13.
:::

## Connections

- **Heartbleed.** In 2014 it was discovered that a C program used by a large part of the secure web didn't check a length. All you had to do was ask it for more bytes than there were, and it returned up to 64 KB of whatever was next to them in memory: [passwords and secret keys included](https://wiki.openssl.org/index.php/SECADV_20140407). It's what you saw in section 9, without the panic.
- **Math.** `3..10` is a half-open interval, $[3, 10)$. It has two advantages: its length is a subtraction, $10 - 3 = 7$, and two in a row, such as $[0, 3)$ and $[3, 10)$, fit together without overlapping or leaving a gap.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/chapters/strings","texto":"There a string doesn't know how long it is: you have to go through it until you find a zero byte. And if someone forgets to put it there…"},
{"libro":"julia","ruta":"/chapters/strings","texto":"It also counts in bytes and it also complains if you cut a letter in half."},
{"libro":"cpp","ruta":"/chapters/references","texto":"The same two-number note exists there, but nobody watches out for the relocation."},
{"libro":"go","ruta":"/capitulos/slices","texto":"Slices are bread and butter there. They can grow, and sometimes they relocate without telling the others."}
]}
```

## What is still missing

For each student you want to store their name, their age and their grade. An array won't do: they are three different types. With three separate variables, functions start asking for `name`, `age`, `grade`, `group`, `email`… and one day you pass them in the wrong order.

What goes together should travel together. Can you **invent a new type**?

## Exercises

1. **Trim it.** With `let s = String::from("strawberry");`, what is the value of each slice? (a) `&s[0..3]`; (b) `&s[3..]`; (c) `&s[..5]`; (d) `&s[2..2]`.

2. **On the stack.** What type is each one, and how many bytes does it take up **on the stack**? (a) `"Hello"`; (b) `String::from("Hello")`; (c) `[1, 2, 3]`; (d) `&s[1..]`, if `s` is a `String`.

3. **Count the bytes.** Without running anything, what does `len()` give for “tree”, “façade”, “soufflé”, “elephant” and “jalapeño”?

4. **The largest.** Write `fn largest(grades: &[i32]) -> i32`, which returns the highest grade. Hint: start by assuming that it's `grades[0]`.

5. **A slice that gets in the way.** Why doesn't it compile? Fix it by moving one line. (`clear` leaves a string empty.)

   ```text
   fn main() {
       let mut s = String::from("here and there");
       let start = &s[..4];
       s.clear();
       println!("{start}");
   }
   ```

6. **The same first letter.** This function says whether two words start the same way. Which words, among those you'd find in an English dictionary, make it panic? Why?

   ```text
   fn same_initial(a: &str, b: &str) -> bool {
       a[..1] == b[..1]
   }
   ```

::::{div}
:class: afondo
7. **The first word.** Write `fn first(text: &str) -> &str`, which returns the first word **without copying it**. Hint: `for (i, c) in text.char_indices()` goes through each letter with its position in bytes, and a space is written `' '`.

8. **Backward.** Write `fn reverse(text: &str) -> String`. With “star” it has to give “rats”, and with “née”, “eén”. Hint: `text.chars().rev()` goes through the letters from back to front, and `s.push(c)` adds a letter to a `String`. Why does it return a `String` this time?
::::

## Answers

1. (a) `str`. (b) `awberry`. (c) `straw`. (d) An empty string: it starts and ends at the same place, and that isn't an error.
2. (a) `&str`, 16 bytes. (b) `String`, 24 (and another 5 on the heap). (c) `[i32; 3]`, 12. (d) `&str`, 16.
3. 4, 7, 8, 8 and 9. Each “ç”, each “é” and each “ñ” adds an extra byte. “elephant” has none of them.
4. With `[7, 9, 4, 6]` it gives 9:

   ```text
   fn largest(grades: &[i32]) -> i32 {
       let mut m = grades[0];
       for n in grades {
           if *n > m {
               m = *n;
           }
       }
       m
   }
   ```

   `n` is a borrow, so to compare and store the number you have to follow the arrow: `*n`.

5. `start` is a visitor that is still used on the last line, and `clear` is a builder (E0502). If you write `println!("{start}");` before `s.clear();`, it compiles.
6. The ones that start with an accented letter: “éclair”, “élan”, “über”… Their first letter takes up two bytes, and `[..1]` cuts it in half.

::::{div}
:class: afondo
7. As soon as a space appears, whatever comes before it is returned. If there isn't one, the word is the whole string:

   ```text
   fn first(text: &str) -> &str {
       for (i, c) in text.char_indices() {
           if c == ' ' {
               return &text[..i];
           }
       }
       text
   }
   ```

   This function returns a borrow. How does the compiler know that it doesn't dangle? You'll see in chapter 10.

8. The letters in reverse order aren't anywhere in memory, so they can't be lent: you have to create a new string.

   ```text
   fn reverse(text: &str) -> String {
       let mut s = String::new();
       for c in text.chars().rev() {
           s.push(c);
       }
       s
   }
   ```
::::
