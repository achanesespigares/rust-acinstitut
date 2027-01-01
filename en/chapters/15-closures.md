---
title: "Closures and iterators"
subtitle: Giving a rule the way you'd give a number
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

At a fair there is a guard at the entrance to each ride. They all do the same thing: they look at whoever arrives and say “go in” or “you can't go in”.

What changes is **the rule**. On the Ferris wheel, those who are at least as tall as a mark painted on the wall. On the little train, children under six. On the bumper cars, those who bring a token. You don't need a special guard for each place: you hire the usual one and **give them the rule**.

## The question

The previous chapter left three functions that differ in just one line. This is the first one:

```text
fn passing(grades: &[i32]) -> Vec<i32> {
    let mut good = Vec::new();
    for n in grades {
        if *n >= 5 {          // ← in the other two: *n > 8, *n % 2 == 0
            good.push(*n);
        }
    }
    good
}
```

Can you write just one function and **give it the condition**, the way you'd give it a number?

## The idea

Yes. A function is a value too: it can be stored in a variable and handed to another function.

And so that you don't have to write a whole function each time, there is a short form, the **closure**: a function without a name.

```text
|n| n >= 5
```

Between the bars goes what it's given; after them, what it answers. It's read “given `n`, say whether it's 5 or more”. It's the guard's rule.

## Building it

### 1 · Handing over a function

:::{tip} Predict
Look at line 17: `passes` has no parentheses. Is `passes` called on that line?
:::

```rust
fn filter(grades: &[i32], accepts: fn(i32) -> bool) -> Vec<i32> {
    let mut good = Vec::new();
    for n in grades {
        if accepts(*n) {
            good.push(*n);
        }
    }
    good
}

fn passes(n: i32) -> bool {
    n >= 5
}

fn main() {
    let grades = [7, 3];
    let good = filter(&grades, passes);
    println!("{good:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/15-closures-1.json","config":{"etiqueta":"fn(i32) -> bool","idea":"filter receives a function in the variable accepts, and calls it when it needs it.","titulo":"The guard and the rule"}}
```

No. Without parentheses, `passes` is **the function itself**, the rule written on a piece of paper. The one that calls it is `filter`, once for each grade.

The type of `accepts` is `fn(i32) -> bool`: any function that receives an `i32` and answers yes or no. That's why `filter` also works for the high ones and for the even ones.

### 2 · The mark on the wall

With a closure, the rule is written where it's needed. And it can do something that an ordinary function can't: **use what's around it**.

```rust
fn main() {
    let cutoff = 5;
    let passes = |n| n >= cutoff;
    let a = passes(7);
    let b = passes(3);
    println!("{a} {b}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/15-closures-2.json","config":{"etiqueta":"closure","idea":"The closure is given n. But nobody gives it cutoff: it took it from main.","titulo":"A rule that looks at the mark on the wall"}}
```

Line 3 doesn't compare anything. It only writes down the rule.

The rule says “at least up to that mark”, and the mark, `cutoff`, doesn't come with `n`: it's on the wall. We say that the closure **captures** `cutoff`. Notice that `passes` has a borrow inside: it knows **where** the mark is.

### 3 · All together

```rust
fn filter(grades: &[i32], accepts: impl Fn(i32) -> bool) -> Vec<i32> {
    let mut good = Vec::new();
    for n in grades {
        if accepts(*n) {
            good.push(*n);
        }
    }
    good
}

fn main() {
    let grades = [7, 3];
    let cutoff = 5;
    let good = filter(&grades, |n| n >= cutoff);
    println!("{good:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/15-closures-3.json","config":{"etiqueta":"impl Fn","idea":"The rule is written in the call itself. Watch how the program goes back to it for each grade.","titulo":"Just one function for every rule"}}
```

The type of `accepts` has changed to `impl Fn(i32) -> bool`. `Fn` is a **trait**, a license like the ones in chapter 14: “it can be called like a function”. It's needed because a closure, with what it captures, is no longer a simple function.

The three from the beginning are now one:

```text
filter(&grades, |n| n >= 5)
filter(&grades, |n| n > 8)
filter(&grades, |n| n % 2 == 0)
```

### 4 · Don't touch the mark

:::{tip} Predict
The rule says “at least up to the mark”. On line 4, someone repaints the mark higher up. What will happen?
:::

```rust
fn main() {
    let mut cutoff = 5;
    let passes = |n| n >= cutoff;
    cutoff = 6;
    println!("{cutoff}");
    println!("{}", passes(5));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/15-closures-4.json","config":{"etiqueta":"E0506","idea":"The closure has borrowed the mark. As long as it's going to be used, nobody changes it.","titulo":"No repainting the wall"}}
```

It's the rule from chapter 7: what is borrowed for looking doesn't change. Capturing is **borrowing**, even though you can't see any `&`.

If you really want another mark, write another rule after changing it.

### 5 · Visiting, building or moving

A closure takes what's around it in three ways. They're the usual ones: looking, changing and taking. The compiler chooses the gentlest one that will do.

To **change** something, you have to declare the closure with `mut`:

```rust
fn main() {
    let mut total = 0;
    let mut sum = |n| total += n;
    sum(7);
    sum(3);
    println!("{total}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/15-closures-5.json","config":{"etiqueta":"FnMut","idea":"The guard keeps count on a whiteboard that is outside.","titulo":"A rule that takes notes"}}
```

And if the rule has to go far away, where the wall can't be seen, it takes the mark with it. You ask for that with **`move`**:

```rust
fn main() {
    let name = String::from("Ana");
    let greet = move || println!("Hello, {name}");
    greet();
    greet();
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/15-closures-6.json","config":{"etiqueta":"move","idea":"The string no longer belongs to main: the closure has taken it. Look at who owns the block.","titulo":"It takes what it needs"}}
```

The empty bars, `||`, are a closure that isn't given anything. It will be used a lot in chapter 19: a thread goes off on its own and has to take its things with it.

Depending on what it does with what it has captured, a closure has one license or another:

| License | What it does with what's outside | How many times can it be called? |
|---|---|---|
| `Fn` | Looks at it | As many as you like |
| `FnMut` | Changes it | As many as you like, if nobody else is looking at it |
| `FnOnce` | Uses it up: hands it to someone else | Once |

### 6 · The queue

The other half of the chapter is the people who are waiting. An **iterator** is a queue, a line of people waiting, and there is only one thing you can do with a queue: call out “**next!**”.

```rust
fn main() {
    let grades = [7, 3];
    let mut queue = grades.iter();
    let a = queue.next();
    let b = queue.next();
    let c = queue.next();
    println!("{a:?} {b:?} {c:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/15-closures-7.json","config":{"etiqueta":"next","idea":"Each time you ask, the queue hands over one. What about when there's nobody left?","titulo":"Next!"}}
```

`next` returns an `Option`, the package from chapter 12: `Some` with the next one, or `None` if there is nobody left.

And now we can say what a `for` is: **calling `next` until you get `None`**. With a `for` you can go through anything that has the `Iterator` license, that is, anything that knows how to call out `next`.

The three loops in chapter 13 are three different queues:

| The loop | It's the same as | The queue hands over |
|---|---|---|
| `for n in &grades` | `for n in grades.iter()` | borrows for looking |
| `for n in &mut grades` | `for n in grades.iter_mut()` | borrows for changing |
| `for n in grades` | `for n in grades.into_iter()` | the data itself |

### 7 · Guards along the queue

Posts are set up along the queue, and each one is given a rule:

- **`map`** swaps each one for something else, like someone stamping a pass.
- **`filter`** decides who goes on, like the guard.
- **`collect`** is at the end: it gathers them all in a `Vec`.

This teacher raises everyone's grade by one point and keeps the passing ones:

:::{tip} Predict
The point is added on line 4. When: as the program goes past it, or later?
:::

```rust
fn main() {
    let grades = [7, 2, 4];
    let queue = grades.iter();
    let raised = queue.map(|n| n + 1);
    let good = raised.filter(|n| *n >= 5);
    println!("Nothing yet");
    let list: Vec<i32> = good.collect();
    println!("{list:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/15-closures-8.json","config":{"etiqueta":"map · filter · collect","idea":"The posts are set up on lines 4 and 5. Watch when they start working.","titulo":"Nobody moves until they're called"}}
```

Later, when the program gets to line 7. Lines 4 and 5 only **set up the posts**; nobody goes through. The one who calls is `collect`, and then things happen: it asks for one, which goes along the whole queue, and then it asks for another. We say that iterators are **lazy**.

That has two advantages. No list is stored in between, and if in the end only three are needed, no work is done for the rest.

In practice you don't give each post a name. They are chained together, one per line:

```text
let list: Vec<i32> = grades
    .iter()
    .map(|n| n + 1)
    .filter(|n| *n >= 5)
    .collect();
```

And it's read from top to bottom, like a recipe: take the grades, add one, keep the ones that are five or more and put them together.

:::{note} Why `*n` in `filter`?
`filter` only **shows** each piece of data to the rule, on loan, because if it passes it has to stay in the queue. `map` hands it over.
:::

If you forget the end, the compiler warns you that you haven't done anything: `unused Map that must be used`.

### 8 · At the end of the queue

`collect` isn't the only way to call. With `let grades = [7, 2, 4];`:

| At the end | What it does | It gives |
|---|---|---|
| `grades.iter().sum::<i32>()` | Adds | `13` |
| `grades.iter().count()` | Counts | `3` |
| `grades.iter().max()` | The largest; an `Option`, in case there's nobody | `Some(7)` |
| `grades.iter().any(\|n\| *n < 5)` | Do any of them meet the condition? | `true` |
| `grades.iter().all(\|n\| *n < 5)` | Do all of them? | `false` |
| `grades.iter().position(\|n\| *n == 4)` | Where is it? | `Some(2)` |

And there are more posts for the middle:

| In the middle | What it does | The queue hands over |
|---|---|---|
| `.enumerate()` | Hands out numbers | `(0, 7)`, `(1, 2)`, `(2, 4)` |
| `.zip(other)` | Joins two queues, like a zipper | Pairs |
| `.rev()` | Backward | `4`, `2`, `7` |
| `.take(2)` | Only the first ones | `7`, `2` |

### 9 · Closures everywhere

Many functions you already know accept a rule. An `Option`, for example, can be used **without opening the package**:

```text
let double = Some(4).map(|n| n * 2);       // Some(8)
let nothing: Option<i32> = None;
let double = nothing.map(|n| n * 2);          // None: there was nothing to double
```

`map` opens it, applies the rule and closes it again; if it was empty, it leaves it as it is. When the rule itself can fail, you use `and_then`.

And for sorting, the rule says **what to sort by**:

```text
let mut names = ["Marta", "Ana", "Enric"];
names.sort_by_key(|n| n.len());         // ["Ana", "Marta", "Enric"]
```

::::{div}
:class: afondo
### 10 · A closure from the inside

What is a closure in memory? A **`struct`** with what it captures. No more and no less.

```rust
fn adder(amount: i32) -> impl Fn(i32) -> i32 {
    move |n| n + amount
}

fn main() {
    let plus_two = adder(2);
    let plus_ten = adder(10);
    let a = plus_two(1);
    let b = plus_ten(1);
    println!("{a} {b}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/15-closures-9.json","config":{"etiqueta":"impl Fn","idea":"A function that makes functions. Each one remembers its number.","titulo":"The adder factory"}}
```

`plus_two` and `plus_ten` take up 4 bytes each: the `i32` they've taken with them. The code is the same for both, and it isn't inside. A closure that captures nothing takes up **0 bytes**.

The `move` is mandatory. Without it, the closure would have borrowed `amount`, which disappears when `adder` ends (E0373).

### 11 · A made-up queue

For something of your own to work with a `for`, all you have to do is give it the `Iterator` license, which asks for just one thing: knowing how to call out `next`.

```rust
struct Countdown {
    n: u32,
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.n == 0 {
            None
        } else {
            self.n -= 1;
            Some(self.n + 1)
        }
    }
}

fn main() {
    let mut countdown = Countdown { n: 2 };
    let a = countdown.next();
    let b = countdown.next();
    let c = countdown.next();
    println!("{a:?} {b:?} {c:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/15-closures-10.json","config":{"etiqueta":"impl Iterator","idea":"A queue with nobody stored in it: each piece of data is calculated when it's asked for.","titulo":"The countdown"}}
```

`type Item` says what the queue hands over. And in return for writing `next` you get everything else for free: `Countdown { n: 5 }.map(…)`, `.filter(…)`, `.sum()`. These are the methods that come ready-made with the trait.

Since the data isn't stored anywhere, the queue can be **infinite**. `(1..)` is all the numbers from 1 on, and `(1..).take(3)` is perfectly reasonable.

### 12 · The mother of them all

`sum`, `count`, `max`, `any` and `all` are special cases of **`fold`**: you start with a value and keep combining it with each one.

```text
grades.iter().fold(0, |total, n| total + n)     // the sum
grades.iter().fold(0, |total, _| total + 1)     // the count
```

And the price of all this, compared with a `for` written by hand, is **nothing**: the compiler takes the posts apart and melts them down into a single loop. We'll check it in chapter 18.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| A function without a name | `\|n\| n >= cutoff` | There isn't one | `lambda n: n >= cutoff` |
| Handing over a function | `impl Fn(i32) -> bool` | A function pointer, with nothing captured | Any function |
| Changing `cutoff` after capturing it | Doesn't compile | — | The rule changes without telling you |
| Filtering and transforming | `.map(…).filter(…).collect()` | A `for` with an `if` | `[n + 1 for n in grades if n + 1 >= 5]` |
| “Next!”, and there are none left | `None` | Whatever you decide | The `StopIteration` exception |

Checked with Rust 1.100, GCC 13 and Python 3.13.
:::

## Connections

- **Math.** $\{\,n + 1 \mid n \in A\,\}$ is a `map`, and $\{\,n \in A \mid n \ge 5\,\}$ is a `filter`. The sum $\sum_{n \in A} n^2$ is `.map(|n| n * n).sum()`: the letter that goes under the $\Sigma$ is the one that goes between the bars.
- **Functions of functions.** The derivative receives a function and returns another, just as `adder` receives a number and returns a function. In math, that's called an operator.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"python","ruta":"/chapters/functions-as-values","texto":"There, functions are stored in variables too. Compare: what happens if you change what a `lambda` has captured?"},
{"libro":"python","ruta":"/chapters/comprehensions","texto":"A `map` and a `filter` written the way sets are written in math."},
{"libro":"c","ruta":"/chapters/qsort","texto":"There too, one function is handed to another. But without taking anything from around it."},
{"libro":"r","ruta":"/chapters/functional-programming","texto":"The R book devotes a whole chapter to functions that receive functions."},
{"libro":"haskell","ruta":"/chapters/laziness","texto":"The lazy language par excellence: there nobody works until they're called, anywhere."}
]}
```

## What is still missing

With the rules written separately, it's tempting to store them in a list:

```text
let rules = vec![|n: i32| n >= 5, |n: i32| n % 2 == 0];
let things = vec![|n: i32| n >= cutoff, |n: i32| n % step == 0];
```

The first line compiles: since they don't capture anything, they can be treated as simple functions. The second one doesn't (E0308). Each closure that captures is of **a different type**, even if they do the same thing, and each one can have its own size. In a `Vec`, all the slots are the same size.

We've hit the same wall as in chapter 11, when the list contained itself and there was no way of knowing how much it took up. Where do you store **something when you don't know how big it is**?

## Exercises

1. **Write the rule.** With a closure: (a) one that says whether a number is a multiple of 3; (b) one that gives the square of a number; (c) one that, given two numbers, gives the larger.

2. **What does it print?**

   ```text
   let v = [1, 2, 3, 4];
   let x: Vec<i32> = v.iter().map(|n| n * n).filter(|n| *n > 3).collect();
   println!("{x:?}");
   ```

3. **No loops.** With `let prices = [12, 30, 8, 25];`, calculate each thing in one line: (a) what they add up to; (b) how many are over 10; (c) the sum of the ones over 10; (d) a list with all of them doubled.

4. **Does it compile?**

   ```text
   (a)  let x = 3;  let f = |n| n + x;  println!("{} {}", f(1), x);
   (b)  let f = |n| n + 1;  println!("{} {}", f(1), f(2.5));
   (c)  let s = String::from("a");  let f = move || s.len();  println!("{} {s}", f());
   (d)  let mut c = 0;  let f = || c += 1;  f();
   ```

5. **How many times?** How many times is each closure called?

   ```text
   let v = [5, 1, 8, 2, 9];
   let x: Vec<i32> = v.iter().map(|n| n + 1).filter(|n| *n > 5).take(2).collect();
   ```

6. **Pairs.** With `let names = ["Ana", "Luis"];` and `let grades = [9, 6];`, print `Ana: 9` and `Luis: 6` with a single `for` and `zip`.

::::{div}
:class: afondo
7. **Fibonacci.** Write an infinite iterator, `struct Fib { a: u64, b: u64 }`, that hands over 1, 1, 2, 3, 5, 8… Then, in one line, add up the even ones that don't go over four million. Hint: `take_while`.

8. **Composing.** Write `compose(f, g)`, which receives two functions from `f64` to `f64` and returns $g \circ f$. What is `compose(f, g)(3.0)` if $f(x) = x + 1$ and $g(x) = x^2$? What about `compose(g, f)(3.0)`?
::::

## Answers

1. (a) `|n| n % 3 == 0`. (b) `|n| n * n`. (c) `|a, b| if a > b { a } else { b }`.
2. `[4, 9, 16]`. The squares are 1, 4, 9 and 16, and the ones greater than 3 get through.
3. (a) `prices.iter().sum::<i32>()`, 75. (b) `prices.iter().filter(|p| **p > 10).count()`, 3. (c) `prices.iter().filter(|p| **p > 10).sum::<i32>()`, 67. (d) `prices.iter().map(|p| p * 2).collect::<Vec<i32>>()`, `[24, 60, 16, 50]`.

   There are two asterisks here because `iter` already hands over borrows, and `filter` lends them again.
4. (a) Yes: it prints `4 3`. The closure only looks at `x`. (b) No (E0308): even though it isn't written, `n` has **one** type, the one used in the first call. (c) No (E0382): the closure has taken `s`. (d) No (E0596): the closure changes `c`, so it has to be declared with `let mut f`.
5. The `map` closure is called 3 times, and the `filter` one is called 3 times too. The 5 (which gives 6) and the 8 (which gives 9) get through; between the two comes the 1, which doesn't. Two is already enough, and nobody calls the 2 or the 9.
6. The zipper:

   ```text
   for (name, grade) in names.iter().zip(grades) {
       println!("{name}: {grade}");
   }
   ```

::::{div}
:class: afondo
7. The sum is 4613732:

   ```text
   struct Fib {
       a: u64,
       b: u64,
   }

   impl Iterator for Fib {
       type Item = u64;

       fn next(&mut self) -> Option<u64> {
           let current = self.a;
           self.a = self.b;
           self.b += current;
           Some(current)
       }
   }

   fn main() {
       let fib = Fib { a: 1, b: 1 };
       let sum: u64 = fib.take_while(|n| *n <= 4_000_000).filter(|n| n % 2 == 0).sum();
       println!("{sum}");
   }
   ```

8. `compose(f, g)(3.0)` is 16, $(3 + 1)^2$, and `compose(g, f)(3.0)` is 10, $3^2 + 1$. Composition isn't commutative.

   ```text
   fn compose(f: impl Fn(f64) -> f64, g: impl Fn(f64) -> f64) -> impl Fn(f64) -> f64 {
       move |x| g(f(x))
   }

   fn main() {
       let f = |x| x + 1.0;
       let g = |x| x * x;
       println!("{} {}", compose(f, g)(3.0), compose(g, f)(3.0));
   }
   ```
::::
