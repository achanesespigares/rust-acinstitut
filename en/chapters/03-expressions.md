---
title: Expressions, conversions and overflow
subtitle: What happens when the number doesn't fit
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

An old car has an odometer with five wheels. When it reads 99,999 and the car goes one more kilometer, all five wheels turn at once and it reads **00,000**.

The car isn't new. But anyone who looks at the odometer will think it is. The bad part isn't that the number doesn't fit: the bad part is that **nobody noticed**.

## The question

In a computer, numbers also have a fixed number of wheels: the bytes of their type. What should a program do when the result of a calculation doesn't fit?

## The idea

A calculation such as `7 + 8 * 2` is an **expression**: a piece of code that gives a value when it's calculated. Rust's expressions follow two rules:

1. **Both sides of an operation have the same type**, and so does the result. To mix types, you do the converting.
2. **If the result doesn't fit in the type, you find out.** If the compiler sees it coming, the program doesn't compile. If there was no way to know, the program stops with a panic as soon as it happens.

You can ask for something else, such as wrapping around like the odometer. But you have to ask for it.

## Building it

### 1 · The order of operations

The operations are `+`, `-`, `*`, `/` and `%`, which gives the remainder of an integer division. The order is the one from math class: first the parentheses, then multiplications, divisions and remainders, and finally additions and subtractions. If there is a tie, from left to right.

:::{tip} Predict
Do `a` and `b` have the same value?
:::

```rust
fn main() {
    let a = 7 + 8 + 9 / 3;
    let b = (7 + 8 + 9) / 3;
    let remainder = 17 % 5;
    println!("{a} {b} {remainder}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/03-expresiones-1.json","config":{"etiqueta":"+ - * / %","idea":"An expression is calculated completely, and what gets stored is the result.","titulo":"The order of operations"}}
```

No. In `a`, the division goes first: 7 + 8 + 3 = 18. In `b`, the parentheses say to add first: 24 / 3 = 8. It's the classic mistake when working out an average.

`17 % 5` gives 2: 17 divided by 5 is 3, with 2 left over.

When a variable changes based on its own value there is a short form: `points += 5` means `points = points + 5`. The same goes for `-=`, `*=`, `/=` and `%=`.

### 2 · They don't mix

Three pens at €2.50 each. The calculation is easy, but the price has decimals and the quantity doesn't.

```rust
fn main() {
    let price = 2.5;
    let quantity = 3;
    let total = price * quantity;
    println!("That's {total} euros");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/03-expresiones-2.json","config":{"etiqueta":"E0277","idea":"Multiplying needs two numbers of the same type. Rust doesn't convert either of them on its own.","titulo":"A decimal number times an integer","traduce":{"cannot multiply `{float}` by `{integer}`":"a number with decimals can't be multiplied by an integer"}}}
```

It's the same error you saw in chapter 1 with `7 / 2.0`, now with variables. And for the same reason: converting one number into another sometimes loses something, and Rust wants you to know.

### 3 · Converting with `as`

To convert, you write `as` and the type: `quantity as f64` is the value of `quantity`, converted to an `f64`. The variable doesn't change.

:::{tip} Predict
`total` is 7.5. What is `total as i32`?
:::

```rust
fn main() {
    let price = 2.5;
    let quantity = 3;
    let total = price * quantity as f64;
    let euros = total as i32;
    println!("That's {total}, or {euros} euros and a bit");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/03-expresiones-3.json","config":{"etiqueta":"as","idea":"as gives the value converted to another type. The variable it comes from stays as it was.","titulo":"Pens and euros"}}
```

From decimal to integer, `as` **drops the decimals**. It doesn't round: 7.5 gives 7, and 7.99 would also give 7.

`as` is done before the multiplication. That's why `price * quantity as f64` converts only `quantity`.

### 4 · What gets lost in a conversion

`as` always obeys. Even when the value doesn't fit.

```rust
fn main() {
    let big = 300;
    let small = big as u8;
    let negative = -1;
    let positive = negative as u32;
    println!("{small} {positive}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/03-expresiones-4.json","config":{"etiqueta":"as, with no safety net","idea":"Between integers, as doesn't calculate anything: it keeps the bytes that fit and reads them in another way.","titulo":"Converting without looking"}}
```

Look at the bytes, which explain everything:

- `big` is `2c 01 00 00`. Only the first one, `2c`, which is 44, fits in a `u8`. The rest is lost.
- `negative` and `positive` have **the same bytes**, `ff ff ff ff`. In an `i32`, which has a sign, they are read as −1. In a `u32`, which doesn't, as 4,294,967,295.

When you write `as`, you are signing a statement that you know what you're doing. It's one of the few places where Rust lets you lose data without saying anything.

### 5 · It doesn't fit, and you see it on the ground

Let's go back to the odometer, with a `u8`, which goes up to 255.

```rust
fn main() {
    let km: u8 = 255;
    let one_more = km + 1;
    println!("You've driven {one_more} km");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/03-expresiones-5.json","config":{"etiqueta":"does not compile","idea":"The compiler does the calculation ahead of time, sees that it doesn't fit and won't allow takeoff.","titulo":"255 + 1, in plain sight","traduce":{"this arithmetic operation will overflow":"this calculation is going to overflow","attempt to compute `u8::MAX + 1_u8`, which would overflow":"it tries to calculate 255 + 1, which would overflow"}}}
```

When the result doesn't fit, it's called an **overflow**. Here the compiler has both numbers in front of it, does the calculation and won't let it through.

### 6 · It doesn't fit, and you see it in the air

In real programs, numbers come from outside: someone types them, or they're in a file. They arrive as text and have to be converted. That's what `"255".parse()` does: it reads the string `"255"` and gives the number 255. The `.unwrap()` after it means “and if it isn't a number, panic”; in chapter 12 you'll see better ways of saying it.

What matters now: the value comes from a string, and the compiler no longer calculates it ahead of time.

```rust
fn main() {
    let km: u8 = "255".parse().unwrap();
    println!("You've driven {km} km");
    let one_more = km + 1;
    println!("Now you've driven {one_more} km");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/03-expresiones-6.json","config":{"etiqueta":"panic","idea":"It compiles, because the value of km isn't known until the program is running. But when adding, Rust checks.","titulo":"255 + 1, in mid-flight"}}
```

The program takes off, prints the first line and, when it adds, it stops: `attempt to add with overflow`. The last line never gets to run.

It may seem harsh. But compare it with the odometer: a program that stops and tells you is much better than one that keeps going with a 0, believing that all is well.

### 7 · Saying what you want

Sometimes wrapping around is exactly what you need. After hour 23 comes hour 0, and that's fine. For those cases, integers come with their own ways of adding.

```rust
fn main() {
    let km: u8 = 255;
    let wrapped = km.wrapping_add(1);
    let capped = km.saturating_add(1);
    let maybe = km.checked_add(1);
    println!("{wrapped} {capped} {maybe:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/03-expresiones-7.json","config":{"etiqueta":"three ways of adding","idea":"Each one says, in its name, what to do if the result doesn't fit.","titulo":"Overflowing on purpose"}}
```

| You write | If it doesn't fit… | 255 + 1 gives |
|---|---|---|
| `km + 1` | it stops | a panic |
| `km.wrapping_add(1)` | it wraps around, like the odometer | 0 |
| `km.saturating_add(1)` | it stays at the maximum, like the volume of a speaker | 255 |
| `km.checked_add(1)` | it says there is no result | `None` |

The last one is special: it doesn't give a number, but a “maybe there is a number”. If it fits, it gives `Some(…)` with the result inside; if not, `None`. That's why its type isn't `u8` but `Option<u8>`, and to print it you need `{:?}` instead of `{}`. It's one of Rust's best ideas, and it has its own chapter, number 12.

There are versions for subtracting and multiplying too: `wrapping_sub`, `checked_mul`…

### 8 · Decimals aren't exact

One last surprise, and this one isn't only about Rust.

:::{tip} Predict
Is `0.1 + 0.2` equal to `0.3`?
:::

```rust
fn main() {
    let sum = 0.1 + 0.2;
    let three = 0.3;
    println!("{sum} and {three}");
    println!("Are they equal? {}", sum == three);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/03-expresiones-8.json","config":{"etiqueta":"f64","idea":"An f64 has 8 bytes, and not every number fits in them. It stores the closest one it can.","titulo":"0.1 + 0.2"}}
```

It isn't. The bytes look very much alike, but the first one is `34` in one and `33` in the other.

The reason is the same one that stops you from writing 1/3 in full with decimals: 0.3333… never ends. An `f64` stores numbers in base 2, and in base 2 the one that never ends is 0.1. The closest one that fits is stored. When you add, the errors build up and sometimes they show.

This leads to a golden rule: **never compare numbers with decimals using `==`**. You check whether they are close:

```text
let close = (sum - three).abs() < 0.000001;
```

`abs` gives the absolute value; to use it, the type has to be written: `let sum: f64 = 0.1 + 0.2;`. If the difference is less than one millionth, they are taken to be equal. With `==` you get `false`; with this, `true`.

::::{div}
:class: afondo
### 9 · In a hurry, Rust doesn't check

Checking each addition takes a little time. When you compile for release, with `cargo build --release` or with `rustc -O`, Rust **stops checking for overflow**, and the calculation wraps around. The program from section 6, compiled like this:

```text
$ rustc --edition 2024 -O program.rs
$ ./program
You've driven 255 km
Now you've driven 0 km
```

That's why you should test your programs without `--release`, and why, if wrapping around is what you want, it's better to write `wrapping_add`, which always does the same thing. If you'd rather have the check in the release version too, there is `-C overflow-checks=on`; in Cargo, `overflow-checks = true` in the `release` profile of `Cargo.toml`.

Even then, it isn't like C. In C, if a signed integer overflows, the result is **undefined**: the compiler can do whatever it likes. In Rust it wraps around, and that's that.

### 10 · Conversions with a safety net

`as` always obeys. There are two other ways of converting that never lose anything:

- **`from`**, when it always fits: `i64::from(7_i32)` gives 7. Every `i32` fits in an `i64`, and that's why it exists. `u8::from(300_i32)` doesn't even compile.
- **`try_from`**, when it might not fit: `u8::try_from(200)` gives `Ok(200)`, and `u8::try_from(300)` gives an error, which you can deal with however you like.

From decimal to integer, `as` also has a maximum: `1000.0 as u8` gives 255, not 232.

### 11 · Dividing negative numbers

`-7 / 2` gives −3: the decimals of −3.5 are dropped, moving toward zero. And `-7 % 3` gives −1, because the remainder takes the sign of the first number. For the remainder used in math, the one that is never negative, there is `rem_euclid`: `(-7_i32).rem_euclid(3)` gives 2.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| 255 + 1, in an unsigned byte | Panic | 0, without a warning | 256: its integers grow |
| The largest `i32`, plus 1 | Panic | Undefined: anything can happen | It grows |
| Mixing integer and decimal | You convert, with `as` | Converts on its own | Converts on its own |
| Dropping the decimals of 7.9 | `7.9 as i32` → 7 | `(int) 7.9` → 7 | `int(7.9)` → 7 |
| `0.1 + 0.2 == 0.3` | `false` | False (0) | `False` |

Checked with Rust 1.100, GCC 13 and Python 3.13.
:::

## Connections

- In 1996, the first Ariane 5 rocket was destroyed less than a minute after takeoff: a number with decimals didn't fit in a 16-bit integer when it was converted. The program noticed and stopped, but nobody had thought about what to do if that happened. Stopping in time is the first step; the second, planning for the failure, comes in chapter 12.
- There's nothing inevitable about 0.1 not being exact. The [SageMath book](https://sage.antonychanes.com/capitulos/exacto-aproximado) (in Spanish) calculates with actual fractions, and there 1/10 + 2/10 is exactly 3/10.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/chapters/expressions","texto":"The same calculations, with nobody checking. There, types are converted automatically, and the odometer wraps around without a word."},
{"libro":"sage","ruta":"/capitulos/exacto-aproximado","texto":"When a number is exact and when it is only an approximation."},
{"libro":"haskell","ruta":"/capitulos/tipos","texto":"Two integer types to choose from: `Int`, with a fixed number of wheels, and `Integer`, which grows as much as it needs to."},
{"libro":"go","ruta":"/capitulos/numeros","texto":"It doesn't mix types without permission either. But if an addition overflows, it wraps around without telling you."}
]}
```

## What is still missing

Our programs always go in a straight line: first line, second, third, the end. The odometer needs something more: “**if** it reads 255, sound a warning; if not, add 1”. And a whole trip needs even more: “add 1, **and again, and again**, until you get there”. How do you tell a program to choose, or to repeat?

## Exercises

1. **Calculations.** What is the value of each one? (a) `2 + 3 * 4`; (b) `(2 + 3) * 4`; (c) `20 / 3 * 3`; (d) `20 * 3 / 3`. Why don't (c) and (d) match?

2. **The average grade.** You have three whole-number grades: 7, 8 and 8. `(7 + 8 + 8) / 3` gives 7. Write the expression that gives the average with its decimals.

3. **Hours, minutes and seconds.** A movie lasts 7,384 seconds. With `/` and `%`, write a program that says how many hours, minutes and seconds that is.

4. **`as`.** What is the value of each one? (a) `3.99 as i32`; (b) `-3.99 as i32`; (c) `n as u8`, if `n` is 256; (d) `true as i32`.

5. **On the ground or in the air?** In which of these cases does it not compile, in which is there a panic and in which does nothing happen?

   ```text
   (a)  let x: u8 = 200 + 100;
   (b)  let y: u8 = "200".parse().unwrap();   and then   y + 100
   (c)  let z = 10 / 0;
   (d)  let w = 1.0 / 0.0;
   ```

6. **Choose the addition.** Which would you use in each case: `wrapping_add`, `saturating_add` or `checked_add`? (a) the volume of a speaker; (b) the angle of a rotary knob stored in a `u8`, where 0 comes after 255; (c) the balance of a bank account.

::::{div}
:class: afondo
7. **At full speed.** Compile the program from section 6 with `rustc --edition 2024 -O program.rs`. What does it print? Now add `-C overflow-checks=on`. What changes?

8. **What day was it?** Number the days from Sunday, which is 0, to Saturday, which is 6. Today is Wednesday, 3. What day was it 9 days ago? Compare `(3 - 9) % 7` with `(3_i32 - 9).rem_euclid(7)`.
::::

## Answers

1. (a) 14. (b) 20. (c) 18: `20 / 3` gives 6, with no decimals, and 6 · 3 = 18. (d) 20: `20 * 3` gives 60, and 60 divided by 3 is 20. They don't match because in (c) the decimals are lost before multiplying.
2. `(7 + 8 + 8) as f64 / 3.0`, which gives 7.666666666666667. You have to convert **before** dividing: `((7 + 8 + 8) / 3) as f64` would give 7, because the decimals would already be lost.
3. It's 2 h, 3 min and 4 s:

   ```text
   fn main() {
       let total = 7384;
       let hours = total / 3600;
       let minutes = total % 3600 / 60;
       let seconds = total % 60;
       println!("{hours} h {minutes} min {seconds} s");
   }
   ```

4. (a) 3. (b) −3: the decimals are dropped. (c) 0: 256 is `00 01 00 00`, and the first byte is `00`. (d) 1; `false` would give 0.
5. (a) It doesn't compile: `this arithmetic operation will overflow`. (b) It compiles, and there is a panic when adding: the compiler doesn't know what number is in the string. (c) It doesn't compile: `this operation will panic at runtime`. (d) Nothing bad happens: with decimals, `1.0 / 0.0` gives `inf`, infinity.
6. (a) `saturating_add`: when it gets to the maximum, it stays there. (b) `wrapping_add`: a knob that turns wraps around. (c) `checked_add`: with money, if something doesn't fit, you need to find out and decide what to do.

::::{div}
:class: afondo
7. With `-O` it prints `Now you've driven 0 km`: it has wrapped around without telling you. With `-C overflow-checks=on` the panic is back.
8. `(3 - 9) % 7` gives −6, which isn't any day. `(3_i32 - 9).rem_euclid(7)` gives 1: it was a Monday.
::::
