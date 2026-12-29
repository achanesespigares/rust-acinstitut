---
title: Deciding and repeating
subtitle: Forks and roundabouts
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

Until now, our programs have been a straight road: they come in at the top, go out at the bottom and pass through each spot just once.

Real roads have two more things. At a **fork** you have to choose: left or right, but not both. On a **roundabout** you can go around once, and again, and again, until you see your exit.

With straight stretches, forks and roundabouts you can get anywhere.

## The question

How do you tell a program to choose a path? How do you tell it to repeat, and when to stop?

## The idea

In both cases, what's in charge is a **condition**: an expression that gives true or false, a `bool`.

- **`if`** is the fork. If the condition is met, you go into its block; if not, you go straight past, or into the `else` block.
- **`while`** is the roundabout. As long as the condition is met, you go around again.

Conditions are written with comparisons: `==` (equal), `!=` (different), `<`, `>`, `<=` and `>=`. And they are combined with `&&` (“and”), `||` (“or”) and `!` (“not”).

## Building it

### 1 · Choosing a path

:::{tip} Predict
With a 7, which lines run and which ones don't? (In Spain, grades run from zero to ten, and a five is a pass.)
:::

```rust
fn main() {
    let grade = 7;
    println!("You got a {grade}");
    if grade >= 9 {
        println!("Excellent");
    } else if grade >= 5 {
        println!("Pass");
    } else {
        println!("Fail");
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/04-decidir-1.json","config":{"etiqueta":"if · else","idea":"The conditions are tried in order. You go in at the first one that is met, and the others aren't even looked at.","titulo":"Three paths"}}
```

The arrow jumps from line 4 to line 6, because 7 doesn't make it to 9. There the condition is met: line 7 runs, and that's the end of the fork. Lines 5 and 9 never run with this grade.

The order matters. If you asked about `grade >= 5` first, a 10 would go in there too, and nobody would ever get “Excellent”.

In Rust, the condition has no parentheses, and the braces are mandatory, even if there is only one line inside.

### 2 · One `=` short

The most famous mistake in programming: writing `=` (store) where `==` (compare) should go.

```rust
fn main() {
    let grade = 7;
    if grade = 5 {
        println!("A pass, just barely");
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/04-decidir-2.json","config":{"etiqueta":"E0308","idea":"A condition has to be true or false. Storing a number is neither one nor the other.","titulo":"Storing instead of comparing","traduce":{"expected `bool`, found `()`":"a true or false was expected, and storing a value doesn't give anything"}}}
```

And at the end, the solution: `you might have meant to compare for equality`.

In C, this program compiles, stores a 5 in `grade` and always prints “A pass, just barely”, whatever grade you got. That mistake has been causing bugs for decades. In Rust it never takes off, and the reason is very simple: **a condition is a `bool`, and nothing else**. `if 1` isn't allowed either.

### 3 · An `if` also gives a value

In chapter 3, an expression was a piece of code that gives a value, such as `7 + 8`. In Rust, a whole `if` **is an expression too**. Each block gives the value of its last expression, the one **without a semicolon**.

```rust
fn main() {
    let grade = 7;
    let text = if grade >= 5 { "passed" } else { "failed" };
    println!("You have {text}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/04-decidir-3.json","config":{"etiqueta":"let … = if","idea":"The whole fork has a value: the value of whichever path is taken.","titulo":"A fork that has a value"}}
```

Said out loud: “`text` is "passed" if the grade is 5 or more, and otherwise, "failed"”. Notice that `text` doesn't need `mut`: it gets a value, one or the other, and never changes again. It's a plate.

### 4 · Both paths, the same type

If `text` comes out of a fork, what type is it? It has to be the same whichever path is taken.

```rust
fn main() {
    let grade = 7;
    let result = if grade >= 5 {
        "passed"
    } else {
        0
    };
    println!("{result}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/04-decidir-4.json","config":{"etiqueta":"E0308","idea":"The compiler has to know the type of result before it knows which path will be taken.","titulo":"A string or a number"}}
```

The compiler marks things as it goes: in the first branch it sees a string, and so it expects another one in the second. And what it finds is a `0`.

### 5 · The roundabout: `while`

A three-kilometer trip.

:::{tip} Predict
How many times is the condition on line 3 **checked**?
:::

```rust
fn main() {
    let mut km = 0;
    while km < 3 {
        km += 1;
        println!("Kilometer {km}");
    }
    println!("We've arrived");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/04-decidir-5.json","config":{"etiqueta":"while","idea":"Before each pass the condition is checked. As soon as it's no longer met, you leave.","titulo":"Going around the roundabout"}}
```

Four: when `km` is 0, 1, 2 and 3. The first three times, the condition is met and you go around again; the fourth time it isn't, and you leave.

A roundabout needs something that changes. If you remove line 4, `km` is 0 forever and the program never ends. You stop it with Ctrl + C.

### 6 · Counting: `for`

When you know how many passes you want, you don't have to keep count yourself. `for` does it.

```rust
fn main() {
    let mut sum = 0;
    for i in 1..=4 {
        sum += i;
    }
    println!("The sum is {sum}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/04-decidir-6.json","config":{"etiqueta":"for","idea":"for takes the values one by one. Each pass creates a new variable with the next one.","titulo":"Adding from 1 to 4"}}
```

`1..=4` is a **range**: the numbers from 1 to 4. There are two kinds, and they are easy to mix up:

| Range | Values | How many |
|---|---|---|
| `0..4` | 0, 1, 2, 3 | 4: the last one is **not** included |
| `0..=4` | 0, 1, 2, 3, 4 | 5: the `=` says that the last one is included |

`i` appears at the start of each pass and disappears at the end of it. That's why it has no `mut`: it isn't one variable that changes, it's four variables, one after another.

With `for` you can't forget to add 1 or get stuck going around forever. If you know what you're going to repeat over, use `for`; leave `while` for when you don't.

### 7 · Going around with no set end: `loop`

`loop` is a roundabout with no signs: it goes around until someone says `break`. It's useful when the condition for leaving comes up halfway through a pass.

What is the first power of 2 that is over 20?

```rust
fn main() {
    let mut n = 1;
    let over = loop {
        n *= 2;
        if n > 20 {
            break n;
        }
    };
    println!("The first one over 20 is {over}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/04-decidir-7.json","config":{"etiqueta":"loop · break","idea":"loop repeats until a break cuts it off. And the break can take a value with it.","titulo":"Until someone says enough"}}
```

`break n` does two things: it leaves the loop and it takes `n` with it, which becomes the value of the whole `loop`. Like the `if` in section 3, a `loop` is an expression too.

There is another keyword you can use on a roundabout, **`continue`**: it skips whatever is left of this pass and starts the next one.

::::{div}
:class: afondo
### 8 · Many paths: `match`

When what you're looking at is one value and there are many cases, a chain of `else if` gets long. `match` puts them in a table.

```rust
fn main() {
    let day = 6;
    println!("Day {day}");
    let kind = match day {
        1..=5 => "weekday",
        6 | 7 => "weekend",
        _ => "no such day",
    };
    println!("{kind}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/04-decidir-8.json","config":{"etiqueta":"match","idea":"match compares a value with each case, in order, and gives the result of the first one that fits.","titulo":"A day of the week"}}
```

`1..=5` is a range; `6 | 7` means “6 or 7”; and `_` means “any other”. The best thing about `match` is that it **doesn't let you forget any case**. If you remove the line with the `_`, the program doesn't compile:

```text
error[E0004]: non-exhaustive patterns: `i32::MIN..=0_i32` and `8_i32..=i32::MAX` not covered
```

There are cases that aren't covered: from the smallest `i32` up to 0, and from 8 up to the largest. The compiler has worked it out for every possible `i32`. When you make up the cases yourself, in chapter 11, this will be a huge safety net.

### 9 · Leaving two roundabouts at once

A `break` only leaves the loop it is in. To leave one further out, you give it a label, which starts with an apostrophe:

```text
fn main() {
    'outer: for a in 1..=9 {
        for b in 1..=9 {
            if a * b == 42 {
                println!("{a} times {b} is 42");
                break 'outer;
            }
        }
    }
}
```

It prints only `6 times 7 is 42`. Without the label it would go on looking and would find `7 times 6` too.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Choosing | `if x > 5 { … } else { … }` | `if (x > 5) { … } else { … }` | `if x > 5:` … `else:` |
| Choosing a value | `if x > 5 { a } else { b }` | `x > 5 ? a : b` | `a if x > 5 else b` |
| A condition with a single `=` | Doesn't compile | Compiles, and stores | Doesn't run |
| Is `if 1` allowed? | No | Yes | Yes |
| Repeating with 0, 1 and 2 | `for i in 0..3` | `for (int i = 0; i < 3; i++)` | `for i in range(3)` |
| Repeating forever | `loop { … }` | `while (1) { … }` | `while True:` |

Checked with Rust 1.100, GCC 13 and Python 3.13.
:::

## Connections

- An `if` that gives a value is nothing strange in math: it's a piecewise function. The absolute value is $x$ if $x \geq 0$, and $-x$ if not.
- Adding the numbers from 1 to $n$ by going around works, but for $n = 100$ there is a shortcut: $\frac{100 \cdot 101}{2} = 5050$.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/chapters/deciding-and-repeating","texto":"The same roads, with fewer signs: there, any number will do as a condition, and the missing `=` slips through."},
{"libro":"julia","ruta":"/chapters/deciding-and-repeating","texto":"There too an `if` gives a value, as in Rust."},
{"libro":"haskell","ruta":"/capitulos/recursion","texto":"A language with no roundabouts. How do you repeat something, if no variable can change?"},
{"libro":"go","ruta":"/capitulos/decidir","texto":"A single roundabout for everything: `for` does the job of `for`, of `while` and of `loop`."}
]}
```

## What is still missing

Imagine that in three places in the program you have to decide whether a grade is a pass. You copy the same `if` three times. A month later, the passing score goes up to 6, and you change two of them… what about the third? You need to write a thing **just once**, give it a name and use it wherever you like. And on the stack, at last, there will be more than one frame.

## Exercises

1. **By a hair.** What does this program print? Is it what whoever wrote it wanted?

   ```text
   fn main() {
       let age = 18;
       if age > 18 {
           println!("An adult");
       } else {
           println!("A minor");
       }
   }
   ```

2. **Even or odd.** With a single `let … = if`, store in `parity` the string `"even"` or `"odd"`, depending on which of the two a number `n` is. Hint: what remainder does an even number give when divided by 2?

3. **Count the passes.** How many passes does a `for` make over each range? (a) `0..5`; (b) `0..=5`; (c) `1..5`; (d) `5..1`.

4. **The 7 times table.** Write a program that prints the multiplication table for 7, from `7 x 1 = 7` to `7 x 10 = 70`.

5. **Only the even ones.** What do the even numbers from 1 to 100 add up to? Write the program with a `for` and an `if` inside it.

6. **Something is missing.** This program doesn't compile. Why? Think about what the value of `prize` would be if the grade were a 3.

   ```text
   fn main() {
       let grade = 7;
       let prize = if grade >= 5 { "a bike" };
       println!("{prize}");
   }
   ```

::::{div}
:class: afondo
7. **The first one over.** With `loop` and `break`, find the first number whose square is over 500.

8. **FizzBuzz.** A classic in job interviews. Print the numbers from 1 to 15, one per line; but if it's a multiple of 3, print `Fizz`; if it's a multiple of 5, `Buzz`; and if it's a multiple of both, `FizzBuzz`. Hint: you can do a `match` on two things at once, `match (n % 3, n % 5)`.
::::

## Answers

1. `A minor`. It isn't what they wanted: at 18 you are already an adult. `>` leaves 18 out; it needed `>=`. Off-by-one mistakes are among the most common: it's always worth testing right at the edge.
2. `let parity = if n % 2 == 0 { "even" } else { "odd" };`
3. (a) 5. (b) 6. (c) 4: 1, 2, 3 and 4. (d) None: the range is empty, and that isn't an error. To go backward you write `(1..=5).rev()`.
4. The `for` keeps count:

   ```text
   fn main() {
       for i in 1..=10 {
           println!("7 x {i} = {}", 7 * i);
       }
   }
   ```

5. 2550:

   ```text
   fn main() {
       let mut sum = 0;
       for i in 1..=100 {
           if i % 2 == 0 {
               sum += i;
           }
       }
       println!("{sum}");
   }
   ```

6. The `else` is missing. If the grade were a 3, `prize` wouldn't have any value, and a variable has to have one. The compiler says `if may be missing an else clause`, error E0317.

::::{div}
:class: afondo
7. 23, because 22² = 484 and 23² = 529:

   ```text
   fn main() {
       let mut n = 1;
       let first = loop {
           if n * n > 500 {
               break n;
           }
           n += 1;
       };
       println!("{first}");
   }
   ```

8. The order of the cases matters: first, the one for both.

   ```text
   fn main() {
       for n in 1..=15 {
           match (n % 3, n % 5) {
               (0, 0) => println!("FizzBuzz"),
               (0, _) => println!("Fizz"),
               (_, 0) => println!("Buzz"),
               _ => println!("{n}"),
           }
       }
   }
   ```
::::
