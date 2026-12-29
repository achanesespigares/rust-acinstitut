---
title: "Ownership: exactly one owner"
subtitle: The card to the storage unit
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

Some things don't fit at home, and that's what storage units are for. You rent one, put your boxes in it and they give you **a card** that opens the door. The card goes in your pocket; the boxes don't.

Imagine a storage company with three rules:

1. Each unit has a holder: whoever carries the card.
2. There is only one card. You can give it to someone else, but then **you can't get in anymore**.
3. When the holder leaves, they empty the unit first and give it back.

With those rules, there are three problems that can't happen. Nobody spends years paying for a forgotten unit. Nobody empties someone else's unit. And nobody uses an old card to open a door that now belongs to another person.

## The question

A number fits in a frame on the stack. But what about a string, which can have three letters or three million? Where is it stored? And, above all, **who throws it away when it's no longer needed?**

## The idea

What doesn't fit on the stack is stored on the **heap**: an area of memory where you ask for pieces, called **blocks**, of whatever size you need. It's the building with the storage units.

What stays on the stack is the card: the address of the block and little else.

And in Rust, blocks follow the three rules. They're called the **ownership** rules:

1. Each piece of data has an **owner**: a variable.
2. It has only **one**. If you give it to another variable, the data **moves**, and the first variable can no longer be used.
3. When the owner disappears, the data **is freed**.

There are only three of them, but almost everything that makes Rust different comes from them. And there is something even better: they aren't checked in the air, while the program is flying. They are checked **on the ground**. If a program breaks one, it doesn't compile.

## Building it

### 1 · The card and the storage unit

:::{tip} Predict
`age` is a number and `name` is a string. Which of the two needs a block on the heap?
:::

```rust
fn main() {
    let age = 20;
    let name = String::from("Ana");
    println!("{name} is {age} years old");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/06-propiedad-1.json","config":{"etiqueta":"String","idea":"The number lives entirely on the stack. As for the string, only its card is on the stack; the letters are on the heap.","titulo":"A number and a string"}}
```

`String` is the type for strings that can grow and change, and `String::from("Ana")` creates one: it asks for a block on the heap and copies the letters into it.

The card is the variable `name` itself. It takes up 24 bytes on the stack, whether the string has three letters or three million. It's three numbers of 8 bytes each:

| What it stores | Here | What it means |
|---|---|---|
| An address, the **pointer** | the address of block 1 | Which storage unit it is in |
| The length | 3 | How many bytes there are inside |
| The capacity | 3 | How many fit without asking for a bigger one |

And in the last step, without anyone asking, Rust gives the block back.

### 2 · Whoever leaves cleans up

A variable disappears when the program gets to the `}` that closes the part of the program it lives in. If it owns something, that something is freed at that moment.

```rust
fn main() {
    let city = String::from("Barcelona");
    {
        let street = String::from("Aribau");
        println!("{street}, {city}");
    }
    println!("{city}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/06-propiedad-2.json","config":{"etiqueta":"}","idea":"Each block on the heap lives as long as its owner. Not one step more, not one step less.","titulo":"Two owners, two lives"}}
```

`street` has a short life, and so does its string. `city` makes it to the end.

It's what you do by hand in C, with `free`. Rust does it for you, but nobody is keeping watch while the program runs: the compiler knows where each variable ends, and **writes the instruction itself** at that point.

### 3 · Giving away the card

:::{tip} Predict
After line 3, how many blocks will there be on the heap? One or two?
:::

```rust
fn main() {
    let book = String::from("Dr Faustus");
    let gift = book;
    println!("{gift}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/06-propiedad-3.json","config":{"etiqueta":"moving","idea":"The card is handed over, not the boxes. The block stays where it was and only changes owners.","titulo":"A gift"}}
```

**One.** Not a single letter is touched on the heap. The only thing that passes from `book` to `gift` is the 24 bytes of the card, and that's why moving is so fast: it costs the same with a title as with the whole play.

From line 3 on, `book` appears crossed out. It has given away its card.

### 4 · The one that no longer has it

So what happens if you use `book`?

```rust
fn main() {
    let book = String::from("Dr Faustus");
    let gift = book;
    println!("{gift}");
    println!("{book}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/06-propiedad-4.json","config":{"etiqueta":"E0382","idea":"The compiler keeps track of each card, and it sees that book has already given its card away.","titulo":"A card that is no longer yours"}}
```

It's the most famous error in Rust, **E0382**. You'll see it hundreds of times, and it always tells the same story in three sentences: where the card was given away, where you want to use it afterward and why it was given away instead of being copied.

:::{note} Why so strict?
The 24 bytes of `book` are still there. Why not let them be used? Because then there would be **two** cards for the same storage unit. When the program got to the last `}`, both owners would leave, and both would try to empty it. The second one would be emptying a place that is no longer its own, and that may already belong to some other piece of data. In C that compiles, and it's one of the worst bugs there is.
:::

### 5 · Giving it to a function

With numbers, calling a function was dictating. With a `String`, it's **handing over**.

:::{tip} Predict
When is the string freed? At the end of `main` or earlier?
:::

```rust
fn read(book: String) {
    println!("Reading {book}");
}

fn main() {
    let mine = String::from("Dr Faustus");
    read(mine);
    println!("The end");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/06-propiedad-5.json","config":{"etiqueta":"read(mine)","idea":"The card passes to the function's parameter. And when the function ends, it leaves with it.","titulo":"A book that doesn't come back"}}
```

Earlier: when `read` ends. The parameter `book` is a variable like any other, and now it's the owner. When its frame goes away, it goes too, and the string is freed. `main` is still running, but its book no longer exists.

### 6 · And getting it back

The card can come out just as it goes in: all you have to do is return it.

```rust
fn bind(mut book: String) -> String {
    book.push_str(" (leather)");
    book
}

fn main() {
    let mine = String::from("Dr Faustus");
    let bound = bind(mine);
    println!("{bound}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/06-propiedad-6.json","config":{"etiqueta":"-> String","idea":"The card goes from mine to book, and from book to bound. At any given moment only one of them has it.","titulo":"There and back"}}
```

`push_str` adds letters at the end of a string. Since they don't fit in the block, Rust asks for it to be enlarged. `bind` can do it because it's the owner: with your own storage unit, you do as you please.

And although `book` disappears when the function ends, this time nothing is freed. It's no longer the owner.

### 7 · Another storage unit just like it

And what if you really do want two? Then you ask for another one and copy everything, on purpose:

```rust
fn main() {
    let mine = String::from("Dr Faustus");
    let yours = mine.clone();
    println!("{mine} and {yours}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/06-propiedad-7.json","config":{"etiqueta":"clone","idea":"Two blocks, two owners, two different cards. Whatever happens to one makes no difference to the other.","titulo":"Two copies"}}
```

`clone` copies the whole block. With a title you don't notice; with the complete play, you do. That's why Rust never does it on its own: **if something is expensive, you can see it written** in the program.

When a program doesn't compile, you'll be tempted to add `.clone()` here and there until it works. It does work, but there is almost always something better, and it's the next chapter.

### 8 · What doesn't have a card

Then why, in chapter 2, could we write `let b = a;` with numbers and go on using both?

```rust
fn main() {
    let a = 5;
    let b = a;
    let book = String::from("Dracula");
    let gift = book;
    println!("{a}, {b} and {gift}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/06-propiedad-8.json","config":{"etiqueta":"Copy","idea":"Lines 3 and 5 are written the same way. But the number is copied and the string is moved.","titulo":"Copying or moving"}}
```

Because a 5 fits entirely on the stack. There is no storage unit, no card, nothing to give back: copying its 4 bytes gives two complete, independent numbers. Rust calls types like that **`Copy`**:

| They are copied | They are moved |
|---|---|
| Integers: `i32`, `u8`… | `String` |
| Numbers with decimals: `f64` | `Vec`, which you'll see in chapter 13 |
| `bool` and `char` | Almost everything that has something on the heap |

That's what one of the three sentences of error E0382 says: `String`, *which does not implement the `Copy` trait*. In other words, it isn't one of the types that are copied.

::::{div}
:class: afondo
### 9 · Giving it back early

If a very large string is no longer needed, you don't have to wait for the `}`. `drop` frees it on the spot:

```rust
fn main() {
    let draft = String::from("Dear Ana");
    let letter = draft.clone();
    drop(draft);
    println!("{letter}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/06-propiedad-9.json","config":{"etiqueta":"drop","idea":"drop takes the card… and leaves.","titulo":"Tearing up the draft"}}
```

The nice part is how it's made. Rust's `drop` function has an **empty** body: it receives the data, becomes its owner and ends. Rule 3 says it all.

### 10 · “It may have given it away”

:::{tip} Predict
`raining` is `false`, so the program never goes into the `if` and `umbrella` never moves. Does it compile?
:::

```rust
fn main() {
    let raining = false;
    let umbrella = String::from("black");
    if raining {
        let backpack = umbrella;
        println!("{backpack}");
    }
    println!("{umbrella}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/06-propiedad-10.json","config":{"etiqueta":"E0382","idea":"It isn't enough for the compiler that it isn't raining today. It has to be right every time.","titulo":"In case it rains"}}
```

It doesn't compile. The compiler works on the ground: it doesn't know which path the program will take, and it doesn't even look at the value of `raining`. If **any** path gives the card away, then once the paths come back together it treats the card as gone.

So Rust rejects some programs that would have worked. That's the price to pay for every program it does accept being right.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| With data on the heap, `b = a`… | Moves: `a` can no longer be used | Copies the address: both point to the same thing | Gives the same thing another name |
| Really copying it | `a.clone()` | `strdup(a)`, or `malloc` and copy | `a.copy()`, for a list |
| Who frees it? | Its owner, when it disappears | You, with `free` | Python, when nobody uses it anymore |
| When is it known? | On the ground | Never: you have to remember | In the air: it keeps count of who is using it |
| Using it after freeing it | Doesn't compile | Compiles, and anything can happen | Can't happen |
| Freeing it twice | Doesn't compile | Compiles, and fails when it runs | Can't happen |

C trusts you. Python doesn't, and checks everything while the program runs. Rust doesn't either, but it checks beforehand.

Checked with Rust 1.100, GCC 13 and Python 3.13.
:::

## Connections

- **Security.** According to Microsoft, about 70% of the security flaws it fixed each year came from misusing memory ([its security center, 2019](https://msrc.microsoft.com/blog/2019/07/we-need-a-safer-systems-programming-language)). They are, above all, programs in C and C++ that go outside their own space or use what is no longer theirs. That's why Rust has made its way into Windows, Android and the Linux kernel.
- **Math.** Each block corresponds to one variable, and only one. It's an injective function: two different owners never have the same block.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/chapters/malloc","texto":"Storage units with no rules: anyone can copy the card, and giving them back is up to you. There you can see all three disasters."},
{"libro":"cpp","ruta":"/chapters/destructor","texto":"This is where the idea that the owner cleans up on leaving comes from. You can also move, but nobody stops you from using what you've already given away."},
{"libro":"julia","ruta":"/chapters/memory","texto":"Another solution: a cleaning service that comes by from time to time and empties the storage units nobody uses anymore."},
{"libro":"haskell","ruta":"/capitulos/listas","texto":"There nothing ever changes, so sharing is never dangerous, and no owners are needed."}
]}
```

## What is still missing

Go back to section 5. We only wanted to **read** a book, and to do it we had to hand over the card and were left without it. The way out was to ask for it back, as in section 6. But it's absurd: nobody changes the holder of a storage unit just so that a friend can see what's inside.

The normal thing would be to open the door for them, let them look and have them leave, without letting go of the card. In Rust, that's called **borrowing**: you lend, and they borrow.

## Exercises

1. **Follow the card.** At the end of this program, how many blocks are there on the heap? Who is the owner? Which variables can no longer be used?

   ```text
   fn main() {
       let a = String::from("one");
       let b = a;
       let c = b;
       println!("{c}");
   }
   ```

2. **Does it compile?** Decide without running anything:

   ```text
   // (a)
   let a = 5;
   let b = a;
   println!("{a} {b}");

   // (b)
   let a = String::from("x");
   let b = a;
   println!("{b}");

   // (c)
   let a = String::from("x");
   let b = a;
   let c = a;
   println!("{b} {c}");

   // (d)
   let a = String::from("x");
   let b = a.clone();
   let c = a;
   println!("{b} {c}");
   ```

3. **When is it freed?** On which line is `a`'s string freed? What about `b`'s? Careful: there's a catch.

   ```text
   fn main() {
       let a = String::from("sun");
       {
           let b = String::from("moon");
           let c = a;
           println!("{b} and {c}");
       }
       println!("The end");
   }
   ```

4. **Reading it twice.** This program doesn't compile. What happens on the second pass? Fix it with `clone`.

   ```text
   fn read(book: String) {
       println!("Reading {book}");
   }

   fn main() {
       let mine = String::from("Dr Faustus");
       for _ in 1..=2 {
           read(mine);
       }
   }
   ```

5. **Shouting.** Write `fn shout(text: String) -> String`, which adds `"!"` to the end of the string and returns it. Use it twice in a row with `"Hello"`, so that you get `Hello!!`.

6. **Count the storage units.** How many live blocks are there on the heap right after line 4? What was the most there ever were?

   ```text
   fn main() {
       let a = String::from("x");
       let b = a.clone();
       let c = b;
       println!("{a} {c}");
   }
   ```

::::{div}
:class: afondo
7. **From C to Rust.** This piece of C compiles, but it uses a string that has already been freed. Translate it to Rust line by line, with `drop` instead of `free`. On which line does the compiler complain?

   ```text
   char *a = strdup("Ana");
   char *b = a;
   free(a);
   puts(b);
   ```

8. **The longer one.** Write `fn longer(a: String, b: String) -> String`, which returns the longer of the two strings. Hint: `a.len()` tells you how many bytes it takes up. What happens to the one that isn't returned?
::::

## Answers

1. There is just one block, and its owner is `c`. `a` and `b` have given the card away, and they can no longer be used.
2. (a) Yes: numbers are copied. (b) Yes: `a` can no longer be used, but nobody uses it. (c) No: on the third line, `a` no longer has the card (E0382). (d) Yes: `b` has its own copy, and `a` still had its own to give to `c`.
3. Both of them, on line 7, at the inner `}`. The catch is that `a`'s string has moved to `c`, and `c` disappears there. What counts is who the owner is at that moment, not who the first one was.
4. On the first pass, `mine` hands over the card; on the second it no longer has it. The compiler puts it this way: `value moved here, in previous iteration of loop`. With `read(mine.clone());` it compiles: each pass hands over a new copy.
5. The card goes in and comes out twice:

   ```text
   fn shout(mut text: String) -> String {
       text.push_str("!");
       text
   }

   fn main() {
       let t = shout(shout(String::from("Hello")));
       println!("{t}");
   }
   ```

6. Two, and that is also the most there ever were. `clone` asks for the second one; `let c = b;` only passes the card to someone else.

::::{div}
:class: afondo
7. On `drop(a)`, with an E0382: `use of moved value`. When you write `let b = a;`, the owner becomes `b`, so `a` can't free anything.

   ```text
   let a = String::from("Ana");
   let b = a;
   drop(a);
   println!("{b}");
   ```

8. The one that isn't returned is freed when `longer` ends, because its owner, `a` or `b`, disappears along with the frame.

   ```text
   fn longer(a: String, b: String) -> String {
       if a.len() > b.len() { a } else { b }
   }

   fn main() {
       let t = longer(String::from("sun"), String::from("moon"));
       println!("{t}");
   }
   ```
::::
