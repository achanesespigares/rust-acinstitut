---
title: Functions and the stack
subtitle: Calls on hold
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

You're on the phone with Ana and she asks you something you don't know. “Hold on, I'll call Luis.” You put Ana on hold and dial. Luis doesn't know either: “Hold on, I'll call Marta.” Now there are two calls on hold.

Marta answers and hangs up. Luis is right where he was; he gives you the answer and hangs up. And you go back to Ana, at the exact point where you left her.

The calls pile up: **the last one to start is the first one to finish**. And each person has their own notepad in front of them, with their own notes. Nobody sees anyone else's.

## The question

How do you write something just once and use it in many places? And when that piece ends, how does the program know where it has to go back to?

## The idea

A **function** is a piece of code with a name. You write it once and **call** it as many times as you like.

```text
fn double(n: i32) -> i32 {
    n * 2
}
```

The first line is its **signature**, and it says everything you need to know to use it:

- **`double`**, what it's called;
- **`n: i32`**, what it needs. It's a **parameter**, and it always comes with its type;
- **`-> i32`**, the type of what it returns.

Between the braces is the body. What it returns is its last expression, the one without a semicolon, just as in an `if`. So `double(21)` is 42.

`main` is a function too: the one the system calls when the program starts.

And each call's notepad is its **frame**. When you call a function, a new frame appears on top of the stack, with its variables. When the function ends, the frame disappears.

## Building it

### 1 · One call

:::{tip} Predict
While the average is being calculated, how many frames are there on the stack? Where is `m`?
:::

```rust
fn average(a: f64, b: f64, c: f64) -> f64 {
    (a + b + c) / 3.0
}

fn main() {
    let m = average(7.0, 8.5, 7.0);
    println!("The average is {m}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/05-funciones-1.json","config":{"etiqueta":"fn","idea":"Calling a function puts its frame on top of the stack. When it ends, the frame goes away and leaves the result.","titulo":"Three grades and an average"}}
```

The program starts at `main`, even though it's written later. On line 6 it is left **on hold** and the frame of `average` appears, with its three parameters already filled in. `m` doesn't exist yet: its value is being calculated.

When `average` ends, its whole frame disappears, and `main` goes on from where it left off, with the result in its hand.

### 2 · One semicolon too many

A single character changes what a function returns.

```rust
fn double(n: i32) -> i32 {
    n * 2;
}

fn main() {
    println!("{}", double(21));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/05-funciones-2.json","config":{"etiqueta":"E0308","idea":"The signature is a promise. If the body doesn't keep it, the program doesn't compile.","titulo":"A broken promise"}}
```

With the `;`, line 2 calculates the double and throws it away. The function gets to the end empty-handed, and in Rust that “nothing” has a type too: it's written `()`. The compiler even gives you the solution: `remove this semicolon to return this value`.

A function that doesn't have to return anything, like `main`, is written without the `->`.

:::{note} Why the types are mandatory
Inside a function, Rust infers almost every type. In the signature, never: it's a **contract** between whoever writes it and whoever calls it, and both of them have to be able to read it. In return, if someone doesn't keep it, the error points to exactly who failed.
:::

### 3 · Writing it just once

In the previous chapter, we were copying the same `if` in several places. There is no need anymore.

```rust
fn passes(grade: i32) -> bool {
    grade >= 5
}

fn main() {
    if passes(7) {
        println!("Ana passes");
    }
    if passes(4) {
        println!("Luis passes");
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/05-funciones-3.json","config":{"etiqueta":"fn … -> bool","idea":"Each call gets a brand-new frame of its own. The rule is written in just one place.","titulo":"Who passes?"}}
```

If tomorrow the passing score goes up to 6, you change **one line**. And there is another advantage: `if passes(7)` reads almost like a sentence.

### 4 · Dictating a number

:::{tip} Predict
The function changes its `n`. What will the `n` in `main` be afterward?
:::

```rust
fn add_one(mut n: i32) {
    n += 1;
    println!("Inside: {n}");
}

fn main() {
    let n = 5;
    add_one(n);
    println!("Outside: {n}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/05-funciones-4.json","config":{"etiqueta":"copy","idea":"When you make the call, the number is copied into the new frame. From then on they are two different variables.","titulo":"Two notepads"}}
```

They have the same name, but they are **two variables**, in two frames and at two different addresses. It's like dictating a number over the phone: Luis writes it down on his notepad, and if he crosses it out later, nothing changes on yours.

For the same reason, a function can't use another one's variables. If `add_one` needs a piece of data, you have to pass it in.

### 5 · Calls on hold

```rust
fn square(x: i32) -> i32 {
    x * x
}

fn sum_of_squares(a: i32, b: i32) -> i32 {
    let s = square(a);
    let t = square(b);
    s + t
}

fn main() {
    let r = sum_of_squares(3, 4);
    println!("{r}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/05-funciones-5.json","config":{"etiqueta":"the stack","idea":"At the very top is whoever is talking; the others are waiting. The last one to arrive is the first one to leave.","titulo":"Three frames"}}
```

While `square` works, `sum_of_squares` and `main` wait, like Luis and you. Each frame remembers which line it was on. And that's why it's called a **stack**: it's like a stack of plates, where you only add and remove at the top.

### 6 · Leaving early: `return`

Sometimes the answer is known right away. **`return`** ends the function at that point, even if there are lines left.

```rust
fn ticket(age: i32) -> i32 {
    if age < 4 {
        return 0;
    }
    if age < 18 {
        return 5;
    }
    10
}

fn main() {
    let price = ticket(12);
    println!("{price} euros");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/05-funciones-6.json","config":{"etiqueta":"return","idea":"return gives the result and ends the function on the spot.","titulo":"The price of a ticket"}}
```

Line 8 doesn't run: at 12 years old, the function has already left on line 6. In Rust, `return` is kept for this, for leaving early; at the end of the function the expression is enough.

### 7 · Returning two things

Sharing 17 candies among 5 people has two answers: how many each one gets and how many are left over. A function can return both together, between parentheses. This is called a **tuple**.

```rust
fn share(total: i32, people: i32) -> (i32, i32) {
    (total / people, total % people)
}

fn main() {
    let (each, left) = share(17, 5);
    println!("{each} each, with {left} left over");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/05-funciones-7.json","config":{"etiqueta":"tuple","idea":"A tuple is a package of values. When you receive it, you can open it and give each one a name.","titulo":"Two answers"}}
```

::::{div}
:class: afondo
### 8 · A function that calls itself

The factorial of 3 is 3 · 2 · 1 = 6. Seen another way, it's 3 times the factorial of 2. And the factorial of 2 is 2 times the factorial of 1. And so on down to the factorial of 0, which is 1.

```rust
fn factorial(n: u32) -> u32 {
    if n == 0 {
        1
    } else {
        n * factorial(n - 1)
    }
}

fn main() {
    let f = factorial(3);
    println!("{f}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/05-funciones-8.json","config":{"etiqueta":"recursion","idea":"Each call has its own frame and its own n. They pile up until they reach the easy case, and then they close one by one.","titulo":"The factorial of 3"}}
```

That is **recursion**. There is no magic to it: it's four ordinary calls to the same function, each with its own notepad. Two things are needed: an **easy case**, which is answered without calling anyone (`n == 0`), and for each call to get **closer** to it (`n - 1`).

### 9 · When the stack runs out

The stack isn't infinite: on Linux, the one for `main` takes up about 8 MB. This function calls itself `n` times:

```text
fn go_down(n: u64) -> u64 {
    if n == 0 { 0 } else { 1 + go_down(n - 1) }
}
```

`go_down(10_000)` gives 10000 without any trouble. With `go_down(10_000_000)`, the frames no longer fit:

```text
thread 'main' has overflowed its stack
fatal runtime error: stack overflow, aborting
```

It's the famous **stack overflow**. It isn't a panic: the program stops dead. With `rustc -O`, this program does finish, because the optimizer notices that the recursion can be done by going around in a loop. But that's a favor, not a promise: to go around ten million times, use a loop.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Writing it | `fn double(n: i32) -> i32 { n * 2 }` | `int twice(int n) { return n * 2; }` | `def double(n): return n * 2` |
| Types in the signature? | Mandatory | Mandatory | Optional, and nobody checks them |
| Forgetting to return | Doesn't compile | Compiles, and can return anything | Returns `None` |
| Using it before writing it | Yes | You have to declare it first | Yes, if it already exists when it's called |
| Returning two things | A tuple | With a `struct` or with pointers | A tuple |
| Endless recursion | Crashes: *stack overflow* | Crashes: segmentation fault | `RecursionError` |

Checked with Rust 1.100, GCC 13 and Python 3.13. In C the function is called `twice` because `double` is the name of a type there.
:::

## Connections

- In math, $f(x) = 2x$ says the same as `double`: a number goes in, another comes out. And `sum_of_squares` is a composition: functions inside other functions.
- The factorial has always been defined this way: $0! = 1$ and $n! = n \cdot (n-1)!$. The program is the definition, translated.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/chapters/functions","texto":"The same stack, with your fingers keeping the place in a cookbook. And prototypes, for declaring a function before writing it."},
{"libro":"julia","ruta":"/chapters/functions","texto":"There, the types in the signature are optional, and the same function can have many versions."},
{"libro":"haskell","ruta":"/capitulos/recursion","texto":"Everything is a function and there are no loops: the recursion in section 8 does all the work."},
{"libro":"go","ruta":"/capitulos/funciones","texto":"Returning two things is normal: the result and, if something went wrong, the error."}
]}
```

## What is still missing

So far, calling a function has been like dictating a number over the phone: each person keeps their own copy, and everyone is happy.

But what if what you have to pass on is a whole book? Copying it by hand would be painfully slow. And if instead of copying it you lend it, now the two of you have it: who puts it away at the end? What if each of you thinks it's up to the other, or you both throw it away?

Rust's answer is the idea that made it famous: each thing has **exactly one owner**.

## Exercises

1. **Mystery.** What does this program print? What name would you give the function?

   ```text
   fn mystery(a: i32, b: i32) -> i32 {
       if a > b { a } else { b }
   }

   fn main() {
       println!("{}", mystery(3, 8));
       println!("{}", mystery(mystery(4, 1), 2));
   }
   ```

2. **Degrees.** To go from degrees Celsius to Fahrenheit you multiply by 1.8 and add 32. Write the function `fahrenheit` and use it to convert 25 °C.

3. **The contract.** With `fn double(n: i32) -> i32`, none of these lines compiles. Which part of the contract does each one break? (a) `double(2.5)`; (b) `double(2, 3)`; (c) `let x: f64 = double(2);`.

4. **Draw the stack.** What does this program print? How many frames are there at most at the same time?

   ```text
   fn c() {
       println!("c");
   }

   fn b() {
       c();
       println!("b");
   }

   fn a() {
       c();
       b();
       println!("a");
   }

   fn main() {
       a();
   }
   ```

5. **Primes.** Write `fn is_prime(n: u32) -> bool`. Hint: try dividing it by 2, 3, 4… and, as soon as one of them divides it evenly, leave with `return false`. Then print the primes up to 30.

6. **A lost variable.** Why doesn't it compile? Fix it without touching `double`.

   ```text
   fn double(n: i32) -> i32 {
       let r = n * 2;
       r
   }

   fn main() {
       double(21);
       println!("{r}");
   }
   ```

::::{div}
:class: afondo
7. **Fibonacci.** In the sequence 0, 1, 1, 2, 3, 5, 8…, each number is the sum of the two before it. Write `fib(n)` with recursion. What is `fib(10)`? And how many calls does it take to calculate `fib(5)`?

8. **Euclid.** The greatest common divisor of $a$ and $b$ is the same as the greatest common divisor of $b$ and the remainder of dividing $a$ by $b$. When $b$ is 0, the answer is $a$. Write `gcd` with recursion and use it to calculate the one for 48 and 18.
::::

## Answers

1. It prints 8 and 4. It gives the larger of the two, so `larger` or `maximum`. In the second call the inner one is done first, which gives 4, and then `mystery(4, 2)`.
2. 25 °C is 77 °F:

   ```text
   fn fahrenheit(c: f64) -> f64 {
       c * 1.8 + 32.0
   }

   fn main() {
       println!("{}", fahrenheit(25.0));
   }
   ```

3. (a) The type of the parameter: it asks for an integer and gets a number with decimals (E0308). (b) How many pieces of data: it asks for one and gets two (E0061). (c) The type of the result: it returns an `i32`, and you want to store it as an `f64` (E0308).
4. It prints `c`, `c`, `b`, `a`, each on its own line. There are four frames at most: `main`, `a`, `b` and `c`, when `b` calls `c`.
5. 2, 3, 5, 7, 11, 13, 17, 19, 23 and 29:

   ```text
   fn is_prime(n: u32) -> bool {
       if n < 2 {
           return false;
       }
       for d in 2..n {
           if n % d == 0 {
               return false;
           }
       }
       true
   }

   fn main() {
       for n in 1..=30 {
           if is_prime(n) {
               println!("{n}");
           }
       }
   }
   ```

6. `r` lives in the frame of `double`, and `main` can't see it: `cannot find value r in this scope` (E0425). You have to store what it returns: `let r = double(21);`.

::::{div}
:class: afondo
7. `fib(10)` is 55. `fib(5)` takes 15 calls, because many calculations are repeated; `fib(40)` takes more than 300 million.

   ```text
   fn fib(n: u32) -> u32 {
       if n < 2 { n } else { fib(n - 1) + fib(n - 2) }
   }
   ```

8. The greatest common divisor of 48 and 18 is 6:

   ```text
   fn gcd(a: u32, b: u32) -> u32 {
       if b == 0 { a } else { gcd(b, a % b) }
   }
   ```
::::
