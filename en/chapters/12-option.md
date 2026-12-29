---
title: "Option and Result"
subtitle: Errors without surprises
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

You ask for a book in a huge library. The librarian goes down to the storeroom and comes back with **a closed package**. Your book may be inside, or there may be nothing.

In the best libraries, an empty package also comes with **a note giving the reason**: “on loan until Thursday”, “lost”, “that book doesn't exist”.

What you can't do is sit down and read the package. You have to open it first.

## The question

You look for a contact who may not be there. You divide by a number that may be zero. You turn a string into a number, and it may not be one.

These are normal things that happen every day. How do you write a function that sometimes **has no answer**? And how do you make sure that nobody forgets to check?

## The idea

With what you already know: an `enum`. Either there is something, or there is nothing.

```text
enum Option<T> {
    None,
    Some(T),
}
```

The `T` is “whatever type it is”: an `Option<i32>` carries an integer and an `Option<String>` carries a string. It's the closed package. And since to open an `enum` you have to ask about its label, **nobody can forget**.

When the reason matters too, the package is called `Result`:

```text
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

You don't need to write them. They're used so much that Rust already comes with them, and it lets you write just `Some`, `None`, `Ok` and `Err`, without the `Option::` in front.

## Building it

### 1 · There may be no answer

:::{tip} Predict
What will `divide(12, 0)` give?
:::

```rust
fn divide(a: i32, b: i32) -> Option<i32> {
    if b == 0 {
        None
    } else {
        Some(a / b)
    }
}

fn main() {
    let one = divide(12, 4);
    let other = divide(12, 0);
    println!("{one:?} {other:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/12-option-1.json","config":{"etiqueta":"Option<i32>","idea":"The function always returns a package. Sometimes it's full; sometimes it's empty.","titulo":"Dividing, if possible"}}
```

`None`. Without that `if`, dividing by zero would make the program panic. Now it's just another answer.

The important part is on line 1. The signature **warns** that there may be no result: whoever uses the function knows it before using it.

### 2 · You can't read a closed package

```rust
fn divide(a: i32, b: i32) -> Option<i32> {
    if b == 0 {
        None
    } else {
        Some(a / b)
    }
}

fn main() {
    let one = divide(12, 4);
    println!("{}", one + 1);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/12-option-2.json","config":{"etiqueta":"E0369","idea":"You know there's a 3 inside. The type only says that there may be a number.","titulo":"Adding one to a package","traduce":{"Option<i32>":"this is a package: there may be an integer, or there may be nothing","{integer}":"and this is an integer","cannot add `{integer}` to `Option<i32>`":"an integer can't be added to an `Option<i32>`"}}}
```

An `Option<i32>` is not an `i32`. To add one to it you have to open it, and when you open it you have to say what to do if it's empty.

It's a small change with an enormous consequence. In other languages, **any** value can be “nothing”, and you have to be on the alert all the time. In Rust, if the type doesn't say `Option`, there is definitely something there.

### 3 · Opening it

With `match`, like any `enum`. In chapter 8, asking for an element that doesn't exist ended in a panic. `get` does the same as the square brackets, but it returns a package:

```rust
fn main() {
    let grades = [7, 9, 5];
    for i in [1, 8] {
        match grades.get(i) {
            Some(n) => println!("At {i} there is a {n}"),
            None => println!("There is no {i}"),
        }
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/12-option-3.json","config":{"etiqueta":"get","idea":"The same question twice. The first time there is an answer; the second time there isn't, and the program keeps going.","titulo":"Asking without falling over"}}
```

And if you only care about the case where there is something, the `if let` from chapter 11 will do: `if let Some(n) = grades.get(i) { … }`.

### 4 · Ripping it open

Sometimes you're sure that the package is full and you don't want to write a `match`. That's what **`unwrap`** is for, which you've already used with `parse`:

```rust
fn main() {
    let grades = [7, 9, 5];
    let ninth = grades.get(8);
    let n = ninth.unwrap();
    println!("{n}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/12-option-4.json","config":{"etiqueta":"unwrap","idea":"unwrap tears off the wrapping without looking. If there is nothing inside, the program panics.","titulo":"You were so sure"}}
```

The message says it clearly: *called `Option::unwrap()` on a `None` value*.

`unwrap` is fine for trying something out quickly. In a real program **`expect`** is better: it does the same thing but makes you write down why you were so sure: `grades.get(8).expect("the course has nine grades")`. When it fails, that sentence will tell you where to look.

### 5 · Having a plan B

A sensor gives the temperature of the room. The one on the patio has broken down.

```rust
fn main() {
    let room: Option<i32> = Some(21);
    let patio: Option<i32> = None;
    let a = room.unwrap_or(0);
    let b = patio.unwrap_or(0);
    println!("Room, {a} degrees; patio, {b} degrees");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/12-option-5.json","config":{"etiqueta":"unwrap_or","idea":"If there is something, take it out. If not, use this other value.","titulo":"Two sensors"}}
```

Convenient, and no panic. But read again what it has printed: *patio, 0 degrees*. **It's a lie.** It isn't zero degrees on the patio: nobody knows what it is. A plan B is only good if it really means the same as having nothing; the number of times a brand-new button has been pressed is zero, but the temperature from a broken sensor isn't.

### 6 · The package with a note

`parse` can fail for many reasons, and it's worth knowing which. That's why it returns a `Result`:

```rust
fn main() {
    let good = "42".parse::<i32>();
    let bad = "4z".parse::<i32>();
    match bad {
        Ok(n) => println!("It's {n}"),
        Err(reason) => println!("No good: {reason}"),
    }
    println!("{good:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/12-option-6.json","config":{"etiqueta":"Result","idea":"The same place is used for the number or for the reason. The label says which of the two it is.","titulo":"A string that wasn't a number"}}
```

The `::<i32>` tells `parse` which type it has to convert to. And the reason is that there is a character that isn't a digit.

You open a `Result` like an `Option`: with `match`, with `if let`, with `unwrap`, with `expect` and with `unwrap_or`. And if you call a function that returns one and you do **nothing** with it, the compiler reminds you: *unused `Result` that must be used*.

### 7 · Writing your own notes

```rust
fn price(text: &str) -> Result<i32, String> {
    let n: i32 = match text.parse() {
        Ok(n) => n,
        Err(_) => return Err(String::from("it isn't a number")),
    };
    if n < 0 {
        return Err(String::from("it's negative"));
    }
    Ok(n)
}

fn main() {
    for t in ["25", "-3", "free"] {
        match price(t) {
            Ok(n) => println!("{t}: {n} euros"),
            Err(reason) => {
                println!("{t}: {reason}");
            }
        }
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/12-option-7.json","config":{"etiqueta":"Err(…)","idea":"Each time something doesn't add up, the function leaves by the back door with a note.","titulo":"Reading a price"}}
```

The function has three ways out: two `Err`s and, if it gets to the end, an `Ok`. It's a very common way of writing: **first you rule out what's wrong**, and whatever is left is good.

### 8 · Let someone else decide

Often the function that runs into the problem doesn't know what to do about it. The natural thing is to **pass it on to whoever called it**. With `match` it gets tiring, because it's always the same:

```text
let x: i32 = match a.parse() {
    Ok(n) => n,
    Err(e) => return Err(e),
};
```

“If it went well, give me what's inside; if not, leave the function with the reason.” It's used so much that it has a symbol of its own, **`?`**:

```rust
use std::num::ParseIntError;

fn sum(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.parse()?;
    let y: i32 = b.parse()?;
    Ok(x + y)
}

fn main() {
    let one = sum("3", "4");
    let other = sum("3", "hello");
    println!("{one:?}");
    println!("{other:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/12-option-8.json","config":{"etiqueta":"?","idea":"With 3 and 4 it makes it to the end. With “hello”, the function ends on line 5 and line 6 doesn't run.","titulo":"An emergency exit"}}
```

Each `?` is a clearly marked **emergency exit**. When you read the function you see the idea without any noise, and at the same time you see all the places where it can end early.

Since it leaves with an `Err`, the function has to return a `Result`. If it returns an `Option`, that works too, but then there has to be an `Option` in front of each `?`.

### 9 · Panic or `Result`?

You now have both ways of failing. The rule is simple:

- **`Result`**, for what can happen even if the program is right: the user makes a mistake when typing, the file isn't there, the connection drops.
- **Panic**, for what can only happen if **the program is wrong**: asking for element 8 of a list of 3. There is nothing to decide there; it has to be fixed.

### 10 · When the user is typing

The clearest case on the first list is the keyboard. What a person types isn't under the program's control: they can type a number, a word or nothing. So what is read from the keyboard arrives as text, and turning it into a number always gives a `Result`.

This program asks for an age until it's given one that will do. In the viewer, the user answers three times: “twenty”, “300” and “20”.

```rust
use std::io;

fn main() {
    loop {
        println!("How old are you?");
        let mut line = String::new();
        io::stdin().read_line(&mut line).expect("can't read the keyboard");
        match line.trim().parse::<u8>() {
            Ok(age) => {
                println!("Next year you'll be {}", age + 1);
                break;
            }
            Err(reason) => println!("“{}” isn't an age: {reason}", line.trim()),
        }
    }
}
```

:::{tip} Predict
“twenty” isn't a number, so it won't do. What about “300”? It's a number, but the age is a `u8`, like the odometer in chapter 3. What do you think the program will say?
:::

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/12-option-10.json","config":{"etiqueta":"read_line","idea":"What the user types arrives as text. Turning it into a number can go well or badly, and the program has a path for each case.","titulo":"Keep asking until you get an answer","entrada":"twenty\n300\n20\n"}}
```

Three details worth seeing in the trace:

- `read_line` **adds** what it reads to whatever was already in the `String`, and it also leaves the line break from the Enter key: `line` becomes `"twenty\n"`. That's why an empty `String` is created on each pass, and why you need `trim()`, which removes the spaces and line breaks at the ends.
- “300” never becomes the age: it doesn't fit in a `u8`, and `parse` says so with another reason, *number too large to fit in target type*. The same `Err`, with a different note inside.
- `read_line` also returns a `Result`, because reading from the keyboard can fail. But that almost never happens, and if it does there is nothing sensible to do, so it's opened with `expect`: an `unwrap` that, if it panics, says why.

::::{div}
:class: afondo
### 11 · The last `?`

If everyone passes it on to the one above, in the end it gets to `main`. And `main` can return a `Result` too:

```rust
use std::num::ParseIntError;

fn main() -> Result<(), ParseIntError> {
    let age: u8 = "thirty".parse()?;
    println!("Next year, {}", age + 1);
    Ok(())
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/12-option-9.json","config":{"etiqueta":"code 1","idea":"main passes it on to the operating system: it prints the reason and ends with code 1.","titulo":"When there is nobody left above"}}
```

The `()` is “nothing”: if all goes well, there is no result to give, and that's why it ends in `Ok(())`. If it leaves with an `Err`, Rust prints the reason and the program ends with code 1, which is how terminal programs say that they have failed.

### 12 · Reasons in the form of an `enum`

A reason written in a `String` is good for showing to a person. If whoever receives it is another part of the program, which has to **decide** what to do, an `enum` is better:

```text
#[derive(Debug)]
enum Failure {
    NotANumber,
    Negative(i32),
}

impl From<ParseIntError> for Failure {
    fn from(_: ParseIntError) -> Failure {
        Failure::NotANumber
    }
}

fn price(text: &str) -> Result<i32, Failure> {
    let n: i32 = text.parse()?;
    if n < 0 {
        return Err(Failure::Negative(n));
    }
    Ok(n)
}
```

Look at the `?`. `parse` fails with a `ParseIntError`, but `price` returns a `Failure`. The `?` does the conversion on its own, because in the block in the middle you've taught it how. That way of writing, `impl … for …`, is the subject of chapter 14.

### 13 · A package that weighs nothing

How much does the wrapping cost? An `Option<i32>` takes up 8 bytes, twice as much as an `i32`: room is needed for the label. But an `Option<&i32>` takes up 8, **the same as an `&i32`**.

It's the trick from chapter 11, the label hidden in an impossible value. A borrow is an address, and no address is zero. So eight zeros mean `None`.

It is, byte for byte, the same as C's `NULL`. The difference isn't in the air, but on the ground: here the compiler won't let you use it without looking.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| “There is nothing” | `None`, from an `Option` | `NULL` | `None` |
| What can have nothing in it? | Only what says `Option` | Any pointer | Any variable |
| Using it without looking | Doesn't compile | Compiles, and usually brings the program down | `TypeError` when it runs |
| “It failed, and this is the reason” | `Result` | A special number, such as −1 | An exception |
| Can you tell from the signature that it might fail? | Yes | No | No |
| Passing it on to whoever called | `?` | An `if` and a `return`, by hand | It happens on its own, and you don't see it |
| Ignoring the failure | The compiler warns you | Nothing happens, for now | The program stops |

Checked with Rust 1.100, GCC 13 and Python 3.13.
:::

## Connections

- **History.** The idea that any reference could point to “nothing” was Tony Hoare's, in 1965, when he was designing a language called ALGOL W. He did it, in his own words, simply because it was so easy to implement. In 2009 he gave a talk to own up to it, and the title he gave it was [“The Billion Dollar Mistake”](https://www.infoq.com/presentations/Null-References-The-Billion-Dollar-Mistake-Tony-Hoare/).
- **Math.** Division is a **partial function**: at some points it isn't defined. There are two ways to fix that. One is to trim the domain and remove zero. The other is to enlarge the codomain with one more value, “there is no result”, and then it's always defined. `Option` is the second one.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/chapters/pointers","texto":"`NULL`, the pointer that doesn't point anywhere. The compiler lets you use it, and then the program crashes."},
{"libro":"sql","ruta":"/chapters/where","texto":"There `NULL` means “unknown”. And it isn't equal to anything, not even to another `NULL`."},
{"libro":"haskell","ruta":"/capitulos/maybe-either","texto":"The same packages, under other names: `Maybe` and `Either`."},
{"libro":"go","ruta":"/capitulos/errores","texto":"Functions return two things, the result and the error. Looking at the second one is up to you."}
]}
```

## What is still missing

With `Option` you can now write a proper address book: you give it a name and, if it's there, it gives you the phone number. But the one in this book is an array, and it has two problems. The first is that it **doesn't grow**: if there are three contacts, the fourth one doesn't fit. The second is that to find someone you have to look at them **one by one**. With three, it makes no difference. What about with a million?

## Exercises

1. **What does it return?** For each function, choose between a plain value, an `Option` and a `Result`: (a) the first letter of a string; (b) what's written in a file; (c) the length of a string; (d) a person's older brother.

2. **What does it print?**

   ```text
   let a: Option<i32> = Some(5);
   let b: Option<i32> = None;
   println!("{}", a.unwrap_or(1));
   println!("{}", b.unwrap_or(1));
   println!("{:?} {}", a, b.is_some());
   println!("{}", b.unwrap());
   ```

3. **The square root.** Write a function `root(x: f64) -> Option<f64>`, which gives nothing if the number is negative. The square root of `x` is `x.sqrt()`. Try it with 9 and with −1.

4. **No way out.** Why doesn't it compile? Fix it.

   ```text
   fn half(text: &str) -> i32 {
       let n: i32 = text.parse()?;
       n / 2
   }
   ```

5. **Asking for an age.** Write `age(text: &str) -> Result<u32, String>`, with two possible reasons: `"it isn't a number"` and `"nobody is that old"`, if it's over 120. What reason would it give with `"300"` if you read it as a `u8`?

6. **Panic or `Result`?** (a) The user types a date that doesn't exist. (b) A function you've written receives a month 13 from another one that you also wrote. (c) There is no internet connection. (d) The file with the questions, which goes inside the program itself, is empty.

::::{div}
:class: afondo
7. **Adding them all.** Write a function `total(texts: &[&str]) -> Result<i32, ParseIntError>` that adds up a list of numbers written as strings. Try it with `["3", "4", "5"]` and with `["3", "x", "5"]`.

8. **Counting packages.** How many different values can an `Option<bool>` have? What about an `Option<Option<bool>>`? How many bytes does each one take up? Check it with `size_of` and explain how that's possible.
::::

## Answers

1. (a) `Option`: the string may be empty. (b) `Result`: it can fail for many reasons, and it's worth knowing which. (c) A value: there always is one, even if it's zero. (d) `Option`: not everyone has one, and that isn't a failure.
2. `5`, `1` and `Some(5) false`. The last line panics.
3. With 9 it gives `Some(3.0)`; with −1, `None`:

   ```text
   fn root(x: f64) -> Option<f64> {
       if x < 0.0 {
           None
       } else {
           Some(x.sqrt())
       }
   }

   fn main() {
       println!("{:?} {:?}", root(9.0), root(-1.0));
   }
   ```

4. It's an E0277. The `?` leaves the function with an `Err`, but the signature says that it returns an `i32`. You have to change the signature, and wrap the result:

   ```text
   fn half(text: &str) -> Result<i32, std::num::ParseIntError> {
       let n: i32 = text.parse()?;
       Ok(n / 2)
   }
   ```

5. With a `u8`, `"300"` would give “it isn't a number”, which isn't true: the thing is that it doesn't fit. That's why it's read as a `u32`.

   ```text
   fn age(text: &str) -> Result<u32, String> {
       let n: u32 = match text.parse() {
           Ok(n) => n,
           Err(_) => return Err(String::from("it isn't a number")),
       };
       if n > 120 {
           return Err(String::from("nobody is that old"));
       }
       Ok(n)
   }

   fn main() {
       println!("{:?} {:?} {:?}", age("30"), age("300"), age("thirty"));
   }
   ```

6. (a) `Result`: users make mistakes. (b) Panic: the program has a bug, and it has to be fixed. (c) `Result`. (d) Panic: if it goes inside the program and it's empty, whoever made it got it wrong.

::::{div}
:class: afondo
7. The `?` also works inside a loop: as soon as one fails, it leaves the whole function. It prints `Ok(12)` and `Err(ParseIntError { kind: InvalidDigit })`.

   ```text
   use std::num::ParseIntError;

   fn total(texts: &[&str]) -> Result<i32, ParseIntError> {
       let mut sum = 0;
       for t in texts {
           let n: i32 = t.parse()?;
           sum += n;
       }
       Ok(sum)
   }

   fn main() {
       println!("{:?}", total(&["3", "4", "5"]));
       println!("{:?}", total(&["3", "x", "5"]));
   }
   ```

8. A `bool` has 2 values; `Option` adds one, which makes 3; and another `Option` adds one more, which makes 4. Both take up **just one byte**. In a byte there is room for 256 numbers and a `bool` only uses 0 and 1, so there are 254 impossible values left for hiding labels.
::::
