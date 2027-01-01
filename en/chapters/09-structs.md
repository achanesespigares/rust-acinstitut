---
title: "struct and methods"
subtitle: Your own types
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

A real estate developer is building a hundred identical houses. They don't think them up one at a time: they draw **a blueprint**, which says what rooms there are and what each one is called. The blueprint isn't a house; nobody can live in it. But it's used to build as many as you need, and each one will have its own furniture and its own people.

And there are things you can do with a house: visit it, remodel it, sell it. They're the same for all hundred.

## The question

A student's name is a string, and their grade is a number. They always go together, but they are of different types, and they don't fit in an array. Can you **invent a type** that brings them together?

## The idea

Yes. A **`struct`** is a blueprint: the name of a new type and the list of its **fields**, which are the rooms.

```text
struct Student {
    name: String,
    grade: f64,
}
```

From then on, `Student` is a type like any other. There can be variables of type `Student`, functions that receive one and functions that return one. And it follows the same rules as everything else: it has an owner, it moves and it can be lent.

What you can do with it is written in an **`impl`** block (short for *implementation*). Those are its **methods**.

## Building it

### 1 · The blueprint and the house

:::{tip} Predict
A `String` takes up 24 bytes on the stack and an `f64` takes up 8. How much will `ana` take up?
:::

```rust
struct Student {
    name: String,
    grade: f64,
}

fn main() {
    let ana = Student { name: String::from("Ana"), grade: 8.5 };
    println!("{}'s grade: {}", ana.name, ana.grade);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/09-struct-1.json","config":{"etiqueta":"struct","idea":"A single variable with two fields inside, one after the other.","titulo":"Two pieces of data that travel together"}}
```

32 bytes, the sum. Lines 1 to 4 don't run anything: they are the blueprint. Line 7 builds a house, and you have to say **what goes in each room**. If you forget one, it doesn't compile: `missing field grade` (E0063).

To go into a field you use the dot: `ana.grade` is read “Ana's grade”.

By convention, type names start with a capital letter and variable names with a lowercase one.

### 2 · Changing a field

```rust
struct Student {
    name: String,
    grade: f64,
}

fn main() {
    let mut ana = Student { name: String::from("Ana"), grade: 8.5 };
    ana.grade = 9.0;
    ana.name.push_str(" Ruiz");
    println!("{}: {}", ana.name, ana.grade);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/09-struct-2.json","config":{"etiqueta":"ana.grade = …","idea":"Each field can be changed separately, if the variable is mut.","titulo":"Some remodeling"}}
```

The `mut` belongs **to the whole variable**. You can't say that the grade changes and the name doesn't: either the house can be remodeled or it can't.

### 3 · Lending it

A `struct` is lent like any other data, with `&`:

```rust
struct Student {
    name: String,
    grade: f64,
}

fn passes(a: &Student) -> bool {
    a.grade >= 5.0
}

fn main() {
    let ana = Student { name: String::from("Ana"), grade: 8.5 };
    if passes(&ana) {
        println!("{} passes", ana.name);
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/09-struct-3.json","config":{"etiqueta":"&Student","idea":"The function receives 8 bytes: the address of the house. It doesn't matter how big it is.","titulo":"A visitor"}}
```

Here you can already see the advantage. The function asks for **one** piece of data, not two, and there is no way to pass them in the wrong order. If tomorrow a student also has an age, a group and an email, the signature of `passes` doesn't change.

### 4 · Methods

`passes` only makes sense with students. The natural thing is for it to be part of the type, and that is a **method**:

```rust
struct Student {
    name: String,
    grade: f64,
}

impl Student {
    fn passes(&self) -> bool {
        self.grade >= 5.0
    }

    fn raise(&mut self, points: f64) {
        self.grade += points;
    }
}

fn main() {
    let mut luis = Student { name: String::from("Luis"), grade: 4.5 };
    luis.raise(1.0);
    let ok = luis.passes();
    println!("Does {} pass? {ok}", luis.name);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/09-struct-4.json","config":{"etiqueta":"impl","idea":"self is the student the method is called with. And what goes in front says how it's received.","titulo":"Luis and the missing point"}}
```

They are called with a dot, `luis.passes()`, and inside them the student is always called **`self`**. What goes in front of it is exactly what you learned in chapter 7:

| You write | What it does with the house | Is it still yours afterward? |
|---|---|---|
| `&self` | Visits it | Yes, just as it was |
| `&mut self` | Remodels it | Yes, perhaps changed |
| `self` | Takes it | No |

Just by reading the signature you know what can happen to your data. And you don't need to write the `&` in the call: in `luis.raise(1.0)`, Rust puts in the `&mut` for you.

### 5 · Making students

Inside `impl` there can also be functions **without** `self`. They don't need a student: they create one.

```rust
struct Student {
    name: String,
    grade: f64,
}

impl Student {
    fn new(name: &str) -> Student {
        Student { name: String::from(name), grade: 0.0 }
    }
}

fn main() {
    let ana = Student::new("Ana");
    println!("{}: {}", ana.name, ana.grade);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/09-struct-5.json","config":{"etiqueta":"Student::new","idea":"It's built inside the function and handed over ready-made. Whoever calls becomes the owner.","titulo":"A brand-new house"}}
```

They are called with the name of the type and `::`, because there isn't any student yet to put the dot after. And you already knew this: `String::from` is exactly that, a function of the type `String` that makes one.

Notice the two conventions from chapter 8: to read the name, it asks for a `&str`; to keep it, it turns it into a `String`.

### 6 · A method that takes it

```rust
struct Student {
    name: String,
    grade: f64,
}

impl Student {
    fn diploma(self) -> String {
        self.name
    }
}

fn main() {
    let ana = Student { name: String::from("Ana"), grade: 8.5 };
    println!("{}", ana.grade);
    let text = ana.diploma();
    println!("{text}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/09-struct-6.json","config":{"etiqueta":"self","idea":"Without the &, the method takes the whole house. It keeps what it wants and throws the rest away.","titulo":"A student who graduates"}}
```

With plain `self`, the house is **sold**. `diploma` becomes the owner, takes the name with it and the rest disappears along with its frame. After line 15, `ana` no longer exists, and using it would be an E0382.

It's for things that can only be done once: sending a message, closing a file, ending a game. The compiler guarantees that nobody does it twice.

### 7 · Taking a piece of furniture

What if someone takes out just one field?

:::{tip} Predict
After line 8, can you use `ana.grade`? And `ana.name`?
:::

```rust
struct Student {
    name: String,
    grade: f64,
}

fn main() {
    let ana = Student { name: String::from("Ana"), grade: 8.5 };
    let name = ana.name;
    println!("{name}'s grade: {}", ana.grade);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/09-struct-7.json","config":{"etiqueta":"halfway","idea":"Only one field has moved. The compiler keeps track of each one separately.","titulo":"A house without a sofa"}}
```

`ana.grade`, yes, because it's still there. `ana.name`, no, because it has moved. And you can't use `ana` as a whole either: you can't lend or sell a house that has something missing (E0382).

If you only wanted to read the name, the solution is the usual one, borrowing it: `let name = &ana.name;`.

### 8 · What it can learn on its own

A type of yours knows how to do almost nothing. It can't even be printed: `println!("{ana}")` gives an E0277, because the compiler doesn't know **how** you want a student to look. But there are things so ordinary that it can do them by itself, if you ask it to:

```rust
#[derive(Debug, Clone)]
struct Student {
    name: String,
    grade: f64,
}

fn main() {
    let ana = Student { name: String::from("Ana"), grade: 8.5 };
    let copy = ana.clone();
    println!("{copy:?}");
    println!("{} and {}", ana.name, ana.grade);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/09-struct-8.json","config":{"etiqueta":"derive","idea":"The first line asks the compiler to write two skills for you.","titulo":"Two free skills"}}
```

**`derive`** goes before the `struct`:

- **`Clone`** teaches it to copy itself completely, with `ana.clone()`. It clones field by field: that's why another block appears on the heap.
- **`Debug`** teaches it to print itself, with `{:?}` instead of `{}`. It's for whoever is programming, not for the public. With `{:#?}` it's printed on several lines.

In chapter 14 you'll see how to teach it the others, by hand.

::::{div}
:class: afondo
### 9 · The gaps

`Mixed` has 1 + 4 + 1 = 6 bytes of data. How much does it take up?

```rust
struct Mixed {
    a: u8,
    b: u32,
    c: u8,
}

fn main() {
    let m = Mixed { a: 1, b: 2, c: 3 };
    println!("{} {} {}", m.a, m.b, m.c);
    println!("{} bytes", size_of::<Mixed>());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/09-struct-9.json","config":{"etiqueta":"+4, +0, +5","idea":"The gray number says how far each field is from the start, in bytes. They don't go in the order of the blueprint.","titulo":"Rearranged furniture"}}
```

Eight. A `u32` has to start at an address that is a multiple of 4, because that way the processor reads it in one go. If the fields went in the order they're written in, there would have to be a gap of three bytes after `a` and another three at the end: 12 in all. That's what C does: it respects your order.

Rust reserves the right to **rearrange the furniture**. It has put `b` first and then the two small ones, and it has saved a third of the space. That's why you can't count on the order. If you need it, for example to talk to a C program, you ask for it with `#[repr(C)]`.

### 10 · Two numbers that don't mix

A `struct` can have fields without names. With just one, it's useful for something very valuable: **giving a number a meaning**.

```rust
struct Meters(f64);
struct Feet(f64);

fn jump(height: Meters) {
    println!("I jump {} meters", height.0);
}

fn main() {
    let bar = Feet(6.0);
    jump(bar);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/09-struct-10.json","config":{"etiqueta":"E0308","idea":"Inside, both are an f64. To the compiler, they are as different as a string and a number.","titulo":"Six feet aren't six meters"}}
```

A `Meters` takes up the same as an `f64` and is just as fast. It only exists on the ground, so that the compiler can warn you.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| The blueprint | `struct Student { name: String, grade: f64 }` | `struct student { char *name; double grade; };` | `class Student:` and its `__init__` |
| Forgetting a field | Doesn't compile | Compiles, and it's 0 | Fails when it runs |
| A method | `fn passes(&self)`, inside `impl` | There aren't any: a function that receives a pointer | `def passes(self):` |
| Does it say whether it changes the data? | Yes: `&self` or `&mut self` | If someone wrote `const` | No |
| `b = a` | Moves `a` | Copies all the fields | Another name for the same thing |
| Order in memory | The compiler chooses it | The one you write | You can't see it |

Checked with Rust 1.100, GCC 13 and Python 3.13.
:::

## Connections

- **Space.** In 1999, NASA lost the *Mars Climate Orbiter* probe as it reached Mars. A program on Earth gave the thrust data in English units, and the one that used the data [expected metric units](https://llis.nasa.gov/llis_lib/pdf/1009464main1_0641-mr.pdf). Both were numbers, and nobody noticed. It's section 10.
- **Math.** A `struct` with a `String` and an `f64` is a Cartesian product: all the pairs (string, number). In the same way, a point on the plane, $(x, y)$, is a pair from $\mathbb{R} \times \mathbb{R}$.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/chapters/struct","texto":"The same `struct`, without methods. There you can see the gaps between the fields, because you are the one who decides the order."},
{"libro":"julia","ruta":"/chapters/your-own-types","texto":"Methods don't live inside the type, and they can be chosen by looking at the types of all the data at once."},
{"libro":"cpp","ruta":"/chapters/classes","texto":"`struct` and `class` are almost the same, and there is a special method that runs when the object disappears."},
{"libro":"go","ruta":"/chapters/structs","texto":"Very much like Rust: blueprints on one side, methods on the other, and no classes."}
]}
```

## What is still missing

`Student` stores its name in a `String`, which is its own. But if the name is already somewhere else, why copy it? It would be enough to **store a borrow of it**: `name: &str`. When you try, the compiler gives a very strange answer:

```text
error[E0106]: missing lifetime specifier
 --> program.rs:2:11
  |
2 |     name: &str,
  |           ^ expected named lifetime parameter
```

The **lifetime** is missing. Whose lifetime?

## Exercises

1. **Rectangles.** Write a `struct Rectangle` with `width` and `height`, of type `f64`, and an `area` method. What does it give for a 3 by 4 rectangle?

2. **Which `self`?** For each method of `Rectangle`, choose between `&self`, `&mut self` and `self`: (a) `is_square`, which says whether its sides are equal; (b) `turn`, which swaps the width and the height; (c) `cut`, which cuts it in two and returns the pieces: the original no longer exists.

3. **One word.** This line fails with an E0594, `cannot assign to ana.grade`. What is the program missing?

   ```text
   let ana = Student { name: String::from("Ana"), grade: 8.5 };
   ana.grade = 9.0;
   ```

4. **Does it compile?** In all of them, `ana`, of type `Student`, has been created beforehand.

   ```text
   // (a)
   let other = ana;
   println!("{}", ana.grade);

   // (b)
   let n = ana.grade;
   println!("{} {n}", ana.name);

   // (c)
   let n = &ana.name;
   println!("{n} {}", ana.name);
   ```

5. **The bank.** Write a `struct Account` with a `balance: i32`, and two methods: `deposit(&mut self, euros: i32)` and `withdraw(&mut self, euros: i32) -> bool`. The second one returns `false`, without touching anything, if there isn't enough money.

6. **Squares.** Add a function `square(side: f64) -> Rectangle` to `Rectangle`. How do you call it from `main`? Why doesn't it have `self`?

::::{div}
:class: afondo
7. **Making room.** How many bytes does this `struct` take up in C, in the order written? And in Rust? A `u64` has to start at a multiple of 8, and a `u32`, at a multiple of 4; the total size is a multiple of the largest field.

   ```text
   struct A {
       a: u8,
       b: u64,
       c: u8,
       d: u32,
   }
   ```

8. **Fractions.** Write a `struct Fraction` with `num` and `den`, and a method `add(&self, other: &Fraction) -> Fraction`. Check that 1/2 + 1/3 gives 5/6. Why is `other` borrowed?
::::

## Answers

1. It gives 12:

   ```text
   struct Rectangle {
       width: f64,
       height: f64,
   }

   impl Rectangle {
       fn area(&self) -> f64 {
           self.width * self.height
       }
   }

   fn main() {
       let r = Rectangle { width: 3.0, height: 4.0 };
       println!("{}", r.area());
   }
   ```

2. (a) `&self`: it only looks. (b) `&mut self`: it changes it. (c) `self`: it takes it.
3. The `mut`: `let mut ana`. Without it, none of its fields can change.
4. (a) No: the whole house has moved, even though the grade is only a number (E0382). (b) Yes: an `f64` is copied, so `ana` is still complete. (c) Yes: they are two visitors.
5. The `if` is the final expression, and its value is `true` or `false`:

   ```text
   struct Account {
       balance: i32,
   }

   impl Account {
       fn deposit(&mut self, euros: i32) {
           self.balance += euros;
       }

       fn withdraw(&mut self, euros: i32) -> bool {
           if euros > self.balance {
               false
           } else {
               self.balance -= euros;
               true
           }
       }
   }

   fn main() {
       let mut c = Account { balance: 50 };
       c.deposit(20);
       println!("{} {}", c.withdraw(100), c.balance);
       println!("{} {}", c.withdraw(30), c.balance);
   }
   ```

   It prints `false 70` and `true 40`.

6. You call it as `Rectangle::square(5.0)`. It has no `self` because there isn't any rectangle yet: creating it is precisely what it does.

   ```text
   fn square(side: f64) -> Rectangle {
       Rectangle { width: side, height: side }
   }
   ```

::::{div}
:class: afondo
7. In C, 24: `a` at 0, a gap of seven bytes, `b` at 8, `c` at 16, a gap of three and `d` at 20. In Rust, 16: by putting `b` first, then `d` and the two small ones at the end, only two bytes are left over.

8. It's borrowed because looking at it is enough to add it. That way, both fractions can still be used.

   ```text
   struct Fraction {
       num: i32,
       den: i32,
   }

   impl Fraction {
       fn add(&self, other: &Fraction) -> Fraction {
           Fraction {
               num: self.num * other.den + other.num * self.den,
               den: self.den * other.den,
           }
       }
   }

   fn main() {
       let a = Fraction { num: 1, den: 2 };
       let b = Fraction { num: 1, den: 3 };
       let s = a.add(&b);
       println!("{}/{}", s.num, s.den);
   }
   ```
::::
