---
title: "How the borrow checker reasons"
subtitle: Reading the plans without visiting the site
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

To do building work you need a permit, and the permit is issued by an **inspector**. The inspector never goes to the site. They have a desk, the plans and a stamp.

If the plans show clearly that everything will be fine, they stamp them. If they see a danger, they don't. What if there is **any doubt**? No stamp then, either. Now and then they turn down work that would have gone perfectly, but no building of theirs has ever collapsed.

## The question

The previous chapter ended with a correct program that Rust rejects:

```text
let mut v = vec![1, 2];
let a = &mut v[0];
let b = &mut v[1];   // error: E0499
```

The compiler is that inspector. This part of it is called the **borrow checker**, and it has a reputation for being unfriendly. What does it look at? Can you see it coming?

## The idea

Yes, because it always does the same thing. It goes through the plans line by line, and on each line it asks itself **three questions**:

1. What is **borrowed** here?
2. Which earlier borrows are still **alive**?
3. Does what this line does **clash** with any of them?

And a borrow is alive as long as **it can be used later on**. No more, no less.

## Building it

### 1 · Three questions, three marks

```rust
fn main() {
    let mut list = vec![7, 3];
    let first = &list[0];
    list.push(5);
    println!("{first}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/17-verificador-1.json","config":{"etiqueta":"E0502","idea":"The gold bar is the borrow: it's born on line 3 and dies on line 5, at its last use.","titulo":"The reasoning, in the margin","vidas":[{"nombre":"list","de":2,"a":5},{"nombre":"first","de":3,"a":5,"presta":"list"}]}}
```

Follow the inspector:

| Line | What is borrowed? | What is alive? | Does it clash? |
|---|---|---|---|
| 3 | `list`, for looking | Nothing | No |
| 4 | `list`, for changing: it's a `push` | The one from line 3, because line 5 uses it | **Yes** |

Now look at the error. It has **three marks**, and they are the three questions: here it was borrowed, here it clashes and here it's still used. Almost every borrowing error you'll see has that form. The third mark, the one people look at least, is the one that tells you **why** it was still alive.

### 2 · Moving the last use

:::{tip} Predict
The last two lines swap places. Does it compile?
:::

```rust
fn main() {
    let mut list = vec![7, 3];
    let first = &list[0];
    println!("{first}");
    list.push(5);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/17-verificador-2.json","config":{"etiqueta":"compiles","idea":"Look at the gold bar. Now it ends earlier.","titulo":"A shorter borrow","vidas":[{"nombre":"list","de":2,"a":6},{"nombre":"first","de":3,"a":4,"presta":"list"}]}}
```

Yes. On line 5, the variable `first` still exists, and it will disappear when the `{ }` close. But **nobody is going to use it anymore**, and the borrow is considered over.

What counts isn't when the variable disappears, but **when it's used for the last time**.

### 3 · Two borrows with the same name

```rust
fn main() {
    let mut x = 5;
    let y = 8;
    let mut r = &x;
    println!("{r}");
    r = &y;
    x += 1;
    println!("{r} {x}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/17-verificador-3.json","config":{"etiqueta":"two lifetimes","idea":"The variable r lives until the end. But the borrow of x doesn't.","titulo":"A visitor who switches houses","vidas":[{"nombre":"r → x","de":4,"a":5,"presta":"x"},{"nombre":"r → y","de":6,"a":8,"presta":"y"}]}}
```

On line 7 `x` changes, and `r` is used on line 8. Doesn't that clash? No, because what is used on line 8 is **another borrow**. The borrow of `x` ended on line 5, and on line 6 `r` went off to look at `y`.

The inspector doesn't track variables: they track **borrows**.

### 4 · Every path

```rust
fn main() {
    let mut x = 5;
    let y = &x;
    let remodeling = false;
    if remodeling {
        x = 6;
    }
    println!("{x} {y}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/17-verificador-4.json","config":{"etiqueta":"E0506","idea":"The program never goes into the if: remodeling is false. But that's something you know on site, not from the plans.","titulo":"Just in case","vidas":[{"nombre":"x","de":2,"a":8},{"nombre":"y","de":3,"a":8,"presta":"x"}]}}
```

It's the same reasoning as “in case it rains”, in chapter 6. In the plans there is an `if`, so there are **two paths**, and nobody knows which one will be taken. Both of them have to be right.

It's the same with loops: the assumption is that they can make any number of passes.

### 5 · Only the front

When one function calls another, the inspector **doesn't look inside**. All they see of the house next door is the front: its signature.

```rust
fn first(v: &mut Vec<i32>) -> &i32 {
    v.push(0);
    &v[0]
}

fn main() {
    let mut v = vec![7];
    let p = first(&mut v);
    let n = v.len();
    println!("{p} {n}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/17-verificador-5.json","config":{"etiqueta":"E0502","idea":"The function first has already ended, and even so its building work is still open. Who said so?","titulo":"The signature is in charge","vidas":[{"nombre":"v","de":7,"a":10},{"nombre":"p","de":8,"a":10,"presta":"v"}]}}
```

The signature said so. With its lifetimes written out, it's this one:

```text
fn first<'a>(v: &'a mut Vec<i32>) -> &'a i32
```

“What I return is part of **the building work** you've lent me.” As long as `p` is used, the building work is still open, and with building work going on you can't even count the elements.

And why don't they look inside? Because then, if you touched up a single line inside `first`, other people's programs might stop compiling. The signature is **a contract**, and you only have to notify people if the contract changes.

### 6 · The missing piece

With that, you can now understand the program from the beginning. `v[1]`, on a `Vec`, **is a function call**. Something like this:

```text
let a = element(&mut v, 0);
let b = element(&mut v, 1);
```

The front says “lend me `v`”, **all of it**. The inspector doesn't know what the function does with the 0 and the 1.

On the other hand, two **fields** of a `struct` can be seen in the plans, and they can be lent separately:

```rust
struct Student {
    age: i32,
    grade: i32,
}

fn main() {
    let mut ana = Student { age: 17, grade: 7 };
    let age = &ana.age;
    let grade = &mut ana.grade;
    *grade += 1;
    println!("{age} {}", ana.grade);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/17-verificador-6.json","config":{"etiqueta":"compiles","idea":"A visitor in the room next to the building work. In the plans you can see that there is a wall between them.","titulo":"Two rooms"}}
```

But as soon as you do the same thing **with a method**, the problem is back:

```rust
struct Student {
    age: i32,
    grade: i32,
}

impl Student {
    fn raise(&mut self) {
        self.grade += 1;
    }
}

fn main() {
    let mut ana = Student { age: 17, grade: 7 };
    let age = &ana.age;
    ana.raise();
    println!("{age} {}", ana.grade);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/17-verificador-7.json","config":{"etiqueta":"E0502","idea":"raise only touches the grade. But its front says &mut self: the whole student.","titulo":"The method takes it all"}}
```

### 7 · When you're right

If the inspector won't stamp it and you know it's right, you don't argue: **you draw them better plans**. These are the five ways out, from the cheapest to the most expensive:

| Way out | How | Example |
|---|---|---|
| **Changing the order** | Use the borrow before the building work | Section 2 |
| **Copying the data** | If it's small, there's no need to borrow it | `let first = list[0];` |
| **Keeping the position** | A number isn't a borrow | `let i = 0;`, and then `list[i]` |
| **Lending less** | Give the field, and not the `struct` | `fn raise(grade: &mut i32)` |
| **Asking for them at the same time** | Let them be handed out by a function that knows how | `split_at_mut`, `swap`, `iter_mut` |

The last one solves what was missing. `split_at_mut(1)` splits the list at position 1 and returns **both slices at the same time**, with the wall in place:

```rust
fn main() {
    let mut v = vec![1, 2];
    let (a, b) = v.split_at_mut(1);
    a[0] += 10;
    b[0] += 20;
    println!("{v:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/17-verificador-8.json","config":{"etiqueta":"split_at_mut","idea":"Two builders at once in the same list, each in their own half.","titulo":"With a wall in between"}}
```

And how does it manage that, if the rules are the same for everyone? With `unsafe`: someone has signed to say that they answer for that building work. We'll see it in chapter 21.

:::{note} Before arguing with the inspector
When you get a borrowing error, look for the **third mark**: where it's used for the last time. Often, moving that line up is enough.
:::

::::{div}
:class: afondo
### 8 · The real plans

The plans exist and you can read them. Before checking anything, the compiler translates your program into a simpler one, the **MIR**, in which each line does just one thing. This function:

```text
fn count() -> i32 {
    let mut x = 5;
    let y = &x;
    let z = *y;
    x = z + 1;
    x
}
```

turns into this one, trimmed a little:

```text
bb0: {
    _1 = const 5_i32;                                     // x = 5
    _2 = &_1;                                             // y = &x
    _3 = copy (*_2);                                      // z = *y
    _4 = copy _3;
    _5 = AddWithOverflow(copy _4, const 1_i32);           // z + 1
    assert(!move (_5.1: bool), …) -> [success: bb1, …];   // did it overflow?
}

bb1: {
    _1 = move (_5.0: i32);                                // x = z + 1
    _0 = copy _1;                                         // what it returns
    return;
}
```

There is no `if`, no `for` and no `match` anymore: only **blocks** (`bb0`, `bb1`…) and arrows between them. That's what the compiler uses to ask the three questions. To find out whether the borrow `_2` is alive at a point, it checks whether **following the arrows** leads anywhere that uses `_2`. In `bb1` it no longer does, and that's why `_1` can be changed.

You can see the MIR of any program, already a little simplified, with `rustc --edition 2024 --emit=mir program.rs`. That's how this book has known, chapter by chapter, which variable moves and where it goes.

### 9 · A permit in two stages

By the rules in this chapter, this shouldn't compile:

```text
v.push(v.len());
```

`push` asks for `v` in order to change it, and before it finishes someone looks at it. But it compiles. The inspector has an exception for method calls: the building work **is reserved** at the start and **doesn't begin** until all the data is ready. In the meantime, you can look.

### 10 · The next inspector

This program is correct: if the key is there, it returns its string, and if it isn't, it adds it.

```text
fn find(m: &mut HashMap<i32, String>) -> &mut String {
    if let Some(s) = m.get_mut(&1) {
        return s;
    }
    m.insert(1, String::from("new"));   // E0499
    m.get_mut(&1).unwrap()
}
```

It doesn't compile. Since `s` **leaves** the function, its borrow has to last until the end; and the inspector holds it against the other path too, the one where the key wasn't there.

It has been the famous example for years, and its days are numbered. The new checker is called **Polonius**; it understands that there is no borrow on that path and accepts the program. Since August 2026 it has been [enabled in the nightly version](https://blog.rust-lang.org/2026/08/04/enabling-polonius-alpha-on-nightly) of Rust. In 1.100, the one in this book, the old one is still in charge.

What **won't** change is the three questions. Neither will the example this chapter started with: even with Polonius, the two elements of a `Vec` still don't compile.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Who checks the plans? | The compiler, always | Nobody | Nobody |
| If there is any doubt | No stamp | Go ahead | Go ahead |
| Adding to a list while looking at an element | Doesn't compile | Compiles, and anything can happen | No danger: the element doesn't move |
| Can a **correct** program be rejected? | Yes, sometimes | No | No |
| Can an **incorrect** program slip through? | With this kind of error, no | Yes | You find out when it runs |

Checked with Rust 1.100, GCC 13 and Python 3.13.
:::

## Connections

- **Math.** A medical test can fail in two ways: with a **false positive**, if it alarms a healthy person, or with a **false negative**, if it misses a sick one. The inspector never gives a false negative and, in exchange, accepts giving an occasional false positive. Couldn't the inspector always get it right? No. It has been **proved** that no program can decide, for every other program, whether or not it does a certain thing when it runs. It's a relative of Turing's halting problem.
- **Literature.** *Neither a borrower nor a lender be.* It's the advice given to his son by a character in *Hamlet* who is called, of course, **Polonius**.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"lean","ruta":"/capitulos/nucleo","texto":"Another inspector who reads without running and stamps nothing doubtful. But this one checks proofs."},
{"libro":"c","ruta":"/chapters/undefined-behavior","texto":"Here everything gets stamped. What happens when the building collapses."},
{"libro":"cpp","ruta":"/chapters/references","texto":"It has almost the same rules, written in a manual. And no inspector."},
{"libro":"haskell","ruta":"/capitulos/nombres","texto":"If no data ever changes, there is no building work. And without building work you don't need an inspector."}
]}
```

## What is still missing

The inspector works on the ground and goes home. When the program takes off, **not a trace of them is left**: they cost nothing.

But what about everything else? This book has spent sixteen chapters encouraging you to use small functions, generics, closures, iterators, `Option`… Each `map` is a call, and each call is a frame. A C loop written by hand, with its indices, has none of that.

How much does it cost to write pretty code?

## Exercises

1. **Play the inspector.** From which line to which line does each borrow live? Does it compile?

   ```text
   1  let mut s = String::from("sun");
   2  let a = &s;
   3  let b = &s;
   4  println!("{a}");
   5  println!("{b}");
   6  s.push('!');
   7  println!("{s}");
   ```

2. **Stamp or no stamp?**

   ```text
   (a)  let mut x = 1;  let r = &x;  let n = *r;  x = 2;  println!("{n} {x}");
   (b)  let mut x = 1;  let r = &mut x;  *r += 1;  println!("{x}");  *r += 1;
   (c)  let mut s = String::from("a");  let t = s.as_str();  s.push('b');  println!("{t}");
   (d)  let mut v = vec![1, 2];  for i in 0..v.len() { let n = v[i]; v.push(n); }
   ```

3. **Three ways out.** Fix the program in section 1 in three different ways, so that at the end the list has the 5.

4. **A scary signature.** This function doesn't keep anything from `ana`, and even so the program doesn't compile. Why? Fix it by changing **only the signature**.

   ```text
   fn reward(ana: &mut Student) -> &str {
       ana.grade += 1;
       "congratulations"
   }

   fn main() {
       let mut ana = Student { name: String::from("Ana"), grade: 7 };
       let m = reward(&mut ana);
       println!("{} {} {m}", ana.name, ana.grade);
   }
   ```

5. **Lending less.** Fix the second program in section 6 by changing the method to a function that receives only what it needs.

6. **Adding the first one.** The aim is to add the first number of a list to all the others, itself included. Why doesn't it compile? Fix it.

   ```text
   let mut v = vec![10, 2, 3];
   let p = &v[0];
   for x in v.iter_mut() {
       *x += p;
   }
   ```

::::{div}
:class: afondo
7. **Without waiting for Polonius.** Rewrite `find`, the one from section 10, so that it compiles today. Hint: the `entry` API from chapter 13.

8. **There is no perfect inspector.** Goldbach's conjecture says that every even number greater than 2 is the sum of two primes. Since 1742 nobody has managed to prove it or to find an even number that breaks it. Write `find_counterexample() -> bool`, which tries the even numbers one after another and returns `true` if it finds one that fails. Then use it to write a program such that, if an inspector **always** got it right, they would have settled the conjecture.
::::

## Answers

1. `a`, from line 2 to line 4; `b`, from 3 to 5. Both are for looking, so they can overlap, and on line 6 there are none left. It compiles, and it prints `sun`, `sun` and `sun!`.
2. (a) Stamp: `n` is a copy, and the borrow ends at `*r`. It prints `1 2`. (b) No (E0502): `println!` looks at `x`, and the building work of `r` is still open because it's used afterward. (c) No (E0502): `t` is a borrow of `s`. (d) Stamp: `0..v.len()` is two numbers, calculated at the start, and `n` is a copy.
3. For example, by moving the `println!` up before the `push`; by copying the number, with `let first = list[0];`; or by keeping the position:

   ```text
   let mut list = vec![7, 3];
   let i = 0;
   list.push(5);
   println!("{}", list[i]);
   ```

4. Just one borrow goes in, so Rust assumes that the one that comes out is part of it: as long as `m` is used, the building work on `ana` is still open (E0502). But `"congratulations"` is in the program itself. The signature has to say so: `fn reward(ana: &mut Student) -> &'static str`. It prints `Ana 8 congratulations`.
5. The function receives only the grade, and in the plans you can see that it isn't the age:

   ```text
   fn raise(grade: &mut i32) {
       *grade += 1;
   }
   ```

   And you call it with `raise(&mut ana.grade);`. It prints `17 8`.
6. `p` is borrowed for looking while `iter_mut` changes everything, `p` included (E0502). And rightly so: as soon as it was added to the first one, `p` would become 20, and the others would come out wrong. Copying it is enough: `let p = v[0];`. The list ends up as `[20, 12, 13]`.

::::{div}
:class: afondo
7. `entry` does both things with a single borrow:

   ```text
   fn find(m: &mut HashMap<i32, String>) -> &mut String {
       m.entry(1).or_insert_with(|| String::from("new"))
   }
   ```

8. This program is only incorrect if `find_counterexample` ever returns `true`. To stamp it safely, or to reject it with good reason, you would have to know whether the conjecture is true. Rust's inspector doesn't even try: they see two paths, one of them clashes, and they reject the program (E0506).

   ```text
   fn is_prime(n: u64) -> bool {
       n > 1 && (2..n).all(|d| n % d != 0)
   }

   fn find_counterexample() -> bool {
       let mut n = 4;
       loop {
           if !(2..n).any(|p| is_prime(p) && is_prime(n - p)) {
               return true;
           }
           n += 2;
       }
   }

   fn main() {
       let mut x = 5;
       let y = &x;
       if find_counterexample() {
           x = 6;
       }
       println!("{y}");
   }
   ```
::::
