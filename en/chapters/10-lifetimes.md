---
title: Lifetimes
subtitle: The compiler's calendar
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

At a museum there is an exhibition that runs from June 1 to June 30. If you draw it on a calendar, it's **a bar**. Your visit, from the 10th to the 12th, is another bar, a shorter one. The visit is fine if its bar fits **inside** the other one.

Now you're offered a double pass. It's good for two exhibitions: one ends on the 15th and the other on the 30th. They won't tell you which of the two you'll get until you arrive. Until what day can you safely go?

Until the 15th. If you don't know which one it will be, you can only count on **the one that ends first**.

That's it. You've understood lifetimes.

## The question

A borrow can't outlast what was borrowed. But how does the compiler know? And what happens when the borrow **comes out of a function** or is stored **inside a `struct`**?

## The idea

Each piece of data has a **lifetime**: from when it's created until it disappears. And each borrow has another: from when it's borrowed until the last time it's used. The compiler draws them as bars and checks that the borrow's bar fits inside the data's.

It almost always does it on its own. But at the boundary of a function it can't, because **it only reads the signature**, never the body. And if the signature doesn't make clear who the borrow that comes out belongs to, you have to say so yourself.

To do that, lifetimes are given names: `'a`, which is read “tick a” or “lifetime a”. An apostrophe and a letter.

:::{important} The only thing to remember
`'a` **doesn't lengthen or shorten anything's life**. It only tells the compiler who depends on whom.
:::

## Building it

### 1 · Two bars

You already know how to write this program. What's new is the bars next to the line numbers.

```rust
fn main() {
    let book = String::from("Dr Faustus");
    let visitor = &book;
    println!("{visitor}");
    println!("The end");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/10-vidas-1.json","config":{"etiqueta":"lifetimes","idea":"The blue bar is the data's lifetime. The gold one is the borrow's. The gold one fits inside the blue one.","titulo":"A visit within the dates","vidas":[{"nombre":"book","de":2,"a":6},{"nombre":"visitor","de":3,"a":4,"presta":"book"}]}}
```

`book` lives until the last `}`. The borrow in `visitor` ends on line 4, which is the last one where it's used. Everything is in order.

### 2 · A bar that sticks out

And this is the one that didn't compile in chapter 7. Now you can **see** why:

```rust
fn main() {
    let visitor;
    {
        let book = String::from("Dr Faustus");
        visitor = &book;
    }
    println!("{visitor}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/10-vidas-2.json","config":{"etiqueta":"E0597","idea":"The gold bar sticks out below the blue one. The striped part is a visit to a closed museum.","titulo":"A visit outside the dates","vidas":[{"nombre":"book","de":4,"a":6},{"nombre":"visitor","de":5,"a":7,"presta":"book"}]}}
```

`book` dies on line 6 and `visitor` is used on line 7. The message, `does not live long enough`, means exactly that.

### 3 · What comes out: whose is it?

So far, the compiler sees everything. The difficulties start with a function that receives **two** borrows and returns **one**:

```rust
fn longer(a: &str, b: &str) -> &str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    let sun = String::from("sun");
    let moon = String::from("moon");
    let winner = longer(&sun, &moon);
    println!("{winner}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/10-vidas-3.json","config":{"etiqueta":"E0106","idea":"The function returns a borrow. From a or from b? The signature doesn't say.","titulo":"A double pass with no date"}}
```

It's the double pass. What comes out of `longer` is a slice of `sun` or a slice of `moon`, and nobody will know which until the program is flying. So how long is `winner` good for? The compiler can't draw its bar, and it asks:

```text
this function's return type contains a borrowed value, but the signature
does not say whether it is borrowed from `a` or `b`
```

You're returning something borrowed, and the signature has to say who it's borrowed from.

### 4 · Giving it a name

The answer is “from either of the two”. This is how you write it:

```rust
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    let sun = String::from("sun");
    let moon = String::from("moon");
    let winner = longer(&sun, &moon);
    println!("{winner}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/10-vidas-4.json","config":{"etiqueta":"'a","idea":"The bar for winner has to fit inside the other two. And it does.","titulo":"The pass, with a date","vidas":[{"nombre":"sun","de":6,"a":10},{"nombre":"moon","de":7,"a":10},{"nombre":"winner","de":8,"a":9,"presta":["sun","moon"]}]}}
```

It's a bit intimidating, so let's take it slowly:

- **`<'a>`**, after the name: “I'm going to talk about a lifetime, and I'll call it `'a`”.
- **`a: &'a str, b: &'a str`**: “both borrows are good for at least `'a`”.
- **`-> &'a str`**: “what I return is good for `'a`”.

All together it's the double-pass rule: **what comes out is good as long as both of the ones that go in are**. That is, until the first one ends.

The body of the function hasn't changed by a single letter, and the program doesn't do anything different. All that's been added is an explanation.

### 5 · Until the first one ends

:::{tip} Predict
Now `moon` doesn't live as long as `sun`. Does it compile?
:::

```rust
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    let sun = String::from("sun");
    let winner;
    {
        let moon = String::from("moon");
        winner = longer(&sun, &moon);
    }
    println!("{winner}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/10-vidas-5.json","config":{"etiqueta":"E0597","idea":"winner fits inside the bar for sun, but not inside the one for moon. And it has to fit in both.","titulo":"The one that ends first","vidas":[{"nombre":"sun","de":6,"a":13},{"nombre":"moon","de":9,"a":11},{"nombre":"winner","de":10,"a":12,"presta":["sun","moon"]}]}}
```

No, and it's just as well: the longer one is “moon”, so line 12 would be reading a string that has already been freed.

What if `sun` were the longer one? It wouldn't compile either. The compiler doesn't look at which strings they are, or at what the function does inside: it trusts the signature, and the signature says “from either of the two”.

### 6 · Telling the truth

If the function **always** returns the first one, the signature can say so, and then the second one is left free:

```rust
fn first<'a>(a: &'a str, b: &str) -> &'a str {
    println!("Discarding {b}");
    a
}

fn main() {
    let sun = String::from("sun");
    let winner;
    {
        let moon = String::from("moon");
        winner = first(&sun, &moon);
    }
    println!("{winner}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/10-vidas-6.json","config":{"etiqueta":"only 'a","idea":"The signature says that the result depends only on a. It no longer matters that moon dies earlier.","titulo":"A pass for just one exhibition","vidas":[{"nombre":"sun","de":7,"a":14},{"nombre":"moon","de":10,"a":12},{"nombre":"winner","de":11,"a":13,"presta":"sun"}]}}
```

`b` doesn't have `'a`, because it has nothing to do with what comes out. `winner` depends only on `sun`, and the program compiles.

What if you lie? What if you put `'a` only on `a`, but then return `b`? The compiler reads the body to check that you keep to your signature, and it won't let you (E0621).

### 7 · Why you almost never see them

In chapter 8 you wrote `fn first(text: &str) -> &str` and it compiled. Then why didn't it need `'a`?

Because **there was no doubt**. If only one borrow goes in, the one that comes out has to be from it. There are three cases so clear that Rust fills them in for you:

| Signature | What comes out is from… |
|---|---|
| Just one borrow goes in: `fn f(x: &str) -> &str` | `x` |
| It's a method with `&self`: `fn f(&self, x: &str) -> &str` | `self` |
| No borrow comes out: `fn f(x: &str, y: &str) -> bool` | There is nothing to say |

That covers almost everything. In an ordinary program you can go for days without writing an `'a`.

### 8 · A `struct` that stores a borrow

Let's go back to what was missing in chapter 9. A `struct` with a borrow inside depends on some other piece of data, and it has to announce that in its name:

```rust
struct Student<'a> {
    name: &'a str,
    grade: f64,
}

fn main() {
    let list = String::from("Ana Luis Eva");
    let ana = Student { name: &list[..3], grade: 8.5 };
    println!("{}: {}", ana.name, ana.grade);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/10-vidas-7.json","config":{"etiqueta":"Student<'a>","idea":"The student doesn't have their name: they have a note of where it is. The string belongs to list.","titulo":"A name on loan","vidas":[{"nombre":"list","de":7,"a":10},{"nombre":"ana","de":8,"a":9,"presta":"list"}]}}
```

`Student<'a>` is read: “a student that **can't outlive** what it's looking at”. Not a single letter has been copied, and in exchange `ana` is tied to `list`. If someone throws the list away, the student is useless:

```rust
struct Student<'a> {
    name: &'a str,
    grade: f64,
}

fn main() {
    let list = String::from("Ana Luis Eva");
    let ana = Student { name: &list[..3], grade: 8.5 };
    drop(list);
    println!("{}: {}", ana.name, ana.grade);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/10-vidas-8.json","config":{"etiqueta":"E0505","idea":"list is thrown away on line 9. ana still needs it on line 10.","titulo":"Throwing the list away too soon","vidas":[{"nombre":"list","de":7,"a":9},{"nombre":"ana","de":8,"a":10,"presta":"list"}]}}
```

When is it a good idea? When the `struct` is used for a moment and thrown away. To keep it for a long time, or to return it, **a `String` is less trouble**: it costs a copy, but it belongs to the struct and depends on nobody.

If a `struct` like this has methods, the block opens with `impl<'a> Student<'a>`.

::::{div}
:class: afondo
### 9 · What can't come out

There is something that no `'a` can fix:

```rust
fn greet(name: &str) -> &str {
    let mut s = String::from("Hello, ");
    s.push_str(name);
    &s
}

fn main() {
    println!("{}", greet("Ana"));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/10-vidas-9.json","config":{"etiqueta":"E0515","idea":"s dies when the function ends. There is no moment, outside it, when that borrow is any good.","titulo":"A pass for an exhibition that has closed"}}
```

`s` is born and dies inside `greet`. Returning `&s` is giving out a pass for an exhibition that closes at that very instant. The way out isn't naming lifetimes, but **handing over the data**: returning a `String`.

When you find yourself fighting with lifetimes, ask yourself this question: who owns this? Nine times out of ten, the answer is “it should be whoever receives it”, and you don't need any of the apostrophes.

### 10 · `'static`

There is one lifetime with a name of its own: **`'static`**, the one that lasts the whole program. It's the lifetime of strings between quotes, which live in the file itself:

```text
fn motto() -> &'static str {
    "He who reads much and travels much sees and knows a great deal"
}
```

No borrow goes in, so the compiler can't guess who the one that comes out belongs to. `'static` answers: to nobody, it will always be there.

Sometimes the compiler suggests `'static` to fix an error. Be suspicious: it almost always means that the data should be a `String`.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Returning one of two borrows | You have to say whose it is | Nothing says so, and you have to read the manual | You return it, and that's that |
| Returning a borrow of one of the function's variables | Doesn't compile | Compiles, with a warning, and fails | No problem: the data stays alive |
| A `struct` that looks at a string from outside | `struct Student<'a>` | `char *name`, and a comment | It's always like that |
| Who knows how long it's good for? | The compiler | Whoever programmed it | Python, while it runs |

In C and C++, lifetimes exist too. It's just that they aren't written down, and nobody checks that they're respected.

Checked with Rust 1.100, GCC 13 and Python 3.13.
:::

## Connections

- **Math.** A lifetime is an interval. “The borrow fits in the data” is an inclusion, $R \subseteq D$. And the lifetime `'a` in `longer` is an intersection: what comes out is good in $A \cap B$.
- **History.** The idea comes from university research: Rust's authors [acknowledge the influence](https://doc.rust-lang.org/reference/influences.html) of ML Kit and of Cyclone, an experimental C that set out to be safe.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/chapters/malloc","texto":"Dangling pointers, live: what gets read when the data is no longer there."},
{"libro":"cpp","ruta":"/chapters/references","texto":"The same dangers with the same bars, but drawing them is up to you."},
{"libro":"go","ruta":"/capitulos/punteros","texto":"If you return the address of one of the function's variables, Go takes the variable to the heap so that it doesn't die."}
]}
```

## What is still missing

This is the end of Part II, the hardest in the book. **Ownership, borrowing and lifetimes**: we've now covered what makes Rust Rust. From here on, it's all about using it.

And to use it, one piece is missing. A `struct` is for saying “and”: a student has a name **and** a grade. But how do you say “**or**”? A traffic light is red, yellow **or** green. A payment is in cash, with a card that has one number **or** with a phone that has another. What type is that?

## Exercises

1. **Draw the bars.** From which line to which line does `a` live? And each borrow?

   ```text
   1  fn main() {
   2      let a = String::from("sun");
   3      let r = &a;
   4      println!("{r}");
   5      let s = &a;
   6      println!("{s}");
   7  }
   ```

2. **Is it needed?** Which of these signatures need an `'a` in order to compile?

   ```text
   (a) fn f(x: &str) -> usize
   (b) fn f(x: &str) -> &str
   (c) fn f(x: &str, n: usize) -> &str
   (d) fn f(x: &str, y: &str) -> &str
   (e) fn f(x: &str, y: &str) -> String
   ```

3. **Two fixes.** The program in section 5 doesn't compile. Fix it in two ways, moving **just one line** in each and without touching `longer`.

4. **True or false.** (a) Writing `'a` makes a piece of data live longer. (b) A borrow can end before the borrowed data does. (c) A program with many `'a`s is slower. (d) `"hello"` lives until the program ends.

5. **A real greeting.** Fix the function `greet` from section 9.

6. **A quote.** Write a `struct Quote` with two fields, `text` and `author`, both borrowed, and a function `fn show(q: &Quote)` that prints them. Where do you need `'a`?

::::{div}
:class: afondo
7. **A signature that lies.** Why doesn't this function compile? Fix it by changing only the signature.

   ```text
   fn longer<'a>(a: &'a str, b: &str) -> &'a str {
       if a.len() > b.len() { a } else { b }
   }
   ```

8. **Taking off the beginning.** Write `strip(text, prefix)`, which returns, without copying anything, what is left of the string after taking off its beginning: `strip("Mr. Ruiz", "Mr. ")` gives `"Ruiz"`. If it doesn't start that way, it returns the whole string. Hint: `text.starts_with(prefix)`. Which of the two parameters has the `'a`?
::::

## Answers

1. `a` lives from line 2 to line 7; the borrow `r`, from 3 to 4; the borrow `s`, from 5 to 6.
2. Only (d): two borrows go in and one comes out. In (a) and (e) none comes out; in (b) and (c) only one goes in.
3. You have to get the bar for `winner` to fit inside the one for `moon`. You can shorten the first one, by moving `println!("{winner}");` to the line right after `winner = …`, inside the braces. Or lengthen the second one, by taking `let moon = …` out of the braces, to just before the `{`.
4. (a) False: it only gives information. (b) True: it's the normal case. (c) False: everything is checked on the ground, and not a trace of it is left in the program. (d) True: it's `'static`.
5. You have to hand over the string, not lend it:

   ```text
   fn greet(name: &str) -> String {
       let mut s = String::from("Hello, ");
       s.push_str(name);
       s
   }
   ```

6. Only in the `struct`. Not in the function, because it doesn't return any borrow.

   ```text
   struct Quote<'a> {
       text: &'a str,
       author: &'a str,
   }

   fn show(q: &Quote) {
       println!("“{}”, {}", q.text, q.author);
   }

   fn main() {
       let q = Quote { text: "I know that I know nothing", author: "Socrates" };
       show(&q);
   }
   ```

::::{div}
:class: afondo
7. The signature promises that what comes out is from `a`, but the body sometimes returns `b` (E0621). You have to put `'a` on `b` too.

8. Only `text` has it, because what comes out is always a slice of it. The prefix can disappear as soon as the function ends.

   ```text
   fn strip<'a>(text: &'a str, prefix: &str) -> &'a str {
       if text.starts_with(prefix) {
           &text[prefix.len()..]
       } else {
           text
       }
   }

   fn main() {
       println!("{} {}", strip("Mr. Ruiz", "Mr. "), strip("Ana", "Mr. "));
   }
   ```
::::
