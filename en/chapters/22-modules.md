---
title: Modules, crates and Cargo
subtitle: The counter and the back room
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

You walk into a bakery. There's a **counter**: you ask for three loaves, you pay and off you go with them.

Behind it there's a door with a sign: **staff only**. That's the **back room**, where the oven, the flour and the recipe are. You don't go in there.

Don't they trust you? That isn't it. The thing is, as long as you don't go in, the baker is **free**. They can change the oven tonight, or the flour, or hire their cousin. Tomorrow you'll ask for three loaves, you'll get three loaves and **you won't have noticed a thing**.

If every customer went in to scoop out flour with their own spoon, the baker couldn't even move the sack.

## The question

So far, our programs have fit on a page and everything was in plain sight. That's exactly why chapter 21 ended badly: anyone could stick their hand inside a `MyBox`.

How do you split a program into pieces, each one with its counter and its back room? And how do I buy from **someone else's** bakery?

## The idea

It comes in three sizes:

| | What it is | On the street |
|---|---|---|
| **Module** | A piece of a program, with its own door | A shop |
| **Crate** | What gets compiled in one go: a program or a library | A crate of goods |
| **Cargo** | The one that brings you other people's crates | The one who places the orders |

The names aren't an accident: a *crate* is the box that goods are shipped in, and *cargo* is what the ship is carrying.

There's just one rule: **inside a module, everything is in the back room**. To put something on the counter, you have to write **`pub`**.

## Building it

### 1 · Staff only

:::{tip} Predict
The module is opened with `mod`, and you ask for its things with `::`. Which of the two requests in `main` will bother the compiler?
:::

```rust
mod bakery {
    pub fn order(loaves: i32) -> i32 {
        loaves * price()
    }

    fn price() -> i32 {
        2
    }
}

fn main() {
    println!("{}", bakery::order(3));
    println!("{}", bakery::price());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/22-modulos-1.json","config":{"etiqueta":"E0603","idea":"There are two functions inside the module. Only one of them has pub.","titulo":"The door to the back room","traduce":{"private function":"this function is private","function `price` is private":"the function `price` is private"}}}
```

The second one. And look at line 3: `order` calls `price` without any trouble, because **it works there**.

We haven't written “private” anywhere. There's no need: if you don't say anything, the door is locked.

### 2 · The key

The fields of a `struct` have a door too, and each field has its own. Let's play a dirty trick on a `Vec`: it has two items, and we're going to tell it that it has a hundred.

```rust
fn main() {
    let mut v = vec![7, 8];
    v.len = 100;
    println!("{}", v.len());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/22-modulos-2.json","config":{"etiqueta":"E0616","idea":"Inside, a Vec keeps a note of how many items it has. What if we change it?","titulo":"A hundred items, because I say so","traduce":{"private field":"this field is private","field `len` of struct `Vec` is private":"the `len` field of the `Vec` struct is private"}}}
```

Phew! If we could, `v[50]` would read a storage unit that isn't ours.

This is the lock that our `MyBox` was missing. All you have to do is put it in a module, and leave **the field without `pub`**:

```text
mod my_box {
    pub struct MyBox {
        p: *mut i32,        ← no pub
    }

    impl MyBox {
        pub fn new(n: i32) -> MyBox { … }
        pub fn view(&self) -> &i32 { … }
    }
}
```

From the outside, `c.p = …` is now an E0616. The electrical panel is finally locked.

And why wasn't it locked before? Because **the key belongs to the module**, not to the `struct`. Everyone in the same shop shares the key, and in a program without modules everyone is in the same shop.

### 3 · A rule that becomes a law

:::{tip} Predict
A piggy bank that lets you put coins in and count them. After this program, how would you take a coin out?
:::

```rust
mod piggy_bank {
    pub struct PiggyBank {
        coins: u32,
    }

    impl PiggyBank {
        pub fn new() -> PiggyBank {
            PiggyBank { coins: 0 }
        }

        pub fn insert(&mut self, n: u32) {
            self.coins += n;
        }

        pub fn count(&self) -> u32 {
            self.coins
        }
    }
}

use piggy_bank::PiggyBank;

fn main() {
    let mut p = PiggyBank::new();
    p.insert(3);
    p.insert(2);
    println!("{}", p.count());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/22-modulos-3.json","config":{"etiqueta":"piggy bank","idea":"To change the coins, main always has to go through the counter.","titulo":"In, yes; out, no"}}
```

**You can't.** Nobody has made that slot, and you can't cut one from outside the module.

Think about what that means. “No money comes out of the piggy bank” was a rule of yours, the kind you write in a comment and someone breaks in March. Now it's **a law**: a program that breaks it doesn't compile.

And if one day the coins don't add up, you know where to look. The bug is **inside the module**, because nobody else has been able to touch them.

### 4 · `use`: saving the number

The full name of the piggy bank is `piggy_bank::PiggyBank`, like an address: the shop and, inside it, the thing. Writing it every time gets tiring, and that's why the program above has this line:

```text
use piggy_bank::PiggyBank;
```

`use` **doesn't bring anything in**. The piggy bank was already there. You're just saving the number in your phone, so that you don't have to dial the whole thing every time.

Addresses can start in three ways:

| It starts with | It means |
|---|---|
| `crate::` | From the entrance of my program |
| `super::` | From the shop that has this one inside it |
| `std::` or `rand::` | From another crate: the standard library, or one I've ordered |

### 5 · A file for each shop

When a module grows, it moves into a file of its own. You just have to swap its braces for a semicolon:

```text
// src/main.rs
mod bakery;

fn main() {
    println!("{}", bakery::order(3));
}
```

```text
// src/bakery.rs
pub fn order(loaves: i32) -> i32 {
    loaves * price()
}

fn price() -> i32 {
    2
}
```

`mod bakery;` tells the compiler: “a module goes here, and what's in it is in `bakery.rs`”.

:::{tip} Predict
The file `bakery.rs` is in the folder, right next to this one. Does it compile?
:::

```rust
fn main() {
    println!("{}", bakery::order(3));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/22-modulos-4.json","config":{"etiqueta":"E0433","idea":"bakery.rs exists, and it's well written. Is that enough?","titulo":"The file is right there","traduce":{"use of unresolved module or unlinked crate `bakery`":"I don't know any module or crate called `bakery`","cannot find module or crate `bakery` in this scope":"I can't find any module or crate called `bakery` here"}}}
```

No. **Having the shop isn't enough: you have to put it on the map.** The compiler starts with `main.rs` and only knows the modules that someone has named with a `mod`. If it sees the file right there, it suggests it to you, but it won't take the liberty of adding it.

### 6 · Cargo: placing an order

Let's roll a die. Except that Rust doesn't know how: its standard library is still **trying out** random numbers, and the regular version won't let you use them.

We'll have to order it. The libraries that people publish are on [crates.io](https://crates.io), and the one for random numbers is called `rand`:

```text
$ cargo add rand
```

All that command does is write one line in `Cargo.toml`, which is the **order form**:

```text
[dependencies]
rand = "0.10.5"
```

And with that, you have your die:

```text
fn main() {
    println!("{}", rand::random_range(1..=6));
}
```

When you do `cargo run`, Cargo downloads the crate, compiles it and joins it to your program. There's no need for a `mod` here: everyone knows about the crates that have been ordered.

What exactly has arrived? Ask it:

```text
$ cargo tree
die v0.1.0
└── rand v0.10.5
    ├── chacha20 v0.10.2
    │   ├── cfg-if v1.0.5
    │   ├── cpufeatures v0.3.2
    │   └── rand_core v0.10.1
    ├── getrandom v0.4.4
    │   ├── cfg-if v1.0.5
    │   ├── libc v0.2.192
    │   └── rand_core v0.10.1
    └── rand_core v0.10.1
```

Count them. **You've ordered one and seven have arrived**: `rand` has its suppliers too, and its suppliers have theirs.

### 7 · Which version?

A version number isn't decoration. It's **a message** from whoever wrote the library, with three slots:

| What changes is the… | From 1.4.0 to… | It means |
|---|---|---|
| third | 1.4.1 | I've fixed a bug |
| second | 1.5.0 | There are new things, but what was there before stays the same |
| **first** | **2.0.0** | **I've changed the counter.** Your program may stop working |

And that's why, when you write `"1.4.0"` on the order form, Cargo doesn't read “1.4.0”. It reads “1.4.0 **or a newer one that won't break my program**”.

```{anywidget} ../widgets/pedido.mjs
{"config":{"titulo":"Which one will Cargo bring?","etiqueta":"versions","idea":"Choose what you're ordering at the top, and point below at the version you think will arrive.","hay":["1.4.0","1.4.7","1.9.2","2.0.1"],"pedidos":[{"pide":"1.4.0","valen":["1.4.0","1.4.7","1.9.2"],"nota":"All the ones that start with <code>1.</code> and aren't older than the one you ordered will do, and Cargo takes the newest. <code>2.0.1</code> won't do: the first number has changed, and that means something may stop working."},{"pide":"=1.4.0","valen":["1.4.0"],"nota":"With an <code>=</code> in front, only that one will do, and no other. You won't get the bug fixes either."},{"pide":"2","valen":["2.0.1"],"nota":"Ordering <code>2</code> means “a two, whichever it is”."},{"pide":"0.3.1","hay":["0.3.1","0.3.8","0.4.0"],"valen":["0.3.1","0.3.8"],"nota":"A zero in front means “we're still under construction”. There, the number that warns you that something breaks is the <b>second</b> one, and that's why <code>0.4.0</code> won't do."}]}}
```

So can your program change from one day to the next without you touching anything? No, because there's another piece of paper. The first time the order arrives, Cargo writes down in **`Cargo.lock`** exactly which version came. It's **the packing slip**. From then on, it will always bring the same thing, until you say `cargo update`.

- `Cargo.toml` is **what you order**, and you write it.
- `Cargo.lock` is **what arrived**, and Cargo writes it.

### 8 · Who do you trust?

Every crate you order is **a stranger's code** running on your computer.

On August 20, 2026, someone got hold of the account of the author of `arrayref`, a library that hundreds of others were using, and [published a new version](https://blog.rust-lang.org/2026/08/20/supply-chain-attack-on-arrayref/). All it did was add one supplier: it was called `proc-macro1`. It looks harmless, because there's a very famous one called `proc-macro2`. But the fake one, **while it was being compiled**, downloaded a malicious program. You didn't even have to run yours.

It was found and taken down in **86 minutes**. Anyone who had kept their packing slip and didn't update during that time got nothing.

So:

- **Order little.** If it's ten lines, write them yourself.
- **Read the name letter by letter**, because imitations look a lot like the real thing.
- **Keep `Cargo.lock`** with your code.

::::{div}
:class: afondo
### 9 · More kinds of key

Modules can go one inside another, and then there are shades of gray. Here's a store with a bakery inside it:

```rust
mod store {
    pub mod bakery {
        pub fn order(loaves: i32) -> i32 {
            super::jot_down(loaves);
            loaves * 2
        }
    }

    fn jot_down(loaves: i32) {
        println!("{loaves} coming up");
    }

    pub use bakery::order;
}

fn main() {
    println!("{}", store::order(3));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/22-modulos-5.json","config":{"etiqueta":"pub use","idea":"main doesn't know that there's a bakery inside the store. And it doesn't need to.","titulo":"A store with a bakery inside"}}
```

There are two new things:

- **The one inside sees what's outside.** `jot_down` is private to the store, and the bakery uses it with `super::`. The child sees the parent's things; the parent only sees the child's things that have `pub`.
- **`pub use`** puts something on your counter that is made somewhere else. `main` orders at the store, and the store can rearrange its insides as much as it likes.

And between the back room and the counter there's a middle ground, **`pub(crate)`**: your whole program can use it, but not the people who take your crate home.

### 10 · Two versions at once

You order `rand` 0.10. Another library that you also use orders `rand` 0.8, and the two are incompatible. Who wins?

Neither. **Both arrive**, each in its own crate, and they don't get in each other's way. You can even order both of them yourself, if you change the name of one:

```text
[dependencies]
rand = "0.10"
old_rand = { package = "rand", version = "0.8" }
```

The price is that, for the compiler, they're **two different libraries**. A generator from the old one is no good to a function from the new one, even if it has the same name. That's where one of those baffling errors comes from, the kind that more or less says: “I expected a `Die`, and you've given me a `Die`”.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| A module is | A `mod` | A pair of files, `.h` and `.c` | A `.py` file |
| Using it | `use`: shortens the name | `#include`: copies the text | `import`: runs the file |
| What's private | Everything, except `pub` | Whatever has `static` | Whatever starts with `_`, and good faith |
| Ordering libraries | Cargo | Everyone their own way | `pip` |

In C, the counter is a separate file, the `.h`, and you have to write it by hand. In Python, the door to the back room is just **a sign**: `c._x = 2` works perfectly well, but it's frowned upon.
:::

## Connections

- **Math.** You use the Pythagorean theorem without repeating its proof. The **statement** is `pub`, and the **proof** is private. If someone finds a shorter one tomorrow, your exercises are still right. Theorems even have versions: fixing a typo takes you to 1.0.1, and adding a corollary takes you to 1.1.0. And changing the hypotheses is a 2.0.0, because everything that relied on the theorem has to be checked.
- **Eleven lines.** In March 2016, an angry programmer [withdrew his libraries](https://en.wikipedia.org/wiki/Npm_left-pad_incident) from the JavaScript registry. One of them was called `left-pad`, it had **eleven lines** and it was for padding a string with spaces. That day, thousands of projects all over the world could no longer be installed. Most of them didn't even know that they were using it: it was the supplier of a supplier of a supplier.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"python","ruta":"/chapters/modules","texto":"Here import isn't a number in your phone: it's a visit. It runs the whole file, from top to bottom."},
{"libro":"c","ruta":"/chapters/compiling","texto":"Where all this comes from: #include copies the text of one file into another. By brute force."},
{"libro":"go","ruta":"/capitulos/paquetes","texto":"No pub: if the name starts with a capital letter, it's on the counter; if it starts with a lowercase one, it's in the back room."},
{"libro":"haskell","ruta":"/capitulos/modulos","texto":"A module can show the name of a type and keep quiet about how it's made inside."}
]}
```

## What is still missing

The locked door sets you free: you can change the back room whenever you like, and the customers won't notice.

As long as the loaves **keep coming out the same**.

You change the recipe one Tuesday night. It compiles. You try it with three loaves, you get 6 and you go to bed. On Thursday a customer calls: with zero loaves, the program crashes. Do you have to try everything by hand, **every time you touch something**?

## Exercises

1. **Does it compile?** With the piggy bank from section 3, say which lines `main` can write:

   ```text
   (a)  p.coins += 1;
   (b)  let q = PiggyBank { coins: 100 };
   (c)  let n = p.count();
   ```

2. **Counter or back room?** You're writing the module for an ATM. Which of these would you give a `pub`? `withdraw`, `count_the_bills_left`, `check_balance`, `open_the_cash_slot`.

3. **Which one will Cargo bring?** On the shelf there are 1.2.0, 1.2.3, 1.3.0 and 2.0.0, and there's no `Cargo.lock`. Which one arrives if you order: (a) `"1.2.3"`; (b) `"=1.2.3"`; (c) `"2"`?

4. **Which number changes?** Your library is at 1.2.3. What will the next one be if: (a) you fix a bug; (b) you add a function; (c) you rename a `pub` function; (d) you rename a private function?

5. **The shop inside the shop.** This `bakery.rs` looks perfect, and `main.rs` starts with `mod bakery;`. But `bakery::order(3)` gives an E0425: it can't find the function. Why?

   ```text
   mod bakery {
       pub fn order(loaves: i32) -> i32 {
           loaves * 2
       }
   }
   ```

6. **It works on my machine.** You give Luis your project: the `.rs` files and the `Cargo.toml`. It works fine for you. He runs the same code and gets something else. What did you forget to give him?

::::{div}
:class: afondo
7. **Smashing the piggy bank.** Add a function `smash` to the piggy bank that returns all the coins, and make it **impossible** to put another one in after using it. Hint: chapter 6.

8. **A fraction you can trust.** Write a module `fraction` with a type `Fraction` for positive numbers in which it's impossible to have a zero in the denominator, and which is always in lowest terms. Hint: have `new` return an `Option<Fraction>`.
::::

## Answers

1. Only (c). (a) is an E0616: the field is private. (b) is an E0451, and it's more interesting: if you can't touch a field, you can't **build** a piggy bank by hand either. You have to go through `new`.
2. `withdraw` and `check_balance`. The other two belong in the back room: if `open_the_cash_slot` were `pub`, nobody would ever call `withdraw` again.
3. (a) 1.3.0. (b) 1.2.3. (c) 2.0.0.
4. (a) 1.2.4. (b) 1.3.0. (c) 2.0.0: it will stop compiling for your customers. (d) 1.2.4, or none: from the outside, nothing has changed.
5. Because the file **already is** the module. By writing another `mod bakery` inside it, they've put a bakery inside the bakery, and the function is at `bakery::bakery::order`. The first and last lines have to go.
6. **The `Cargo.lock`**. Without a packing slip, Cargo has brought Luis the newest versions there are today, which aren't the ones that reached you.

::::{div}
:class: afondo
7. Have `smash` take the piggy bank: `self`, without the `&`.

   ```text
   pub fn smash(self) -> u32 {
       self.coins
   }
   ```

   After `p.smash()`, the piggy bank is no longer yours, and `p.insert(1)` gives an E0382. There's no piggy bank to put anything into.

8. The fields, without `pub`. The only way to have one is to go through `new`, and `new` is demanding:

   ```text
   mod fraction {
       pub struct Fraction {
           num: u32,
           den: u32,
       }

       impl Fraction {
           pub fn new(num: u32, den: u32) -> Option<Fraction> {
               if den == 0 {
                   return None;
               }
               let d = gcd(num, den);
               Some(Fraction { num: num / d, den: den / d })
           }

           pub fn parts(&self) -> (u32, u32) {
               (self.num, self.den)
           }
       }

       fn gcd(a: u32, b: u32) -> u32 {
           if b == 0 { a } else { gcd(b, a % b) }
       }
   }
   ```

   With 6 and 8 you get $\tfrac{3}{4}$. And `gcd` stays in the back room: that's our business.
::::
