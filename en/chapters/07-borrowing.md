---
title: "Borrowing: & and &mut"
subtitle: Many visitors or one builder
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

You want to show a friend what you keep in your storage unit. Do you give her the card? Of course not. You go with her, you open up, she looks at whatever she likes and she leaves. The card never left your pocket.

There are two kinds of people who can come in:

- **Visitors**, who only look. As many as you like can come in: they don't get in each other's way.
- **Builders**, who change things: they move shelves, add boxes, knock down a wall. They have to come in **alone**. Nobody wants to be looking at a shelf while someone else is tearing it out.

And one more rule, just common sense: you don't empty a storage unit with people inside.

## The question

In chapter 6, for a function to read a book you had to hand it over, and it was lost. How do you let someone use a piece of data **without giving up being its owner**?

## The idea

By lending it. A **borrow** (or *reference*) is the address of a piece of data that belongs to someone else. There are two kinds:

| You write | It is | It allows… |
|---|---|---|
| `&book` | A visitor | looking |
| `&mut book` | A builder | looking and changing |

And two rules:

1. At any one time there can be **many visitors or just one builder**. Never both.
2. No borrow can outlast the data that was borrowed.

As always in Rust, they are checked on the ground. The part of the compiler that enforces them has a name of its own: the **borrow checker**.

## Building it

### 1 · A visitor

This is the program with the book that didn't come back, with two extra `&`:

:::{tip} Predict
When `read` ends, will the string be freed?
:::

```rust
fn read(book: &String) {
    println!("Reading {book}");
}

fn main() {
    let mine = String::from("Dr Faustus");
    read(&mine);
    println!("{mine} is still mine");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/07-prestar-1.json","config":{"etiqueta":"&mine","idea":"book doesn't have the card: it only knows where the one who has it is. When it ends, it leaves empty-handed.","titulo":"A book that does come back"}}
```

The two `&` are the two halves of the same deal:

- In the signature, `book: &String` says “just lending it to me is enough”.
- In the call, `read(&mine)` says “I'll lend it to you”.

Look at the frame of `read`. `book` doesn't take up 24 bytes, but 8: it's only an address, that of `mine`. Since it isn't the owner, it doesn't free anything when it disappears. And `mine` never appears crossed out.

### 2 · As many visitors as you like

```rust
fn main() {
    let mine = String::from("Dr Faustus");
    let ana = &mine;
    let luis = &mine;
    println!("{ana}, {luis} and {mine}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/07-prestar-2.json","config":{"etiqueta":"& &","idea":"Just one string, just one owner and two visitors. Nothing is copied on the heap.","titulo":"Three ways of looking at the same thing"}}
```

A borrow can also be stored in a variable. Here there are three names for getting to the same string, but only `mine` is the owner. `ana` and `luis` take up 8 bytes each and contain the same address.

Looking doesn't bother anyone, so there can be a hundred of them.

### 3 · Look, but don't touch

What if a visitor tries to change something?

```rust
fn dedicate(book: &String) {
    book.push_str(", for Ana");
}

fn main() {
    let mine = String::from("Dr Faustus");
    dedicate(&mine);
    println!("{mine}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/07-prestar-3.json","config":{"etiqueta":"E0596","idea":"The signature promises that it's only going to look. The body tries to write.","titulo":"A visitor with a marker"}}
```

It doesn't compile. And that is very useful: when you see `&String` in a signature, you know **without reading the function** that your string will come out of it exactly as it went in.

### 4 · A builder

To change something you've borrowed you need `&mut`:

```rust
fn dedicate(book: &mut String) {
    book.push_str(", for Ana");
}

fn main() {
    let mut mine = String::from("Dr Faustus");
    dedicate(&mut mine);
    println!("{mine}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/07-prestar-4.json","config":{"etiqueta":"&mut","idea":"The function writes in someone else's storage unit, with permission. The owner doesn't change; what's inside does.","titulo":"A builder with a permit"}}
```

There are three `mut`s, and all of them are needed:

- `let mut mine`: the owner accepts that its string may change.
- `&mut mine`: in the call, it gives permission to **this** function.
- `&mut String`: the function warns that it's going to change it.

It looks like a lot, but think of someone reading the program a year from now. Just by seeing `dedicate(&mut mine)` they already know that `mine` may come out different. There are no surprises.

### 5 · Visitors or builders

Now, both things at once:

```rust
fn main() {
    let mut mine = String::from("Dr Faustus");
    let visitor = &mine;
    mine.push_str(", for Ana");
    println!("{visitor}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/07-prestar-5.json","config":{"etiqueta":"E0502","idea":"The visitor came in on line 3 and is still inside on line 5. No builder can come in on line 4.","titulo":"Building work with people inside"}}
```

The error tells the story in three moments: here it's borrowed for looking, here you want to change it and here **someone is still looking**. Take away any of the three and the problem disappears.

Whoever is looking counts on what they see staying still. If it could change halfway through, they would see a half-written string, or something worse. In chapter 8 you'll see what that “something worse” is.

### 6 · The visit is over when the visitor leaves

How long does a borrow last? Not until the `}`, like variables. It lasts **until the last time it's used**.

:::{tip} Predict
It's the previous program, with two lines swapped. Does it compile?
:::

```rust
fn main() {
    let mut mine = String::from("Dr Faustus");
    let visitor = &mine;
    println!("{visitor}");
    mine.push_str(", for Ana");
    println!("{mine}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/07-prestar-6.json","config":{"etiqueta":"until the last use","idea":"The visitor leaves on line 4. On line 5 there's nobody left, and the building work can start.","titulo":"First the visitor, then the builder"}}
```

Yes. The variable `visitor` is still in the frame, but nobody uses it again, and as far as the compiler is concerned the borrow is already over. Many E0502 errors are fixed this way: **by swapping two lines**.

### 7 · Just one builder

```rust
fn main() {
    let mut mine = String::from("Dr Faustus");
    let ana = &mut mine;
    let luis = &mut mine;
    ana.push_str(", Ana's copy");
    luis.push_str(", Luis's copy");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/07-prestar-7.json","config":{"etiqueta":"E0499","idea":"Two people changing the same thing at once. The compiler won't let the second one in.","titulo":"Two builders at once"}}
```

Whose book is it, Ana's or Luis's? If they both write at once, the result depends on who gets there first. In a program this short you can see it coming; in one with a thousand lines, or with several tasks going on at the same time, it's an extremely hard bug to find. In Rust it can't happen.

### 8 · No emptying it with people inside

The second rule: whatever is borrowed has to still be there.

```rust
fn main() {
    let visitor;
    {
        let book = String::from("Dr Faustus");
        visitor = &book;
    }
    println!("{visitor}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/07-prestar-8.json","config":{"etiqueta":"E0597","idea":"book is freed on line 6. On line 7, visitor would want to look at a storage unit that no longer belongs to anyone.","titulo":"A visit to nowhere"}}
```

In C, a program like this compiles, and what it prints is unpredictable. It's called a **dangling pointer**. In Rust, a borrow always leads to something that exists.

::::{div}
:class: afondo
### 9 · Following the arrow: `*`

In chapter 5, `add_one` received a copy of a number and couldn't change the original. With a borrow, it can:

```rust
fn add_one(n: &mut i32) {
    *n += 1;
}

fn main() {
    let mut points = 5;
    add_one(&mut points);
    println!("{points}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/07-prestar-9.json","config":{"etiqueta":"*n","idea":"n is an arrow. *n is what's at the tip.","titulo":"Changing someone else's number"}}
```

`n` is an address; **`*n`** is what's at that address. `*n += 1` means “go where `n` points and add 1 to it”. This is called **dereferencing**.

Why wasn't it needed before? Because with the dot, as in `book.push_str(…)`, Rust follows the arrow on its own. And so does `println!`.

### 10 · The same rule everywhere

“Many reading or one writing” isn't something Rust invented. It's how a document works when people can only edit it in turns, and how banks protect their data.

When two tasks use the same data at the same time, and at least one of them changes it, there is a **data race**: the result depends on who gets there first. The two rules in this chapter make it impossible. That's why, in chapter 19, splitting the work among several threads is going to be much less dangerous than in other languages. And there won't be anything new to learn: it's these very same rules.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Lending for looking | `read(&x)` | `read(&x)`, and the function says `const` | `read(x)`, and trust |
| Lending for changing | `change(&mut x)` | `change(&x)` | `change(x)` |
| Can you tell from the call that it might change? | Yes, by the `mut` | No | No |
| Looking and changing at the same time | Doesn't compile | Compiles | You can, and there are surprises |
| Looking at what no longer exists | Doesn't compile | Compiles, and anything can happen | Can't happen |

A surprise from Python: if you go through the list `[1, 2, 3, 4]` and, on each pass, remove the number you see, it doesn't end up empty. What's left is `[2, 4]`.

Checked with Rust 1.100 and Python 3.13.
:::

## Connections

- **Databases.** If two people buy the last ticket for a concert at the same time, only one of them can get it. The database makes the second one wait: one builder and then the other. Rust solves the same thing on the ground, before the program starts.
- **Math.** The first rule is a logical condition. If $v$ is the number of visitors and $b$ the number of builders, at every moment either $(b = 0)$ or $(b = 1 \text{ and } v = 0)$ must hold.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/chapters/pointers","texto":"The same `&` and `*`, with nobody watching: any pointer can change everything, and nobody checks whether it leads anywhere."},
{"libro":"sql","ruta":"/chapters/transactions","texto":"Two people and just one free place. The database makes the second one wait too."},
{"libro":"cpp","ruta":"/chapters/functions","texto":"There are references there too, with the same `&`. But making sure they don't dangle is up to you."},
{"libro":"haskell","ruta":"/capitulos/nombres","texto":"If nothing can change, everyone is a visitor. A language with no builders."}
]}
```

## What is still missing

Until now we've been lending the whole storage unit. But often **one shelf** is enough: from the string “Dr Faustus”, the word “Faustus”; from a list of a thousand grades, the first ten.

Can you lend a piece? And if, while someone is looking at that shelf, the owner moves all the boxes to a bigger unit, what does the one who stayed there looking see?

## Exercises

1. **Does it compile?** In all of them, `let mut s = String::from("a");` comes first.

   ```text
   // (a)
   let x = &s;
   let y = &s;
   println!("{x} {y} {s}");

   // (b)
   let x = &s;
   s.push_str("b");
   println!("{s}");

   // (c)
   let x = &mut s;
   println!("{s}");
   x.push_str("b");

   // (d)
   let x = &mut s;
   x.push_str("b");
   println!("{s}");
   ```

2. **Reading it twice, again.** In exercise 4 of chapter 6 you fixed this program with `clone`. Now fix it without copying a single letter.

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

3. **Shouting without returning.** Write `fn shout(text: &mut String)`, which adds `"!"` to the string it's lent, and call it three times so that you get `Hello!!!`.

4. **What do you ask for?** For each function, say whether it should receive a `String`, a `&String` or a `&mut String`: (a) one that prints a string to the terminal; (b) one that adds a period at the end; (c) one that says how many bytes it takes up; (d) one that destroys it.

5. **Giving away what's on loan.** Why doesn't it compile? Fix it by swapping two lines.

   ```text
   fn main() {
       let mine = String::from("Dr Faustus");
       let visitor = &mine;
       let gift = mine;
       println!("Looking at {visitor}");
       println!("Giving away {gift}");
   }
   ```

6. **One word is missing.** With the function `dedicate` from section 4, this `main` doesn't compile. What is missing, and where?

   ```text
   fn main() {
       let mine = String::from("Dracula");
       dedicate(&mut mine);
       println!("{mine}");
   }
   ```

::::{div}
:class: afondo
7. **Swapping.** Write `fn swap(a: &mut i32, b: &mut i32)`, which swaps two numbers with each other. Why doesn't `swap(&mut x, &mut x)` compile?

8. **Lending what's on its way out.** The compiler rejects this function with an E0106. Leaving aside what it says, what is absurd about what it's trying to do? How do you fix it?

   ```text
   fn create() -> &String {
       let s = String::from("hello");
       &s
   }
   ```
::::

## Answers

1. (a) Yes: they are two visitors. (b) Yes: `x` isn't used afterward, so the visitor had already left. The compiler only warns that `x` is of no use. (c) No: there is a builder at work, because `x` is used afterward, and `println!` wants to look (E0502). (d) Yes: the building work ends on the second line.
2. Lending it is enough: `fn read(book: &String)` and `read(&mine)`.
3. The string is always the same one, and so is its owner:

   ```text
   fn shout(text: &mut String) {
       text.push_str("!");
   }

   fn main() {
       let mut t = String::from("Hello");
       shout(&mut t);
       shout(&mut t);
       shout(&mut t);
       println!("{t}");
   }
   ```

4. (a) `&String`: it only looks. (b) `&mut String`: it changes it. (c) `&String`. (d) `String`: to destroy it, it has to be its owner. The custom is to ask for **as little as possible**: if looking is enough, don't ask for more.
5. `gift` takes the card while `visitor` is still inside: it's an E0505, `cannot move out of mine because it is borrowed`. If you write `println!("Looking at {visitor}");` before `let gift = mine;`, the visitor has already left and it compiles.
6. The owner's `mut` is missing: `let mut mine`. You can't give permission to change something that you yourself have declared as not changing (E0596).

::::{div}
:class: afondo
7. You need a third variable so as not to lose the first number:

   ```text
   fn swap(a: &mut i32, b: &mut i32) {
       let saved = *a;
       *a = *b;
       *b = saved;
   }

   fn main() {
       let mut x = 1;
       let mut y = 2;
       swap(&mut x, &mut y);
       println!("{x} {y}");
   }
   ```

   `swap(&mut x, &mut x)` would be two builders at once in the same place: E0499.

8. `s` disappears when `create` ends. Returning `&s` would be lending a storage unit that has already been emptied. The solution isn't to lend it but to give it: `fn create() -> String`, and as the last expression, `s`. Borrows that come out of a function are the subject of chapter 10.
::::
