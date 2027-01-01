---
title: "Abstracting without paying"
subtitle: The cookbook and the sheet on the fridge
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

In a good cookbook nothing is repeated. The lasagna recipe says “make a béchamel (page 40)”. Page 40 says “toast the flour (page 12)”. It's a joy to read, and if one day you improve the béchamel, you correct it just once.

But cooking with it is torture. Page 40, page 12, back to page 40… and with your fingers covered in butter.

That's why a good cook **doesn't cook with the book**. The night before, they read it all and write **a sheet**: everything in order, without a single “see page”, with the math already done. They stick it on the fridge. And the next day, in the kitchen, only the sheet exists.

## The question

The previous chapter ended with a suspicion. This book encourages you to use small functions, generics, closures, iterators… How much does it cost to write pretty code? Is this

```text
v.iter().copied().take_while(|n| *n >= 0).sum()
```

slower than a loop written by hand, with its indices, as in C?

## The idea

No. The compiler is that cook. Your program is the book, and at night, **on the ground**, it writes the sheet: it copies each recipe where it's needed, does the math that can be done and crosses out whatever isn't needed.

The processor never sees your functions, or your closures, or your iterators. It only sees the sheet.

> **The book is for you. The sheet is for the processor.**

## Building it

### 1 · Cooking with the book open

```rust
fn double(n: i32) -> i32 {
    n * 2
}

fn main() {
    let x = double(double(5)) + 1;
    println!("{x}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/18-abstraer-1.json","config":{"etiqueta":"not optimized","idea":"Each call is a trip to another page: opening a notepad, doing a calculation and coming back.","titulo":"Two trips to multiply by four"}}
```

That's how Rust has been working all through the book: each call opens its frame. That's because we were always in a hurry when we asked. Plain `rustc` doesn't prepare any sheet: it translates and runs off, which is what suits you while you're trying things out.

For it to take the whole night you have to tell it to: `rustc -O` or, with Cargo, `cargo build --release`.

### 2 · The night before

From here on, the viewers are different. They don't go through the program: they show **the sheet**, the instructions that the processor really runs. You don't need to understand them. The point is to **count them and compare them**, and the gray text says what each one does.

Just one new word: the short names, like `eax` or `rdi`, are **registers**, the few slots that the processor has at hand. A function's data arrives in them, and the result comes out in one.

:::{tip} Predict
The function `pretty` calls `double` twice. When rustc takes its time, how many calls will be left?
:::

```rust
fn double(n: i32) -> i32 {
    n * 2
}

pub fn pretty(n: i32) -> i32 {
    double(double(n)) + 1
}

pub fn by_hand(n: i32) -> i32 {
    4 * n + 1
}
```

```{anywidget} ../widgets/ensamblador.mjs
{"archivo":"datos/ensamblador/18-abstraer-2.json","config":{"etiqueta":"inline","titulo":"Copying the page","idea":"The same function in a hurry and without hurrying. And next to it, the one a perfectionist would write.","antes":"How many times will <code>double</code> be called in each one?","fichas":[{"fn":"pretty","nivel":"0","rotulo":"Pretty, in a hurry"},{"fn":"pretty","nivel":"O","rotulo":"Pretty, without hurrying"},{"fn":"by_hand","nivel":"O","rotulo":"By hand"}],"despues":"In a hurry, two calls (<code>call</code>). Without hurrying, none","notas":[["Sets aside room on the stack: the frame starts","First trip to <code>double</code>","The result of the first trip is the data for the second","Second trip to <code>double</code>","Adds the 1","Stores it in the frame","Makes a note of whether the addition has overflowed","If it has overflowed, off to the panic: number 12","Gets the result back","Puts the frame away","Returns to whoever called it","It only gets here if there was an overflow: it prepares the message","And the panic"],["Everything in a single calculation: <code>eax = 4 · n + 1</code>. The data arrives in <code>rdi</code> and the result comes out in <code>eax</code>","Returns to whoever called it"]]}}
```

None. The compiler has copied `double` where it was needed, has seen that the double of the double is four times the number and has left it as **a single calculation**. Copying a function instead of calling it is known as **inlining** it.

`pretty` and `by_hand` have ended up so alike that rustc doesn't keep two sheets: it keeps one, with two names.

### 3 · A loop against a chain

Now, the real fight. The points in a list have to be added up until the first negative number. In one corner, a loop like the ones in C. In the other, three methods and a closure.

:::{tip} Predict
How many **extra** instructions will the pretty one have on each pass?
:::

```rust
pub fn by_hand(v: &[i32]) -> i32 {
    let mut total = 0;
    let mut i = 0;
    while i < v.len() {
        if v[i] < 0 {
            break;
        }
        total += v[i];
        i += 1;
    }
    total
}

pub fn pretty(v: &[i32]) -> i32 {
    v.iter()
        .copied()
        .take_while(|n| *n >= 0)
        .sum()
}
```

```{anywidget} ../widgets/ensamblador.mjs
{"archivo":"datos/ensamblador/18-abstraer-3.json","config":{"etiqueta":"iterators","titulo":"The fight","idea":"The list arrives in two registers: rdi, where it starts, and rsi, how many numbers it has.","antes":"Which one will have more instructions? And how many more?","fichas":[{"fn":"by_hand","rotulo":"By hand, as in C"},{"fn":"pretty","rotulo":"Pretty"}],"despues":"The gold bar is the loop: eight instructions per pass by hand, seven in the pretty one. <b>The pretty one wins</b>","notas":[["Checks whether the list is empty","If it is, jumps to the end: number 14","The total (<code>edx</code>) starts at 0","The index (<code>rcx</code>) starts at 0. It's the <code>i</code>","<b>The pass starts here.</b> Reads <code>v[i]</code>. Each number takes up 4 bytes, and that's why it multiplies by 4","Checks what the number is like","If it's negative, that's the end: off to 16","Adds the total to it","<code>i += 1</code>","Stores the total in its place","Compares the index with the number of elements","If there are some left, another pass: off to 5","Returns, with the total in <code>eax</code>","The list was empty: the total is 0","Returns","It left because of a negative number: puts the total where it has to come out","Returns"],["Checks whether the list is empty","If it is, jumps to the end: number 14","Multiplies <code>rsi</code> by 4. It no longer counts numbers, but bytes","The total (<code>eax</code>) starts at 0","The position (<code>rcx</code>) starts at 0","<b>The pass starts here.</b> Reads a number from the list","Checks what it's like: this is the closure, <code>|n| *n &gt;= 0</code>, or what's left of it","If it's negative, that's the end: this is the <code>take_while</code>","Adds it to the total: this is the <code>sum</code>","Moves forward 4 bytes, to the next number: this is the <code>iter</code>","Compares the position with the end","If there are numbers left, another pass: off to 6","Returns, with the total in <code>eax</code>","The list was empty: the total is 0","Returns"]]}}
```

None: it has **one fewer**. Try to find the closure, the `take_while` or the iterator. They aren't there. It was a call inside another, inside another, and they have all been copied in place until they formed a loop, the same one you would write with a `for`.

And why did it win? Because the pretty one **says what it wants**, to go through the list, and the cook chooses how. The one written by hand spells out every step, with an index that has to be carried along.

One thing, though: winning by an instruction doesn't mean getting there first. In chapter 25 we'll time them, and you'll see.

This is called **zero-cost abstraction**. It doesn't mean that everything is free: it means that, by hand, you wouldn't do it any better.

### 4 · Math that gets done at night

If the recipe already has all the data, there is nothing to cook tomorrow.

:::{tip} Predict
The function `hundred` adds the numbers from 1 to 100. How many passes will the loop make? And the one in `up_to`, which adds the numbers smaller than `n`?
:::

```rust
pub fn hundred() -> u32 {
    (1..=100).sum()
}

pub fn up_to(n: u32) -> u32 {
    (0..n).sum()
}
```

```{anywidget} ../widgets/ensamblador.mjs
{"archivo":"datos/ensamblador/18-abstraer-4.json","config":{"etiqueta":"constants","titulo":"A sum without adding","idea":"The one on the left has everything it needs to be done today. The one on the right is missing a piece of data, n, which won't arrive until tomorrow.","antes":"Where will there be a loop?","fichas":[{"fn":"hundred","rotulo":"From 1 to 100"},{"fn":"up_to","rotulo":"The ones smaller than n"}],"despues":"Neither of them has a gold bar: <b>there is no loop</b>","notas":[["The result, already written on the sheet. The sum was done on the ground","Returns"],["Checks whether <code>n</code> is 0","If it is, there is nothing to add: off to 10","<code>eax = n − 1</code>","<code>ecx = n − 2</code>","<code>rcx = (n − 1) · (n − 2)</code>","Divides it by 2, shifting the bits one place","Adds <code>n</code> to it","Subtracts 1 from it. In all, <code>(n − 1)(n − 2)/2 + n − 1</code>, which is the same as <code>n(n − 1)/2</code>","Returns","It only gets here if <code>n</code> was 0: the result is 0","Returns"]]}}
```

None. The sum in `hundred` is already done: 5050. And the one in `up_to` can't be, because `n` is missing; but it doesn't loop either. Follow it instruction by instruction: it multiplies two numbers, divides by two and adds. **It's a formula.**

The story goes that, as a boy, Gauss amazed his teacher by adding from 1 to 100 at a glance: instead of going one by one, he paired up the numbers and multiplied. Your compiler does the same, and without your asking.

### 5 · One sheet per dish

What about a generic? In the book there is just one recipe, “*whatever you like* pie”. But the sheet can't say “whatever you like”.

```rust
fn larger<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

pub fn integers(a: i32, b: i32) -> i32 {
    larger(a, b)
}

pub fn decimals(a: f64, b: f64) -> f64 {
    larger(a, b)
}
```

```{anywidget} ../widgets/ensamblador.mjs
{"archivo":"datos/ensamblador/18-abstraer-5.json","config":{"etiqueta":"generics","titulo":"The same recipe, two sheets","idea":"They both call the same function, larger. Will they look alike?","antes":"Will they have the same instructions?","fichas":[{"fn":"integers","rotulo":"With i32"},{"fn":"decimals","rotulo":"With f64"}],"despues":"They look nothing alike. Each one is the best for its type","notas":[["Copies <code>b</code> into the output register, just in case","Compares <code>a</code> with <code>b</code>","If <code>a</code> is larger, copies it over the top","Returns"],["The larger of the two, in one go. Decimals have their own registers, the <code>xmm</code> ones","Returns"]]}}
```

The cook writes **one sheet for each type** you use. It's the monomorphization from chapter 14. And there is more to gain than not calling anyone: each sheet makes the most of what it has. The processor has an instruction that directly gives the larger of two decimals, and there it is, `maxsd`.

### 6 · What you don't know until dinner

With `&dyn Shape`, the recipe says “whatever sauce the customer asks for”. None can be copied tonight, because **nobody knows which**.

```rust
pub trait Shape {
    fn area(&self) -> f64;
}

pub struct Square(f64);

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

pub fn known(f: &Square) -> f64 {
    f.area()
}

pub fn whichever(f: &dyn Shape) -> f64 {
    f.area()
}
```

```{anywidget} ../widgets/ensamblador.mjs
{"archivo":"datos/ensamblador/18-abstraer-6.json","config":{"etiqueta":"dyn","titulo":"Whatever sauce the customer asks for","idea":"One knows that it's a square. The other only knows that it's a shape.","antes":"Careful with this one: which will have fewer instructions?","fichas":[{"fn":"known","rotulo":"A square"},{"fn":"whichever","rotulo":"Whatever shape it is"}],"despues":"The <code>dyn</code> one has fewer, yes. But it doesn't do the math: <b>it goes off to another page</b>","notas":[["Reads the side of the square. It's the body of <code>area</code>, copied here","Multiplies it by itself","Returns, with the area in <code>xmm0</code>"],["Looks up the address of <code>area</code> in the trait's table (chapter 14) and goes there. Who knows which function that is"]]}}
```

Three against one, and even so the one with one loses: that `jmp` is “go and look at the page”. Here you do pay. It's very little, a jump. But what matters comes after it: what can't be copied **can't be simplified either**.

### 7 · The last guard

Something else you don't know until tomorrow: whether the index fits in the list.

```rust
pub fn brackets(v: &[i32], i: usize) -> i32 {
    v[i]
}

pub fn with_get(v: &[i32], i: usize) -> Option<&i32> {
    v.get(i)
}
```

```{anywidget} ../widgets/ensamblador.mjs
{"archivo":"datos/ensamblador/18-abstraer-7.json","config":{"etiqueta":"indices","titulo":"Does it fit or not?","idea":"rdi, where the list starts; rsi, how many numbers it has; rdx, the index.","antes":"How much will it cost to check the index?","fichas":[{"fn":"brackets","rotulo":"With square brackets"},{"fn":"with_get","rotulo":"With get"}],"despues":"Checking the index takes two instructions: comparing and jumping. The rest of <code>brackets</code>, from 5 on, is the panic, and it only runs if you go past the end","notas":[["Compares the index with the number of elements","If it doesn't fit, off to the panic: number 5","It fits: reads the number","Returns","It only gets here if it doesn't fit. Prepares the message","Finds which line of the program it happened on","Passes the panic the index…","…and the line. The number of elements was already in <code>rsi</code>","And the panic"],["To start with, a 0: the <code>None</code>","Compares the index with the number of elements","Calculates the address of the element, without reading it: the <code>Some</code>","If the index fits, swaps the 0 for the address. It doesn't even need to jump","Returns"]]}}
```

It's the price of never reading memory that isn't yours. And often you don't even pay it. In the fight in section 3 there was a `v[i]` and not a trace of the check is left: with `while i < v.len()` above it, the cook saw that it always fits.

Look at `with_get` too. Where is the `Option`? Its `None` is **address 0**, which no reference can have. An `Option<&i32>` weighs and costs the same as a plain address.

### 8 · The check, please

| What you write | What you pay in the air |
|---|---|
| Borrows and lifetimes | Nothing: they never leave the ground |
| Small functions, methods, closures | Nothing |
| Generics, `impl Trait` | Nothing |
| Chains of iterators | Nothing, and sometimes you win |
| `Option<&T>`, `Option<Box<T>>` | Nothing |
| `v[i]` | A comparison, if it isn't clear that the index fits |
| `&dyn Trait` | A jump, and not being able to copy it |
| `Rc`, `RefCell` | Keeping a counter |
| `Box`, `Vec`, `String`, `clone`, `collect` | **A trip to the storage units** |

Only the last row is expensive. If one day a program is slow, don't suspect the functions: look for the `clone`s and the `collect`s you don't need.

And who pays for what comes for free? **The night.** With `-O` it takes longer to compile, and each sheet takes up room: if you use `larger` with five types, there are five in the program. You compile once and run many times, so it usually pays off.

:::{note} Before making it ugly
Write the pretty program. Compile it with `--release`. If it's still slow, **measure** before touching anything: we'll do that in chapter 25. None of this is promised by the language: it's the work of a very good cook.
:::

::::{div}
:class: afondo
### 9 · The sheet that C can't write

For sorting, C has `qsort`. It works for anything, and that's why you have to give it a function that compares:

```text
qsort(v, n, sizeof(int), compare);
```

But `qsort` is in the library, cooked years ago. When it was cooked, nobody knew what you were going to compare. So it calls the function **on every comparison**: if you sort a million numbers, about twenty million trips.

```text
v.sort_by(|a, b| a.cmp(b));
```

In Rust, `sort_by` is a generic, and your closure has a type of its own, different from all the others. A sheet is written **just for it**, with the comparison copied inside. Rust's library doesn't arrive already cooked: it arrives with the recipes.

### 10 · Eight at a time

This function adds up a whole list:

```text
pub fn sum(v: &[i32]) -> i32 {
    v.iter().sum()
}
```

Its sheet doesn't have a loop that adds them one by one. Processors have wide registers, in which four numbers fit, and an instruction, `paddd`, that adds all four at once. The cook uses two of them, so each pass deals with **eight numbers**.

With a loop written by hand they do the same. With one that may stop halfway, like the one in section 3, they don't dare.

### 11 · The motto

The idea comes from Bjarne Stroustrup, the creator of C++, who sums it up in two commandments. The first: you don't pay for what you don't use. The second: what you do use, you couldn't have done any better by hand. The [official Rust book](https://doc.rust-lang.org/book/ch13-04-performance.html) adopts them.

That's why Rust has no garbage collector, no interpreter, nothing that is running while your program flies. It isn't that they're bad: it's that those who don't need them would be paying for them too.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust, with `-O` | C, with `-O2` | Python |
|---|---|---|---|
| A small function | It's copied and disappears | The same | It's always called |
| Adding from 1 to 100 | Already done: 5050 | Already done: 5050 | It's added up every time |
| `map`, `filter`, `sum`… | A single loop | It doesn't have them: you write the loop | Each step really gets done |
| Sorting by your own rule | A sheet for you | One call per comparison | One call per element |
| When is the sheet prepared? | At compile time | At compile time | There is hardly any night |

Checked with Rust 1.100, GCC 13 and Python 3.13.
:::

## Connections

- **Math.** Simplifying an expression is making the sheet: $2(2x)+1$ and $4x+1$ are **the same function** written in two ways, and nobody would calculate with the first one. The compiler looks, among all the ways of writing your function, for the cheapest. To do that it has to be sure that they're the same: every trick it uses is, deep down, a theorem.
- **Architecture.** A stone arch is built on top of a wooden frame, the **centering**. Without it there is no way to put the arch up. When the last stone is in place, the frame is taken away, and the arch doesn't weigh one gram more for having had it. Closures and iterators are centering.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/chapters/optimizer","texto":"The rule that gives the cook permission: it can change everything, as long as the dish comes out the same."},
{"libro":"julia","ruta":"/chapters/performance","texto":"Another of the good cooks. But this one writes the sheet when the customer is already sitting down."},
{"libro":"cpp","ruta":"/chapters/performance","texto":"Where the idea was born. And the first one to write a sheet for each type."},
{"libro":"haskell","ruta":"/chapters/measuring","texto":"Here everything is small functions. Without a good sheet, nobody could cook."}
]}
```

## What is still missing

The cook can't do any better: a perfect sheet, not one step too many. And yet, look at the kitchen. There are eight burners, and only **one** is being used.

Your computer has several processors, and every program in this book has kept just one of them busy. We could hire more cooks. But as soon as two of them put their hands in the same pot, the question that started it all is back: **whose is it**?

Can eight people cook at once without anyone getting burned?

## Exercises

1. **Do you pay or not?** Which of these lines cost something when the program runs, compiled with `-O`?

   ```text
   (a)  let r = &name;
   (b)  let t = name.clone();
   (c)  let m = larger(a, b);
   (d)  let u: Vec<i32> = v.iter().map(|n| n + 1).collect();
   (e)  for n in v.iter().skip(1) { … }
   (f)  let f: &dyn Shape = &c;  f.area();
   ```

2. **Play the cook.** Without a computer, what sheet would you leave for this function?

   ```text
   pub fn f() -> i32 {
       let v = [1, 2, 3];
       v.iter().map(|n| n * n).sum()
   }
   ```

3. **How many sheets?** How many copies of `show` will there be in this program?

   ```text
   fn show<T: std::fmt::Display>(x: T) {
       println!("{x}");
   }

   fn main() {
       show(3);
       show(4);
       show(2.5);
       show("hello");
       show(String::from("hello"));
   }
   ```

4. **Make it pretty.** Write this function with a chain. Will it be slower?

   ```text
   pub fn even(v: &[i32]) -> usize {
       let mut how_many = 0;
       for n in v {
           if n % 2 == 0 {
               how_many += 1;
           }
       }
       how_many
   }
   ```

5. **The trip you don't need.** This function is pretty, but it pays for something it shouldn't. What is it? Get rid of it.

   ```text
   pub fn total(v: &[i32]) -> i32 {
       let doubles: Vec<i32> = v.iter().map(|n| n * 2).collect();
       doubles.iter().sum()
   }
   ```

6. **Follow the sheet.** With `n = 5`, write down what is in each register after each instruction of `up_to`, the one in section 4. Do you get what you should?

::::{div}
:class: afondo
7. **No copying.** Write `#[inline(never)]` above `double`, in the program from section 2, and look at the sheet with

   ```text
   rustc --edition 2024 --crate-type lib -O --emit asm program.rs
   ```

   The result is left in `program.s`. What has changed? Hint: to find `pretty`, put `#[unsafe(no_mangle)]` above it.

8. **The loop that comes back.** The function `up_to` has no loop. But if you compile it with `-O -C overflow-checks=on`, **it has one again**. Why isn't the formula good enough anymore? Hint: section 9 of chapter 3.
::::

## Answers

1. (b) and (d) cost something, since they go to the heap, and (f) a little, because of the jump, if the compiler can't work out which shape it is. Here, with the `c` in sight on the same line, it does work it out. The others cost nothing.
2. `1 + 4 + 9`, that is, `mov eax, 14` and `ret`. It's exactly the one rustc makes.
3. Four: one for `i32`, which works for both the 3 and the 4; one for `f64`; one for `&str`, and another for `String`.
4. Like this. And it's no slower: the sheet even comes out a bit shorter than the one for the loop, 42 instructions against 47.

   ```text
   pub fn even(v: &[i32]) -> usize {
       v.iter().filter(|n| *n % 2 == 0).count()
   }
   ```

5. The `collect`: it asks for a storage unit, fills it, goes through it and gives it back, all for nothing. Just don't stop halfway:

   ```text
   pub fn total(v: &[i32]) -> i32 {
       v.iter().map(|n| n * 2).sum()
   }
   ```

6. A 5 comes in, in `edi`. It isn't 0, so it doesn't jump. After that: `eax = 4`; `ecx = 3`; `rcx = 3 · 4 = 12`; `rcx = 12 / 2 = 6`; `eax = 5 + 6 = 11`; `eax = 10`. And, indeed, 0 + 1 + 2 + 3 + 4 = 10.

::::{div}
:class: afondo
7. The two calls are back: `pretty` goes from 2 instructions to 7. And it isn't just the trip. Since it no longer sees what `double` does, the compiler can't merge the two calculations into one either.
8. Because now there has to be a panic if any addition **along the way** overflows, and the formula doesn't go along the way: it goes straight to the end. The loop comes back to keep watch. And the most curious part is that, when it ends without a panic, it gets the result from the formula.
::::
