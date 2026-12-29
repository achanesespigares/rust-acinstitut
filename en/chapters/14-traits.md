---
title: "Traits and generics"
subtitle: One function for many types
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

A delivery company posts an ad: “Driver wanted. **Driver's license required**”.

It doesn't say whether they have to be tall or short, local or from somewhere else. The company doesn't care who it is; it only cares about **what they know how to do**. And it doesn't have to test anyone: if you bring the license, it means someone has already checked that you can drive.

## The question

A function that says which of two integers is the larger is easy. But if you want it for decimals, you have to write it again. And yet again for strings:

```text
fn larger_integer(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
fn larger_decimal(a: f64, b: f64) -> f64 { if a > b { a } else { b } }
fn larger_string<'a>(a: &'a str, b: &'a str) -> &'a str { if a > b { a } else { b } }
```

These are three copies of the same idea. Can you write it **just once**?

## The idea

Yes, with two pieces that go together.

A **generic** is a type yet to be decided: instead of `i32` you write **`T`**, “whatever it is”. It's the job in the ad, which doesn't have a name on it yet.

A **trait** is the license: a list of things that a type **knows how to do**. Comparing, adding, printing itself to the terminal…

And the function's signature is the ad: `fn larger<T: PartialOrd>` is read “type `T` wanted; must know how to compare itself”.

## Building it

### 1 · Just any type

:::{tip} Predict
`i32` is changed to `T` everywhere. Will it compile?
:::

```rust
fn larger<T>(a: T, b: T) -> T {
    if a > b {
        a
    } else {
        b
    }
}

fn main() {
    println!("{}", larger(7, 9));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/14-traits-1.json","config":{"etiqueta":"E0369","idea":"If T can be anything, it can also be something that doesn't know how to compare itself.","titulo":"Anyone wanted","traduce":{"T":"all that's known about this is that it's of some type `T`, whatever it is","binary operation `>` cannot be applied to type `T`":"there is no known way to do `>` with a type `T`"}}}
```

No. The `<T>` after the name is what declares the generic: “in this function there is a type `T`”. But the ad doesn't ask for anything, and anyone could apply. Which is larger, a student or a traffic light?

### 2 · Asking for the license

The one you need in order to use `>` and `<` is called **`PartialOrd`**:

```rust
fn larger<T: PartialOrd>(a: T, b: T) -> T {
    if a > b {
        a
    } else {
        b
    }
}

fn main() {
    let one = larger(7, 9);
    let other = larger("sun", "sea");
    println!("{one} {other}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/14-traits-2.json","config":{"etiqueta":"T: PartialOrd","idea":"The same function, with integers and with strings. Look at the name it has in each call.","titulo":"Must know how to compare"}}
```

Integers come with the license and so do strings: they are compared as in a dictionary. And look at the frames: the first time it's called `larger<i32>`, and the second time it's called `larger<&str>`. **They are two different functions.** The compiler has written the copies for you.

### 3 · Inventing a license

You can invent traits too. It takes three steps: saying what has to be known, showing who knows it and asking for it.

```rust
trait Shape {
    fn area(&self) -> f64;
}

struct Square {
    side: f64,
}

struct Circle {
    radius: f64,
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.14 * self.radius * self.radius
    }
}

fn cans<T: Shape>(f: &T) -> f64 {
    f.area() / 8.0
}

fn main() {
    let floor = Square { side: 4.0 };
    let table = Circle { radius: 2.0 };
    let a = cans(&floor);
    let b = cans(&table);
    println!("{a} and {b} cans of paint");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/14-traits-3.json","config":{"etiqueta":"impl … for","idea":"cans doesn't know what shape it is. It only knows that it can be asked for its area.","titulo":"Painting anything"}}
```

1. **`trait Shape`** is the exam: to have this license you have to know how to say your area.
2. **`impl Shape for Square`** is passing it: this is how a square calculates it.
3. **`T: Shape`** is asking for it.

`cans` is written for any shape. If you invent the triangle tomorrow, you give it the license and it works, without touching a single line of `cans`.

For simple cases there is a shorter way of asking for it: `fn cans(f: &impl Shape) -> f64`. It means the same thing.

### 4 · No license

```rust
trait Shape {
    fn area(&self) -> f64;
}

struct Line {
    length: f64,
}

fn cans<T: Shape>(f: &T) -> f64 {
    f.area() / 8.0
}

fn main() {
    let line = Line { length: 3.0 };
    println!("{}", cans(&line));
    println!("{}", line.length);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/14-traits-4.json","config":{"etiqueta":"E0277","idea":"Looking like one isn't enough. Someone has to have written the impl.","titulo":"A line isn't a shape"}}
```

Error E0277 has already come up several times in this book. Now you know how to read it: **this type is missing a license**.

### 5 · What comes standard

A trait can come with some methods ready-made. Whoever gets the license has them for free, and can change them if they want:

```rust
trait Greet {
    fn name(&self) -> String;

    fn greet(&self) {
        println!("Hello, I'm {}", self.name());
    }
}

struct Person;
struct Robot;

impl Greet for Person {
    fn name(&self) -> String {
        String::from("Ana")
    }
}

impl Greet for Robot {
    fn name(&self) -> String {
        String::from("R2")
    }

    fn greet(&self) {
        println!("Beep beep");
    }
}

fn main() {
    Person.greet();
    Robot.greet();
    println!("{}", Robot.name());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/14-traits-5.json","config":{"etiqueta":"comes standard","idea":"The person uses the greeting that comes with the license. The robot has written its own.","titulo":"Two ways to say hello"}}
```

`name` is mandatory: nothing comes written for it. `greet` isn't. (And yes, a `struct` can have no fields at all: it takes up zero bytes.)

### 6 · The everyday licenses

Rust comes with many, and you've been using them all through the book:

| License | What its holder knows how to do | You've seen it in |
|---|---|---|
| `Debug` | Print itself with `{:?}` | Chapter 9 |
| `Display` | Print itself with `{}` | Everywhere |
| `Clone` | Copy itself with `.clone()` | Chapter 6 |
| `Copy` | Copy itself on its own, without moving | Chapter 6 |
| `PartialEq` | Compare itself with `==` | Chapter 4 |
| `PartialOrd` | Compare itself with `<` and `>` | Chapter 4 |
| `From` | Be made from something else | `String::from` |

You can get almost all of them with `#[derive(…)]`, which is like a **driving school** that gets you the license without your having to study. But not `Display`. How do you want a student to look? Only you know that:

```rust
use std::fmt;

struct Student {
    name: String,
    grade: f64,
}

impl fmt::Display for Student {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} ({})", self.name, self.grade)
    }
}

fn main() {
    let ana = Student { name: String::from("Ana"), grade: 8.5 };
    println!("{ana}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/14-traits-6.json","config":{"etiqueta":"Display","idea":"When it gets to the {}, println! calls your function and lets it write.","titulo":"A student who introduces herself"}}
```

The first line of the method is always the same; you copy it and that's it. `write!` is like `println!`, but instead of printing to the terminal it writes to `f`, which is where it has been told to.

### 7 · Even addition

What is `a + b`? For Rust, a method. The `+` sign calls `add`, from the trait **`Add`**, and whoever has that license can be added:

```rust
use std::ops::Add;

struct Point {
    x: i32,
    y: i32,
}

impl Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point { x: self.x + other.x, y: self.y + other.y }
    }
}

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = Point { x: 10, y: 20 };
    let c = a + b;
    println!("({}, {})", c.x, c.y);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/14-traits-7.json","config":{"etiqueta":"Add","idea":"The + on line 19 is a call to a function like any other.","titulo":"Adding two points"}}
```

The line `type Output` says what type the result is. It could be another one: subtracting two dates doesn't give a date, but a number of days.

### 8 · The license that `f64` is missing

This solves the mystery from the previous chapter. A decimal number can't be the key of a `HashMap`. And you can't sort a list of decimals with `sort` either:

```rust
fn main() {
    let mut grades = vec![7.5, 9.0, 5.0];
    grades.sort();
    println!("{grades:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/14-traits-8.json","config":{"etiqueta":"E0277","idea":"sort asks for a more demanding license than PartialOrd: Ord, for those who can always decide.","titulo":"Three unsorted grades"}}
```

The culprit is a very strange value, `NaN` (“not a number”), which is what you get, for example, from `0.0 / 0.0`. `NaN` **isn't equal to anything, not even to itself**, and it isn't larger or smaller than anything either. Where would it go in a sorted list?

That's why there are two licenses. **`PartialOrd`** is “I know how to compare, almost always”, and **`Ord`** is “always”. The same goes for `PartialEq` and `Eq`. `f64` only gets the first of each pair.

If you know there isn't any `NaN`, you sort like this: `grades.sort_by(f64::total_cmp)`.

::::{div}
:class: afondo
### 9 · What a generic costs

Nothing. In section 2, the compiler wrote two functions, `larger<i32>` and `larger<&str>`, each one tailored to its type. When the program runs, there isn't a trace of the `T` left: it's as fast as if you had written them yourself.

It's called **monomorphization**, “giving it a single form”. The price is paid on the ground: more work for the compiler and a slightly longer program. We'll measure it in chapter 18.

### 10 · A list of different things

With a generic, each call has **one** type. But what about a list with a square **and** a circle? An array has to be all of the same type, and a square and a circle are two different types.

The solution is to store borrows of “something that has the license”, **`&dyn Shape`**:

```rust
trait Shape {
    fn area(&self) -> f64;
}

struct Square {
    side: f64,
}

struct Circle {
    radius: f64,
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.14 * self.radius * self.radius
    }
}

fn main() {
    let floor = Square { side: 4.0 };
    let table = Circle { radius: 2.0 };
    let list: [&dyn Shape; 2] = [&floor, &table];
    for f in list {
        println!("{}", f.area());
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/14-traits-9.json","config":{"etiqueta":"dyn","idea":"A borrow with two addresses: where the shape is and where its methods are.","titulo":"A square and a circle in the same list"}}
```

`dyn` is short for “dynamic”. A `&dyn Shape` takes up 16 bytes: besides the address of the data, it carries the address of a table with the methods of its type. On each pass, the program looks in the table to see which `area` to call. It costs a little more, because it's decided **in the air**.

The rule: generics by default, and `dyn` when you really have to mix.

### 11 · No forging licenses

What if you want `Vec`s to be printed with `{}`? The trait belongs to Rust and so does the type. It won't let you (E0117). To write an `impl`, **one of the two has to be yours**.

It looks like a whim, but it prevents a mess. If your program uses two libraries and each one says how a `Vec` is printed, which one do you listen to?

There is always the solution from chapter 9: a `struct` of your own with the `Vec` inside.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| One function for several types | `fn larger<T: PartialOrd>` | With `void *` and a function pointer, like `qsort` | Any function: types aren't stated |
| Where does it say what it has to know how to do? | In the signature | Nowhere | In the documentation, if someone wrote it |
| Giving it something that doesn't know how | Doesn't compile | Compiles, and anything can happen | `TypeError` when it runs |
| Teaching it to print itself | `impl Display` | A separate function | `__str__` |
| Teaching it to be added | `impl Add` | Can't be done | `__add__` |

Checked with Rust 1.100, GCC 13 and Python 3.13.
:::

## Connections

- **Math.** A **vector space** is any set in which you know how to add and multiply by numbers while following certain rules. Vectors, polynomials and matrices are all examples, and a theorem proved for vector spaces holds for all of them, without repeating it. It's exactly a generic: `fn theorem<T: VectorSpace>`.
- **The fine print.** There is one difference. The compiler checks that you've written the addition, but not that it's associative. The rules of a trait are a **promise** of yours. `f64` doesn't have `Eq` precisely because Rust takes that promise seriously.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"lean","ruta":"/capitulos/ring","texto":"There the rules are checked: to say that something is a ring you have to prove it. And then `ring` works for all of them."},
{"libro":"julia","ruta":"/chapters/multiple-dispatch","texto":"It also chooses the function by the type. But it looks at the types of all the data at once, and doesn't ask for any license."},
{"libro":"haskell","ruta":"/capitulos/clases","texto":"This is where traits come from. They're called type classes, and they were the first."},
{"libro":"go","ruta":"/capitulos/interfaces","texto":"Licenses are handed out on their own: if a type has the methods, it already has the license, without saying so."}
]}
```

## What is still missing

You now know how to write one function for many **types**. Now look at these three:

```text
fn passing(grades: &[i32]) -> Vec<i32>   // the ones that are 5 or more
fn high(grades: &[i32]) -> Vec<i32>      // the ones over 8
fn even(grades: &[i32]) -> Vec<i32>      // the even ones
```

The types are the same. Everything is the same, except **one condition**. Can you write just one function and give it the condition, the way you'd give it a number?

## Exercises

1. **Which license?** For each thing a function does with a `T`, say which trait you have to ask it for: (a) `a > b`; (b) `println!("{a}")`; (c) `a.clone()`; (d) `a == b`; (e) `a + b`.

2. **The smaller one.** Write `smaller`, as a generic, and try it with two integers, two decimals and two `char`s.

3. **A well-printed point.** Make a `struct Point { x: i32, y: i32 }` print with `{}` as `(3, 4)`.

4. **Does it compile?** With the function `larger` from section 2:

   ```text
   (a)  larger(7, 2.5)
   (b)  larger(String::from("sun"), String::from("sea"))
   (c)  larger('a', 'z')
   (d)  larger(Point { x: 1, y: 2 }, Point { x: 3, y: 4 })
   ```

5. **Animals.** Write a `trait Animal` with one mandatory method, `sound`, which returns a `&str`, and another that comes ready-made, `speak`, which prints it twice. Give it to a `Dog` and to a `Cat`.

6. **The driving school.** This program doesn't compile. Fix it by adding **one line**.

   ```text
   struct Point {
       x: i32,
       y: i32,
   }

   fn main() {
       let a = Point { x: 1, y: 2 };
       let b = Point { x: 1, y: 2 };
       println!("{}", a == b);
   }
   ```

::::{div}
:class: afondo
7. **Adding anything.** Write `sum<T>(list: &[T], zero: T) -> T`, which adds up a list of whatever it may be. Which two traits do you need? Hint: one of them is asked for like this, `Add<Output = T>`.

8. **A group.** In math, a group is a set with an operation, an identity element and an inverse for each element. Write a `trait Group` with three methods, `identity() -> Self`, `combine(&self, other: &Self) -> Self` and `inverse(&self) -> Self`, and give it to a `struct Hour(u32)`, the hours on a 12-hour clock. Then write `power`, as a generic, which combines an element with itself `n` times. What time is it if you add five hours, three times? Which part of the definition of a group does the compiler **not** check?
::::

## Answers

1. (a) `PartialOrd`. (b) `Display`. (c) `Clone`. (d) `PartialEq`. (e) `Add`.
2. It gives `3`, `2.5` and `a`:

   ```text
   fn smaller<T: PartialOrd>(a: T, b: T) -> T {
       if a < b {
           a
       } else {
           b
       }
   }

   fn main() {
       println!("{} {} {}", smaller(7, 3), smaller(2.5, 8.0), smaller('a', 'z'));
   }
   ```

3. With `write!`:

   ```text
   use std::fmt;

   struct Point {
       x: i32,
       y: i32,
   }

   impl fmt::Display for Point {
       fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
           write!(f, "({}, {})", self.x, self.y)
       }
   }

   fn main() {
       println!("{}", Point { x: 3, y: 4 });
   }
   ```

4. (a) No: `a` and `b` are both of the same type `T`, and here there is an integer and a decimal (E0308). (b) Yes, and both strings move into the function. (c) Yes. (d) No: `Point` doesn't have `PartialOrd` (E0277).
5. It prints `woof woof` and `meow meow`:

   ```text
   trait Animal {
       fn sound(&self) -> &str;

       fn speak(&self) {
           println!("{0} {0}", self.sound());
       }
   }

   struct Dog;
   struct Cat;

   impl Animal for Dog {
       fn sound(&self) -> &str {
           "woof"
       }
   }

   impl Animal for Cat {
       fn sound(&self) -> &str {
           "meow"
       }
   }

   fn main() {
       Dog.speak();
       Cat.speak();
   }
   ```

6. `Point` is missing `PartialEq` (E0369). The line, above the `struct`, is `#[derive(PartialEq)]`. Two points are equal if all their fields are, and it prints `true`.

::::{div}
:class: afondo
7. `Add`, to add, and `Copy`, to be able to take the numbers out of the list without moving them. It prints `6` and `4`.

   ```text
   use std::ops::Add;

   fn sum<T: Add<Output = T> + Copy>(list: &[T], zero: T) -> T {
       let mut total = zero;
       for x in list {
           total = total + *x;
       }
       total
   }

   fn main() {
       println!("{}", sum(&[1, 2, 3], 0));
       println!("{}", sum(&[1.5, 2.5], 0.0));
   }
   ```

8. It's three o'clock. The compiler doesn't check that the operation is associative, or that the identity and the inverse really are what they claim to be. That's for you to prove.

   ```text
   trait Group {
       fn identity() -> Self;
       fn combine(&self, other: &Self) -> Self;
       fn inverse(&self) -> Self;
   }

   struct Hour(u32);

   impl Group for Hour {
       fn identity() -> Hour {
           Hour(0)
       }

       fn combine(&self, other: &Hour) -> Hour {
           Hour((self.0 + other.0) % 12)
       }

       fn inverse(&self) -> Hour {
           Hour((12 - self.0) % 12)
       }
   }

   fn power<G: Group>(g: &G, n: u32) -> G {
       let mut r = G::identity();
       for _ in 0..n {
           r = r.combine(g);
       }
       r
   }

   fn main() {
       let five = Hour(5);
       println!("{}", power(&five, 3).0);
       println!("{}", five.inverse().0);
   }
   ```
::::
