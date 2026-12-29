---
title: "enum and match"
subtitle: One thing or the other
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

At a mail center there is a machine that sorts packages. Each package has **a label**: letter, fragile or urgent. The machine reads it and sends it down its chute.

The day the mail service invents a new label, another chute has to be installed. And the worst that can happen is that nobody remembers: the first package with that label gets to the machine, and the machine doesn't know what to do with it.

Now imagine a machine that **won't start if a chute is missing**.

## The question

A `struct` says “and”: a student has a name **and** a grade. But a traffic light is red, yellow **or** green. What type is that?

You could use a number: 0, 1 and 2. But what color is 7? Any part of the program could write it, and nobody would complain.

## The idea

An **`enum`** (short for *enumeration*) is the complete list of the possible labels. Each one is called a **variant**.

```text
enum TrafficLight {
    Red,
    Yellow,
    Green,
}
```

A `TrafficLight` is always **one** of the three, and never anything else. There is no 7.

And the machine is **`match`**, which you already know from chapter 4: it looks at the label and takes the matching chute. If any chute is missing, the program doesn't compile.

## Building it

### 1 · A closed list

:::{tip} Predict
How many bytes does it take to store a color, if there are only three?
:::

```rust
enum TrafficLight {
    Red,
    Yellow,
    Green,
}

fn main() {
    for light in [TrafficLight::Red, TrafficLight::Yellow, TrafficLight::Green] {
        match light {
            TrafficLight::Red => println!("Stop"),
            TrafficLight::Yellow => println!("Careful"),
            TrafficLight::Green => println!("Go"),
        }
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/11-enum-1.json","config":{"etiqueta":"enum","idea":"On each pass, the light is one of the three. match looks at which one, and goes straight to its line.","titulo":"The three colors"}}
```

One. Internally, the label is indeed a number: `00`, `01` or `02`. But that stays between the compiler and memory. You write `TrafficLight::Red`, with `::`, which you can read as “the traffic light's red”.

### 2 · The missing chute

Now there are traffic lights that can be off. The variant gets added and… the rest gets forgotten:

```rust
enum TrafficLight {
    Red,
    Yellow,
    Green,
    Off,
}

fn main() {
    let light = TrafficLight::Off;
    match light {
        TrafficLight::Red => println!("Stop"),
        TrafficLight::Yellow => println!("Careful"),
        TrafficLight::Green => println!("Go"),
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/11-enum-2.json","config":{"etiqueta":"E0004","idea":"The compiler goes through the variants one by one and checks that they all have their chute.","titulo":"The machine won't start"}}
```

It won't start. And even better: if your program has twenty `match`es on a traffic light, the compiler gives you the list of **all** the ones that need fixing. Adding a variant is no longer scary.

That's why, with an `enum` of your own, it pays to think twice before writing `_ =>` (“any other”). It's a chute for everything else, and the labels you invent tomorrow will go down it too, without telling you.

### 3 · Labels with something inside

You can pay in cash, with a card from some bank or from a phone with its number. Each option carries **different data**, and an `enum` can store it:

```rust
enum Payment {
    Cash,
    Card(String),
    Phone(u32),
}

fn main() {
    let visa = String::from("Visa");
    let payments = [Payment::Cash, Payment::Card(visa), Payment::Phone(600)];
    for p in &payments {
        match p {
            Payment::Cash => println!("In cash"),
            Payment::Card(bank) => {
                println!("With a {bank}");
            }
            Payment::Phone(number) => {
                println!("From {number}");
            }
        }
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/11-enum-3.json","config":{"etiqueta":"Card(bank)","idea":"match does two things at once: it looks at the label and opens the package.","titulo":"Three ways to pay"}}
```

Look at what `Payment::Card(bank)` does. It asks whether the payment is a card and, if it is, it gives the name `bank` to what it has inside. That way of writing the question is called a **pattern**.

And notice something else: the three payments are very different, but they are of the same type, `Payment`. That's why they fit in an array.

### 4 · Ask first

What if you already know it's a card? Can't you go straight to the bank, as in a `struct`?

```rust
enum Payment {
    Cash,
    Card(String),
}

fn main() {
    let p = Payment::Card(String::from("Visa"));
    println!("{}", p.0);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/11-enum-4.json","config":{"etiqueta":"E0609","idea":"You know it's a card. The type only says it's a payment.","titulo":"Without opening the label"}}
```

No. A `Payment` could be in cash, and then there is no bank. The only way to get to the data is to **ask about the label first**. So reading the bank of a cash payment isn't a mistake you have to remember not to make: it's something that **can't be written**.

### 5 · How much it takes up

:::{tip} Predict
An `f64` takes up 8 bytes. How much will a circle take up, which has one? What about a rectangle, which has two?
:::

```rust
enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r) => 3.14 * r * r,
            Shape::Rectangle(a, b) => a * b,
        }
    }
}

fn main() {
    let wheel = Shape::Circle(1.0);
    let field = Shape::Rectangle(3.0, 4.0);
    let one = wheel.area();
    let other = field.area();
    println!("{one} and {other}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/11-enum-5.json","config":{"etiqueta":"24 bytes","idea":"In front, the label. After it, room for the largest option.","titulo":"Two shapes in identical boxes"}}
```

Both take up 24: eight for the label and sixteen for the data. All shapes have to be the same size, because the compiler sets the room aside **before** knowing which one it will be. So it sets aside enough for the largest, and the circle has eight bytes left over.

Along the way you've seen that an `enum` has methods too, and that `match` is an expression: the result of `area` is the result of the chosen chute.

### 6 · I only care about one

Sometimes only one of the options matters. Writing a whole `match` for that gets tiring, and there is a shortcut, **`if let`**: “if it's this, call it that”.

```rust
enum Mailbox {
    Empty,
    Letter(String),
}

fn main() {
    let mut mailbox = Mailbox::Letter(String::from("Hello"));
    if let Mailbox::Letter(text) = mailbox {
        let letters = text.len();
        println!("I've read “{text}”: {letters} letters");
    }
    mailbox = Mailbox::Empty;
    match mailbox {
        Mailbox::Empty => println!("Nothing left"),
        Mailbox::Letter(_) => println!("There's another letter"),
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/11-enum-6.json","config":{"etiqueta":"if let","idea":"If there is a letter, take it out and call it text. The letter changes owners.","titulo":"Emptying the mailbox"}}
```

Did you see step 3? The letter **moves**. Taking something out of a package is like taking a field out of a `struct`: if what's inside isn't copied, it changes owners. The mailbox is left half empty, and until it gets another value, on line 12, it can't be used.

If you only want to look, the solution is the one from chapter 7, a visitor: `if let Mailbox::Letter(text) = &mailbox`. That's what the `for p in &payments` in section 3 was doing.

### 7 · From one state to another

With an `enum` and a method you can describe anything that goes through **states**: an order, a game, a traffic light.

```rust
#[derive(Debug)]
enum TrafficLight {
    Red,
    Yellow,
    Green,
}

impl TrafficLight {
    fn next(self) -> TrafficLight {
        match self {
            TrafficLight::Red => TrafficLight::Green,
            TrafficLight::Green => TrafficLight::Yellow,
            TrafficLight::Yellow => TrafficLight::Red,
        }
    }
}

fn main() {
    let mut light = TrafficLight::Red;
    for _ in 0..3 {
        light = light.next();
        println!("{light:?}");
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/11-enum-7.json","config":{"etiqueta":"states","idea":"One color goes in and the one that comes next comes out. All the rules fit in three lines.","titulo":"A traffic light that works"}}
```

The `self` without `&` is no accident. The method takes the old color and returns the new one, so nobody can keep using the old one by mistake.

::::{div}
:class: afondo
### 8 · Patterns in more detail

A pattern can hold quite a bit more than a variant.

With **`if`** you add another condition, which is called a **guard**:

```text
match shape {
    Shape::Rectangle(a, b) if a == b => println!("A square"),
    Shape::Rectangle(..) => println!("A rectangle"),
    Shape::Circle(_) => println!("A circle"),
}
```

The `_` says “there is a piece of data here, but I don't want it”, and `..` says “I don't want any of them”. Guards don't count toward covering all the cases: the compiler doesn't know whether they will ever be met, so the second `Rectangle` is mandatory.

Variants can also have fields with names, like a `struct`, and the pattern gets them by name:

```text
enum Payment {
    Cash,
    Card { bank: String, installments: u8 },
}

match &p {
    Payment::Card { bank, installments: 1 } => println!("{bank}, all at once"),
    Payment::Card { bank, installments } => println!("{bank}, in {installments} installments"),
    Payment::Cash => println!("In cash"),
}
```

And **`let … else`** is the opposite of `if let`. If it fits, you go on with the data in your hand; if not, you have to leave: with `return`, with `break` or with `panic!`.

```text
let Payment::Card(bank) = p else {
    println!("Cards only");
    return;
};
println!("Paid with {bank}");
```

### 9 · The hidden label

Go back to section 6. A `Mailbox` takes up 24 bytes, the same as the `String` it has inside. When it's empty it shows a label, `ff ff ff…`; but with a letter it says “tucked in among the data”. Where is it?

In the capacity. The capacity of a `String` is an 8-byte number that never goes over half of what fits in them. So the compiler takes advantage of the **impossible values**: if there is an absurd number there, it isn't a letter, it's an empty mailbox. The label comes for free.

The compiler can't always do this. It couldn't in `Shape`: in an `f64`, any combination of bytes is allowed.

### 10 · The Russian doll

Can an `enum` have itself inside? It looks like the natural way to make a list: either it's over, or it's a number and, after it, **another list**.

```rust
enum List {
    End,
    Node(i32, List),
}

fn main() {
    let empty = List::End;
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/11-enum-8.json","config":{"etiqueta":"E0072","idea":"To know how big a List is, you have to know how big a List is.","titulo":"A box inside a box"}}
```

The compiler sets aside room for the largest option, which contains another `List`, which contains another… It never ends. The solution is to store not the next list itself but **its address**, which always takes up 8 bytes. You do that with `Box`, in chapter 16.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| One of several | `enum` | `enum`, which are numbers | `class TrafficLight(Enum)` |
| A value that isn't on the list | Can't be written | Compiles: `light = 7` | `ValueError` when it runs |
| Each one with its own data | The same `enum` | A `struct` with an `enum` and a `union`, by hand | A class for each one |
| Choosing | `match` | `switch`, with a `break` in each case | `match` (since Python 3.10) |
| Forgetting a case | Doesn't compile | Compiles; warns with `-Wall` | Does nothing, and doesn't warn |
| Reading another option's data | Doesn't compile | Reads meaningless bytes | `AttributeError` when it runs |

Checked with Rust 1.100, GCC 13 and Python 3.13.
:::

## Connections

- **Telephones.** On January 15, 1990, AT&T's long-distance network, which carried more than 70% of those calls in the United States, collapsed. The cause was [a misplaced `break` inside a `switch`](https://users.csc.calpoly.edu/~jdalbey/SWE/Papers/att_collapse), in a program written in C: it skipped a few lines that had to run. A `match` doesn't need any `break`: each case ends where it ends.
- **Math.** A `struct` **multiplies** and an `enum` **adds**. With a `bool` (2 values) and a `TrafficLight` (3), a `struct` that has both has $2 \times 3 = 6$ possible values; an `enum` that has one or the other has $2 + 3 = 5$. It's the Cartesian product versus the disjoint union, and that's why they are called **product types** and **sum types**.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/chapters/struct","texto":"A `union` also stores one thing or the other in the same place. But it has no label: remembering which one is up to you."},
{"libro":"haskell","ruta":"/capitulos/data","texto":"This is where the idea comes from. There almost every type is a sum or a product, and almost everything is done with patterns."},
{"libro":"cpp","ruta":"/chapters/optional","texto":"`std::variant` does the same thing, and it arrived many years after the language."},
{"libro":"go","ruta":"/capitulos/interfaces#id-6-opciones-numeradas-iota","texto":"It has no sum types. The options are numbered with `iota`, and the compiler doesn't warn you if one is missing."}
]}
```

## What is still missing

There is one “or” that comes up in every program. You look for a contact in your address book: **it's there or it isn't**. You turn a string into a number: **it can be done or it can't**.

In many languages, this is solved by returning a special value, “nothing”, and trusting that whoever receives it remembers to check. With what you know now, how would you do it, so that **nobody can forget**?

## Exercises

1. **Compass.** Write an `enum Direction` with the four points of the compass and a method `opposite(self) -> Direction`. Print the opposite of north to the terminal.

2. **It won't start.** What does the compiler say and how do you fix it?

   ```text
   enum Size { S, M, L }

   fn price(t: Size) -> u32 {
       match t {
           Size::S => 10,
           Size::M => 12,
       }
   }
   ```

3. **`struct` or `enum`?** (a) A date: day, month and year. (b) The suit of a playing card. (c) The result of an exam: passed, with a grade, or not taken. (d) A postal address.

4. **The perimeter.** Add a method `perimeter(&self) -> f64` to `Shape`. What does it give for the wheel of radius 1 and what for the 3 by 4 field?

5. **Counting.** How many different values can each one have?

   ```text
   enum TrafficLight { Red, Yellow, Green }

   struct A { light: TrafficLight, on: bool }
   enum B { Color(TrafficLight), State(bool) }
   struct C { left: TrafficLight, right: TrafficLight }
   ```

6. **Reading twice.** This program doesn't compile. Why? Fix it by adding **just one character**.

   ```text
   enum Mailbox { Empty, Letter(String) }

   fn main() {
       let mailbox = Mailbox::Letter(String::from("Hello"));
       if let Mailbox::Letter(text) = mailbox {
           println!("{text}");
       }
       if let Mailbox::Empty = mailbox {
           println!("There's nothing");
       }
   }
   ```

::::{div}
:class: afondo
7. **A calculator.** Write an `enum Operation` with four variants, `Add`, `Subtract`, `Half` and `Double`. The first two carry two `f64`s, and the others carry one. Give it a method `calculate(&self) -> f64` and call it in a loop over an array of four operations.

8. **Measuring.** With `size_of` you can ask how much a type takes up. What does each one give? In which one is the label hidden?

   ```text
   enum W { Yes, No }
   enum X { Small(u8), Big(u64) }
   enum Y { Nothing, Byte(u8) }
   enum Z { Nothing, Text(String) }
   ```
::::

## Answers

1. It prints `South`:

   ```text
   #[derive(Debug)]
   enum Direction {
       North,
       South,
       East,
       West,
   }

   impl Direction {
       fn opposite(self) -> Direction {
           match self {
               Direction::North => Direction::South,
               Direction::South => Direction::North,
               Direction::East => Direction::West,
               Direction::West => Direction::East,
           }
       }
   }

   fn main() {
       println!("{:?}", Direction::North.opposite());
   }
   ```

2. An E0004: `Size::L` has no chute. You fix it by adding `Size::L => 14,`. A `_ => 14` compiles too, but the day there is a size XL it will cost 14 without anyone having decided it.
3. (a) `struct`: it has a day **and** a month **and** a year. (b) `enum`: it's one of the four. (c) `enum`, with a piece of data in one of the variants: `Passed(f64)` and `NotTaken`. (d) `struct`: street **and** number **and** city.
4. 6.28 and 14:

   ```text
   fn perimeter(&self) -> f64 {
       match self {
           Shape::Circle(r) => 2.0 * 3.14 * r,
           Shape::Rectangle(a, b) => 2.0 * (a + b),
       }
   }
   ```

5. `A`, $3 \times 2 = 6$. `B`, $3 + 2 = 5$. `C`, $3 \times 3 = 9$.
6. The first `if let` takes the letter out of the mailbox, moves it to `text`, and when you look at the mailbox again it's already half empty (E0382). One `&` is enough: `if let Mailbox::Letter(text) = &mailbox`.

::::{div}
:class: afondo
7. It prints 5, 1, 4 and 10:

   ```text
   enum Operation {
       Add(f64, f64),
       Subtract(f64, f64),
       Half(f64),
       Double(f64),
   }

   impl Operation {
       fn calculate(&self) -> f64 {
           match self {
               Operation::Add(a, b) => a + b,
               Operation::Subtract(a, b) => a - b,
               Operation::Half(a) => a / 2.0,
               Operation::Double(a) => a * 2.0,
           }
       }
   }

   fn main() {
       let list = [
           Operation::Add(3.0, 2.0),
           Operation::Subtract(3.0, 2.0),
           Operation::Half(8.0),
           Operation::Double(5.0),
       ];
       for op in &list {
           println!("{}", op.calculate());
       }
   }
   ```

8. `W`, 1: only the label. `X`, 16: eight for the `u64` and eight for the label, which needs one byte and drags a gap of seven along with it. `Y`, 2. `Z`, 24, the same as a `String`: that's where it's hidden, in the capacity.
::::
