---
title: Tests and Clippy
subtitle: Someone who never gets lazy
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

At school, when you finished a division, the teacher would say: **now check it**.

If 47 divided by 5 gave you 9, with a remainder of 2, you multiplied $9 \times 5$, added 2 and it had to come to 47.

Did you do it? Hardly ever, right? You **felt too lazy**. You already had your answer, and what you wanted was to go out and play.

And yet, how clever that teacher was. She didn't ask you to repeat the division, because you'd have gone wrong again in the same place. She asked you to get to a number **that you already knew**, by another route.

Now imagine a classmate who **never gets lazy**. You leave them a list of checks, and they do them all, in less than a second, every time you touch something. At three in the morning, if need be.

## The question

Chapter 22 ended with a nasty surprise. On Tuesday you changed the recipe, tried it with three loaves and went to bed. On Thursday, a customer ordered zero, and the program crashed.

How do you change a program **without being afraid** of breaking what already worked?

## The idea

A **test** is a question **whose answer you already know**. You write it once, and it stays there forever.

In Rust you have two classmates, and neither of them ever gets tired:

- **`cargo test`** runs all your tests. It tells you whether the program **still does what it used to do**.
- **`cargo clippy`** reads what you've written. It tells you **what could be said better** and, every now and then, it saves you from a nasty bug.

## Building it

### 1 · A question with an answer

A test is a function with a sign above it: `#[test]`. Inside, `assert_eq!` compares what you got with what you should have gotten.

:::{tip} Predict
There are three versions of `price`, and two are wrong. Which ones will pass the test?
:::

```rust
fn price(loaves: u32) -> u32 {
    loaves * 2
}

#[test]
fn three_loaves() {
    assert_eq!(price(3), 6);
}
```

```{anywidget} ../widgets/pruebas.mjs
{"archivo":"datos/pruebas/23-pruebas-1.json","config":{"etiqueta":"one test","idea":"The price of a few loaves of bread, at 2 euros each. There are three versions of the function.","titulo":"The first test","versiones":[{"rotulo":"loaves * 2","nota":"Three loaves, six euros. Just what we expected."},{"rotulo":"loaves * 3","cambia":{"loaves * 2":"loaves * 3"},"nota":"And look at what it tells you: what you got, what you should have gotten and which line caught it."},{"rotulo":"loaves + 3","cambia":{"loaves * 2":"loaves + 3"},"nota":"And yet <b>the function is wrong</b>. With three loaves it gives 6 by sheer coincidence. With ten, it would give 13."}]}}
```

There's nothing else to learn. If the two values are equal, `assert_eq!` does nothing; if they aren't, it **panics**. And a test passes if it gets to the end **without panicking**.

But keep that third version in mind. It was wrong, and the test was green.

A green test doesn't say “the program is right”. It says “**in this case**, you got what you expected”.

### 2 · With which numbers?

With more cases, then. But which ones? Trying 3, 4, 5 and 6 is asking the same question four times.

Bugs are like dust: they gather **in the corners**. When there's nothing. When there's one. In the first, in the last and in the one that no longer fits.

:::{tip} Predict
The third version is the one from Tuesday. Before you run the tests, point to the one you think will fail.
:::

```rust
fn price(loaves: u32) -> u32 {
    loaves * 2
}

#[test]
fn no_loaves() {
    assert_eq!(price(0), 0);
}

#[test]
fn one() {
    assert_eq!(price(1), 2);
}

#[test]
fn three() {
    assert_eq!(price(3), 6);
}

#[test]
fn hundred() {
    assert_eq!(price(100), 200);
}
```

```{anywidget} ../widgets/pruebas.mjs
{"archivo":"datos/pruebas/23-pruebas-2.json","config":{"etiqueta":"four tests","idea":"The four tests below are always the same. What changes is the recipe.","titulo":"Tuesday night","versiones":[{"rotulo":"loaves * 2","nota":"The usual recipe."},{"rotulo":"loaves + 3","cambia":{"loaves * 2":"loaves + 3"},"nota":"The coincidence doesn't fool anyone anymore."},{"rotulo":"2 + 2 * (loaves - 1)","cambia":{"loaves * 2":"2 + 2 * (loaves - 1)"},"nota":"It's the one from Tuesday: “I charge for the first one and then for the rest”. With 1, with 3 and with 100 it works. With 0, it does <code>0 - 1</code>, and a <code>u32</code> can't be negative."},{"rotulo":"if loaves == 0 { 0 } else { … }","cambia":{"loaves * 2":"if loaves == 0 { 0 } else { 2 + 2 * (loaves - 1) }"},"nota":"It's the one from Tuesday, fixed. It gives the same as the usual one, and now <b>you know it</b>."}]}}
```

There it was. And what matters is **when** you found out: on Tuesday night, and not on Thursday over the phone.

This is where the best habit in the whole chapter comes from. When someone finds a bug:

1. **Before you fix it**, write the test that catches it, and watch it turn red.
2. Fix it, and watch it turn green.

That bug is never coming back. If one day someone brings it back to life by accident, the test will scream.

### 3 · Tests live in the back room

Where do you write them? At the end of the same file, in a separate module:

```text
pub fn price(loaves: u32) -> u32 {
    loaves * unit()
}

fn unit() -> u32 {
    2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_loaves() {
        assert_eq!(price(3), 6);
    }

    #[test]
    fn the_unit() {
        assert_eq!(unit(), 2);
    }
}
```

`#[cfg(test)]` means “this, only when the tests are run”. In the program you deliver there's **not a trace** of them: you can write a thousand, and it won't weigh an ounce more.

And `use super::*` saves the number of everything in the shop outside. Since the tests live **inside** the shop, they have a key: they can even test `unit`, which is private.

```text
$ cargo test
running 2 tests
test tests::the_unit ... ok
test tests::three_loaves ... ok

test result: ok. 2 passed; 0 failed; …
```

You can also write them in a separate folder, `tests/`. Those are just another customer: they only see the counter.

### 4 · Failing gets tested too

A good program also knows how to **say no**. And that has to be checked, just as you check that the alarm goes off.

That's what `#[should_panic]` is for, and it turns everything around: the test passes **if there's a panic**.

```rust
struct PiggyBank {
    coins: u32,
}

impl PiggyBank {
    fn take_out(&mut self, n: u32) {
        assert!(n <= self.coins);
        self.coins -= n;
    }
}

#[test]
fn takes_out_two() {
    let mut p = PiggyBank { coins: 5 };
    p.take_out(2);
    assert_eq!(p.coins, 3);
}

#[test]
#[should_panic]
fn not_enough() {
    let mut p = PiggyBank { coins: 5 };
    p.take_out(6);
}
```

```{anywidget} ../widgets/pruebas.mjs
{"archivo":"datos/pruebas/23-pruebas-3.json","config":{"etiqueta":"should_panic","idea":"There are 5 coins in the piggy bank. Nobody should be able to take out 6.","titulo":"The test that expects a scare","versiones":[{"rotulo":"n <= self.coins","nota":"The second test has panicked. That's why it passes."},{"rotulo":"without the assert!","cambia":{"        assert!(n <= self.coins);\n        self.coins -= n;":"        self.coins = self.coins.saturating_sub(n);"},"nota":"You ask for 6, it gives you what there is and doesn't bat an eye. The test was expecting a scare, and it never came."},{"rotulo":"n < self.coins","cambia":{"n <= self.coins":"n < self.coins"},"nota":"Are you sure? Try taking out <b>exactly 5</b>: with the <code>&lt;</code>, the piggy bank won't let you. The function is wrong, and nobody has noticed."}]}}
```

Remember that third version: it comes back in section 9.

(`assert!`, without the `_eq`, asks for something to be true. And if your function returns an `Option`, you don't need any scares: `assert_eq!(divide(7, 0), None)` is enough.)

### 5 · Examples that don't lie

The instructions for an appliance come with examples, and examples **go stale**. You change the program, you forget to change the example and, from that day on, it lies.

In Rust, what you write after `///` is the explanation of a function. And if you put an example in it, `cargo test` **runs it**:

````text
/// What a few loaves of bread cost.
///
/// ```
/// assert_eq!(bakery::price(3), 6);
/// ```
pub fn price(loaves: u32) -> u32 {
````

Raise the price of bread to 3 euros, forget about the example, and it will turn red.

This book does the same. Every time a comma changes in the original Spanish edition, a computer compiles and runs **all the programs in all the chapters** again. If any of them no longer prints what it says here, the alarm goes off.

### 6 · Clippy: the red pen

The inspector is an exam: you either pass or fail. **Clippy** is that teacher who, even if you've passed, fills the margin with notes. “This is fine, but it's better put like this”.

```rust
fn count_passing(grades: &Vec<i32>) -> usize {
    let mut count = 0;
    for i in 0..grades.len() {
        if (grades[i] >= 5) == true {
            count += 1;
        }
    }
    return count;
}

fn main() {
    let grades = vec![7, 4, 9];
    println!("{}", count_passing(&grades));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/23-pruebas-4.json","config":{"etiqueta":"clippy","idea":"It counts how many have passed. It compiles, and it counts correctly. What will Clippy find in it?","titulo":"Four notes in the margin","clippy":true,"traduce":{"writing `&Vec` instead of `&[_]` involves a new object where a slice will do":"you're asking for a `&Vec`, and a slice, `&[i32]`, would have been enough","the loop variable `i` is only used to index `grades`":"you only use `i` to look inside `grades`","equality checks against true are unnecessary":"there's no need to compare with `true`","unneeded `return` statement":"that `return` isn't needed","consider using an iterator":"Go through the list, and not the numbers: `for grade in grades`","change this to":"Chapter 8: this way you can also be given a slice of a list","remove `return`":"The last expression of a function is already its result"}}}
```

If you do everything it says, the function ends up like this:

```text
fn count_passing(grades: &[i32]) -> usize {
    let mut count = 0;
    for grade in grades {
        if *grade >= 5 {
            count += 1;
        }
    }
    count
}
```

It does the same thing and you can read it in one breath. And Clippy can fix some of it for you, with `cargo clippy --fix`. There's another tool that only takes care of margins and spaces: `cargo fmt`.

So far, it's a matter of style. But sometimes what Clippy sees is **a bug**:

```rust
struct Fraction {
    num: u32,
    den: u32,
}

fn equal(a: &Fraction, b: &Fraction) -> bool {
    a.num * b.den == a.num * b.den
}

fn main() {
    let half = Fraction { num: 1, den: 2 };
    let third = Fraction { num: 1, den: 3 };
    println!("{}", equal(&half, &third));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/23-pruebas-5.json","config":{"etiqueta":"clippy","idea":"Two fractions are equal if cross-multiplying gives the same number. Here we compare 1/2 and 1/3, and it prints true.","titulo":"A very expensive typo","clippy":true,"traduce":{"equal expressions as operands to `==`":"you've written the same thing on both sides of the `==`"}}}
```

It should have been `b.num * a.den`. As far as the compiler is concerned, everything is in order: the types fit. But nobody compares something with itself **on purpose**, and that's why, this time, Clippy didn't write `warning`, but `error`.

### 7 · How many tests do you need?

Edsger Dijkstra, one of the fathers of computer science, said that tests can show that there **are** bugs, but never that there **aren't any**.

So don't look for a number. Look for ways to **make life hard for your program**:

- the normal case, to begin with;
- the corners: nothing, one, the first, the last, the one that doesn't fit;
- what has to go wrong;
- and every bug that has already bitten you once.

::::{div}
:class: afondo
### 8 · A thousand random cases

Let's go back to the teacher. There was something special about her check: it worked **for any division**. You didn't need to know the answer beforehand.

That's called a **property**: something that always has to be true. And if it always holds, let the computer make up the problems. There's a library that does it, `proptest`.

This function finds the number that is halfway between two others:

```text
fn average(a: i32, b: i32) -> i32 {
    (a + b) / 2
}

proptest! {
    #[test]
    fn in_between(a in 0..=i32::MAX, b in 0..=i32::MAX) {
        let m = average(a, b);
        prop_assert!(a.min(b) <= m && m <= a.max(b));
    }
}
```

The average is always between the two of them. What could go wrong? You run it and, in no time:

```text
Test failed: attempt to add with overflow.
minimal failing input: a = 1829745620, b = 317738028
```

Add the two numbers: 2,147,483,648. It's **one more** than what fits in an `i32`. It hasn't just found any old case that fails: when it comes across one, it keeps **shrinking** it until it's right on the edge, so that you can see where the problem is.

It's fixed with `a + (b - a) / 2`. And it isn't a toy bug. It spent years inside the Java library, in its binary search, and the version it came from even had [a proof that it was correct](https://research.google/blog/extra-extra-read-all-about-it-nearly-all-binary-searches-and-mergesorts-are-broken/). It was, with the numbers of mathematics. A computer's numbers **run out**.

### 9 · And who watches the tests?

In section 4 we changed a `<=` to a `<`. The function was wrong, and both tests were still green.

That's a very neat trick, and it's called **mutation testing**: you break the program **on purpose** and see whether any test complains. If none of them says anything, it isn't the program that's wrong. It's that **a test is missing**:

```text
#[test]
fn takes_out_all() {
    let mut p = PiggyBank { coins: 5 };
    p.take_out(5);
    assert_eq!(p.coins, 0);
}
```

It's what you've been doing all chapter, every time you chose another version. And, of course, there's someone who never gets lazy about that either: `cargo mutants`.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| A test | `#[test]` | A separate program, with `assert` | A function `test_…` |
| Running them all | `cargo test` | Everyone their own way | `pytest` |
| The red pen | Clippy | `-Wall -Wextra`, `clang-tidy` | `ruff` |
| Margins and spaces | `cargo fmt` | `clang-format` | `ruff format` |

Nowhere are tests needed more than in Python: there, even a typo in a name is only discovered **when that line runs**. In Rust, the inspector has already done half the work for you.
:::

## Connections

- **Math.** Try working out $n^2 + n + 41$. With 0 you get 41, which is prime. With 1, 43, prime. With 2, 47, prime. You can keep going: with **the first forty numbers**, from 0 to 39, [you always get a prime](https://oeis.org/A005846). Forty green tests. Is it proved? With 40 you get 1681, which is $41 \times 41$. That's why a mathematician doesn't trust examples: a thousand in favor **don't prove** anything, and just one against **brings it all down**.
- **The pilot.** Do you remember the checklist from chapter 1? A captain with twenty years of flying reads the same one today that they read yesterday, out loud, item by item. They know it by heart. But they also know that the day they skip it will be **the very day they needed it**.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"lean","ruta":"/capitulos/induccion","texto":"Here you don't try forty numbers: you prove it for all of them, in one go."},
{"libro":"c","ruta":"/chapters/undefined-behavior","texto":"Where a sum that doesn't fit doesn't even warn you. All the more reason to test the edges."},
{"libro":"haskell","ruta":"/capitulos/quickcheck","texto":"This is where testing properties with random cases comes from: it's called QuickCheck."},
{"libro":"go","ruta":"/capitulos/pruebas","texto":"Its tests come built in too, and you run them in almost the same way: go test."}
]}
```

## What is still missing

You now have a module that is locked, tested in all the corners and approved by Clippy. It's fast and it can be trusted.

On Monday you take it to work, very pleased with yourself. And it turns out that **nobody there knows Rust**. The program that everyone uses, with its charts and its ten years of history, is written **in Python**.

They aren't going to let you throw it away and start from scratch. Is there a way for Python to knock on your door?

## Exercises

1. **Green or red?**

   ```text
   (a)  assert_eq!(7 / 2, 3);
   (b)  assert_eq!(0.1 + 0.2, 0.3);
   (c)  assert!("ana" < "luis");
   ```

2. **With which numbers?** This function returns the largest number in a list, or `None` if it's empty. Give five lists you'd test it with, and why.

   ```text
   fn largest(grades: &[i32]) -> Option<i32>
   ```

3. **The test that tests nothing.** This test is always green, even if `price` is wrong. Why?

   ```text
   #[test]
   fn charges_correctly() {
       price(3);
   }
   ```

4. **You be Clippy.** What would you write in the margin of each line? One of them also has a bug.

   ```text
   (a)  if list.len() == 0 {
   (b)  total = total + grade;
   (c)  if grade >= grade {
   ```

5. **Find its weak spot.** Both tests are green. Find a year that turns this function red, and fix it.

   ```text
   fn leap(year: u32) -> bool {
       year % 4 == 0
   }

   #[test]
   fn yes_in_2024() {
       assert!(leap(2024));
   }

   #[test]
   fn not_in_2023() {
       assert!(!leap(2023));
   }
   ```

6. **The usual corner.** Which test is `average` missing? What do you get? How would you fix it?

   ```text
   fn average(grades: &[f64]) -> f64 {
       let mut sum = 0.0;
       for grade in grades {
           sum += grade;
       }
       sum / grades.len() as f64
   }

   #[test]
   fn of_two() {
       assert_eq!(average(&[7.0, 8.0]), 7.5);
   }
   ```

::::{div}
:class: afondo
7. **A wobbly property.** Someone has written a function that sorts lists, and tests it with a thousand random lists. The property is: “the result is sorted from smallest to largest”. Write a function that always satisfies it and is **completely useless**. What other property do you have to ask for?

8. **The forty primes.** Write `is_prime(n: u32) -> bool` and a test that checks that $n^2 + n + 41$ is prime for every `n` from 0 to 39. Change the 39 to a 40 and watch it turn red. And now, without a computer: why did it have to fail with 40? And with 41?
::::

## Answers

1. (a) Green: between integers, $7/2$ is 3 (chapter 1). (b) **Red**: you get 0.30000000000000004 (chapter 3). Decimals aren't compared with `assert_eq!`; you check that the difference is very small. (c) Green: strings are sorted as in a dictionary.
2. The empty one, which is the corner of all corners. One with a single number. One with the largest at the beginning and another with the largest at the end, in case the loop skips one. And one **with all negatives**: if someone started with `let mut m = 0`, it will say that the largest is 0, which isn't even in the list.
3. Because it doesn't ask anything: it works out the price and throws it away. It would only fail if `price` panicked. It's missing the `assert_eq!`.
4. (a) `list.is_empty()`, which says what you mean. (b) `total += grade`. (c) Here's the bug: any grade is greater than or equal to itself. One of the two was surely meant to be something else.
5. 1900, or 2100. Years that end in two zeros aren't leap years, unless they can be divided by 400, like 2000:

   ```text
   year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
   ```

   And, before you fix it, the test: `assert!(!leap(1900))`.
6. The empty list. You get `NaN`, which is what $0/0$ gives with decimals. The best thing is for the function to return an `Option<f64>`, and to test that `average(&[])` is `None`. And be careful: the test `assert_eq!(average(&[]), f64::NAN)` is **always red**, because `NaN` isn't equal to anything, not even to itself.

::::{div}
:class: afondo
7. One that always returns **the empty list**. It couldn't be more sorted. You also have to ask for the result to have **the same items** as the list you started with, each one the same number of times.

8. One way:

   ```text
   fn is_prime(n: u32) -> bool {
       n >= 2 && (2..n).all(|d| n % d != 0)
   }

   #[test]
   fn eulers() {
       for n in 0..=39 {
           assert!(is_prime(n * n + n + 41), "fails with {n}");
       }
   }
   ```

   The text at the end is printed if the test fails, so that you know which number it was. With 40, $40^2 + 40 = 40 \times 41$; when you add 41 you have 41 times 41. With 41 it's even clearer: all three terms, $41^2$, 41 and 41, can be divided by 41.
::::
