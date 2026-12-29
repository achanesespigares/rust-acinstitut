---
title: "unsafe and Miri"
subtitle: A door the inspector doesn't go through
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

Somewhere in your home there's a little door with a lightning bolt painted on it. It's **the electrical panel**, and inside there are wires that can kill you. You probably haven't opened it in years.

And yet you use electricity a hundred times a day. You flip the **light switch** without thinking. You let a two-year-old play with it, turning it on and off forty times in a row. And nothing happens.

The danger hasn't gone away: it's **locked up**. One day, someone who knew what they were doing opened the door, touched the wires, closed it again and left a switch on the outside that **nobody can possibly get hurt with**.

That's why, if a child gets a shock from a light switch, it isn't the child's fault. It's **the electrician's**.

## The question

We've spent twenty chapters with an inspector who doesn't let anything slide. And yet someone wrote `Vec`, which asks for storage units and gives them back, and `Mutex`, which lets you change something that belongs to everyone.

How did they do it? What happens when you really do have to **touch the wires**?

## The idea

**`unsafe`** is the door of the panel. You sign for whatever you write inside its braces: “this is something the compiler can't check; **I've checked it myself**”.

And there are two rules:

- **Inside**, as little as possible.
- **Outside**, a switch: a perfectly ordinary function that nobody can get hurt with, no matter how hard they try.

There's also a device for testing the wires. It's called **Miri**.

## Building it

### 1 · Just five things

Let's start with what `unsafe` **isn't**.

:::{tip} Predict
Lending out an item and, with the loan still alive, making the list longer. You already know that you can't. What about inside an `unsafe`?
:::

```rust
fn main() {
    let mut list = vec![7, 8];
    let first = &list[0];
    unsafe {
        list.push(9);
    }
    println!("{first}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/21-unsafe-1.json","config":{"etiqueta":"E0502","idea":"The usual error, the one from chapter 7. Does the unsafe silence it?","titulo":"The inspector is still there"}}
```

No, not there either. `unsafe` **doesn't fire the inspector**: they keep checking everything they know how to check. In fact, they warn you that this `unsafe` isn't needed (*unnecessary `unsafe` block*): there was no door to open there.

What it does is allow [five things](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html) that are forbidden outside it:

| With `unsafe` you can… | |
|---|---|
| Follow a **raw pointer** | Section 2 |
| Call an **`unsafe` function** | Section 7 |
| Use a **global variable** that changes, `static mut` | Exercise 5 |
| Sign a **dangerous license**, like the `Send` in chapter 19 | Almost never |
| Read a field of a `union` | Almost never |

Five, and not one more.

### 2 · An address on a slip of paper

A loan is a visitor, and the inspector has them on the list, and knows when they come in and when they leave.

A **raw pointer** is something else. It's **an address jotted down on a slip of paper**. Nobody keeps an eye on it. It may lead to your storage unit, or to somebody else's, or to a vacant lot.

```rust
fn main() {
    let mut grade = 7;
    let p = &raw mut grade;
    *p = 8;
    println!("{grade}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/21-unsafe-2.json","config":{"etiqueta":"E0133","idea":"There are two suspicious lines, 3 and 4. The compiler complains about just one.","titulo":"Jotting it down and going there","traduce":{"dereference of raw pointer":"a raw pointer is followed here","dereference of raw pointer is unsafe and requires unsafe block":"following a raw pointer is dangerous, and it has to be done inside an `unsafe`"}}}
```

Line 3 doesn't bother the compiler. **Jotting down an address costs nothing**. The dangerous part is **going there**.

So let's go, and sign for it:

```rust
fn main() {
    let mut grade = 7;
    let p = &raw mut grade;
    unsafe {
        *p = 8;
    }
    println!("{grade}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/21-unsafe-3.json","config":{"etiqueta":"*mut","idea":"p isn't a loan: it's an address. Its type is written *mut i32.","titulo":"Going to the address on the slip"}}
```

It went well, because the address was good. There are two kinds of slip: `*mut i32`, for changing what's there when you arrive, and `*const i32`, just for looking.

### 3 · An old slip

:::{tip} Predict
The book is given back on line 6, and on line 7 we go looking for it. Does it compile? What does it print?
:::

```rust
fn main() {
    let p;
    {
        let book = Box::new(7);
        p = &raw const *book;
    }
    println!("{}", unsafe { *p });
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/21-unsafe-4.json","config":{"etiqueta":"old slip","azar":true,"idea":"Look at where p points when the braces close on line 6.","titulo":"A storage unit that is no longer yours"}}
```

It compiles, and it ends with code 0, as if nothing had happened. And what it prints is **utter nonsense**. If you run it yourself, you'll get some other nonsense.

The storage unit was given back, but nobody told the slip of paper. And line 7 has walked into a place that is no longer its own.

With a loan, the inspector would have stopped you in your tracks: it's the E0597 from chapter 7. With a raw pointer, you had signed for it.

This is called **undefined behavior**. And the bad part isn't that it goes wrong. The bad part is that **it doesn't tell you**.

### 4 · Miri

So how do you find a bug that doesn't tell you it's there? With a device that tests the wires.

**Miri** runs your program, but it doesn't hand it to the processor: it does the reading itself, line by line. And it keeps a notebook with every storage unit that is asked for, every one that is given back, and who has permission to go in.

It comes with the *nightly* version of Rust. In a Cargo project, this is how you install it and use it:

```text
$ rustup toolchain install nightly --component miri
$ cargo +nightly miri run
```

This is the same program as before, but now it's Miri that runs it:

```rust
fn main() {
    let p;
    {
        let book = Box::new(7);
        p = &raw const *book;
    }
    println!("{}", unsafe { *p });
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/21-unsafe-5.json","config":{"etiqueta":"Miri","azar":true,"miri":"solo","idea":"The same program. It kept quiet before; now it doesn't.","titulo":"The device beeps"}}
```

Where it was asked for, where it was given back, and where it was used when it no longer should have been. **Three lines, and the bug is in plain sight.**

But it doesn't work miracles:

- **It only tests the outlets you use.** If your program doesn't go through a line, neither does Miri.
- **It's slow.** A loop that goes around a hundred thousand times, which takes less than a thousandth of a second, took Miri about five seconds.
- **If it beeps, there's a bug. If it stays quiet**, there may still be one.

### 5 · “But it works”

At least the old slip gave you a weird number. This other program passes `sum` **two builders in the same place**, something the inspector would never have allowed. We've sneaked it in with an `unsafe`.

:::{tip} Predict
`a` and `b` are the same number, `x`. What does `sum` return?
:::

```rust
#[inline(never)]
fn sum(a: &mut i32, b: &mut i32) -> i32 {
    *a = 1;
    *b = 2;
    *a
}

fn main() {
    let mut x = 0;
    let p = &raw mut x;
    let r = unsafe { sum(&mut *p, &mut *p) };
    println!("{r}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/21-unsafe-6.json","config":{"etiqueta":"two builders","miri":true,"idea":"Both loans go to x. Go all the way to the end, and then keep going: Miri runs it.","titulo":"It gives 2. Is that all?","traduce":{"trying to retag from <1> for Unique permission at alloc1[0x0], but that tag does not exist in the borrow stack for this location":"a builder that no longer has permission is about to be used","<1> was created by a SharedReadWrite retag":"the first builder is made here","<1> was later invalidated by a Unique retag":"the second one is made here, in the same place, and the first one loses its permission","this error occurs as part of function-entry retag":"and here the first one is about to be used"}}}
```

It gives 2, which is what you expected. Miri complains, but you've tried it and **it works**. So what?

Now compile it with `-O`, without touching a single letter:

```text
$ rustc --edition 2024 -O program.rs
$ ./program
1
```

**One.** The same program, two results. (The `#[inline(never)]` just asks for `sum` not to be copied into `main`, like in chapter 18. It's easier to see this way.)

To understand it, we have to look at the sheet on the fridge. On the right is the same function, but with raw pointers:

```rust
pub fn with_loans(a: &mut i32, b: &mut i32) -> i32 {
    *a = 1;
    *b = 2;
    *a
}

pub unsafe fn with_slips(a: *mut i32, b: *mut i32) -> i32 {
    unsafe {
        *a = 1;
        *b = 2;
        *a
    }
}
```

```{anywidget} ../widgets/ensamblador.mjs
{"archivo":"datos/ensamblador/21-unsafe-7.json","config":{"etiqueta":"with -O","titulo":"Just one instruction changes","idea":"rdi is the address of a; rsi, the address of b. What is returned goes in eax.","antes":"Both of them have to return whatever is in a. Will they look at it?","fichas":[{"fn":"with_loans","rotulo":"With loans"},{"fn":"with_slips","rotulo":"With raw pointers"}],"despues":"The one with the loans <b>doesn't look at <code>a</code> again</b>: it takes for granted that it's still 1","notas":[["Writes a 1 in <code>a</code>","Writes a 2 in <code>b</code>","Returns a 1, without looking: it's what it has just written","Goes back"],["Writes a 1 in <code>a</code>","Writes a 2 in <code>b</code>","Goes to <code>a</code> and reads what's there. Just in case","Goes back"]]}}
```

The compiler has read the signature: **two `&mut`**. Two builders. And since chapter 7 there has been a sacred rule: there are never two builders in the same place. So `a` and `b` are different things, changing `b` doesn't change `a`, and there's no need to look again.

The reasoning is flawless. You're the one who lied. And **it believed you**.

That's why, with `unsafe`, “I've tried it and it works” is worth nothing. It works today, without `-O` and with this version.

### 6 · The light switch

In chapter 17, the inspector couldn't see that two halves of a list **don't overlap** (E0499), and a function from the library, `split_at_mut`, came to the rescue. Let's open it up. Inside, it looks more or less like this:

```rust
fn split(v: &mut [i32], i: usize) -> (&mut [i32], &mut [i32]) {
    let n = v.len();
    assert!(i <= n);
    let p = v.as_mut_ptr();
    // SAFETY: both slices are inside v, and they don't overlap.
    unsafe {
        let a = std::slice::from_raw_parts_mut(p, i);
        let b = std::slice::from_raw_parts_mut(p.add(i), n - i);
        (a, b)
    }
}

fn main() {
    let mut grades = [5, 6, 7, 8];
    let (ana, luis) = split(&mut grades, 2);
    ana[0] = 10;
    luis[0] = 9;
    println!("{grades:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/21-unsafe-8.json","config":{"etiqueta":"light switch","miri":true,"idea":"v goes in whole, and two loans come out, one for each half.","titulo":"split_at_mut, from the inside"}}
```

`from_raw_parts_mut` makes a loan out of an address and a number of items, and `p.add(i)` is the address that is `i` items further along. Both are dangerous. But look at how everything around them is done:

- **`assert!`** checks that the cut falls within the list. If it doesn't, there's a panic: ugly, but harmless. It's the cover on the outlet.
- **`// SAFETY:`** explains why it's all right. It isn't for the compiler. It's for the next electrician, who may well be you a year from now.
- The signature just says **`fn`**. It's a light switch: flip it however you like, and you won't get hurt.

That's how `Vec`, `Rc`, `Mutex` and `HashMap` are made. That's why you've been using them for twenty chapters **without writing `unsafe` even once**.

### 7 · The electrician's rules

1. **You almost never need it.** You can go for years programming in Rust without opening that door.
2. **As little as possible.** The smaller the `unsafe`, the fewer wires to check.
3. **Sign it.** Above every `unsafe`, a `// SAFETY:` that says why it's all right.
4. **If you can't check it, put up a sign.** Write `unsafe fn`: it's a switch with bare wires and a warning sign. Whoever calls it will have to sign for it themselves. For example, `v.get_unchecked(i)` is like `v[i]`, but without looking at whether the index is within the list.
5. **Run Miri on it.** Always.

::::{div}
:class: afondo
### 8 · A handmade `Box`

You can now build the things you've been using all through the book. This `MyBox` is a `Box` that only works for numbers:

```rust
use std::alloc::{Layout, alloc, dealloc};

struct MyBox {
    p: *mut i32,
}

impl MyBox {
    fn new(n: i32) -> MyBox {
        let space = Layout::new::<i32>();
        // SAFETY: space isn't zero-sized, and we only write if we got it.
        unsafe {
            let p = alloc(space) as *mut i32;
            assert!(!p.is_null());
            *p = n;
            MyBox { p }
        }
    }

    fn view(&self) -> &i32 {
        // SAFETY: p is ours, and it lives until the drop.
        unsafe { &*self.p }
    }
}

impl Drop for MyBox {
    fn drop(&mut self) {
        let space = Layout::new::<i32>();
        // SAFETY: it was asked for in new, and drop only happens once.
        unsafe { dealloc(self.p as *mut u8, space) }
    }
}

fn main() {
    let c = MyBox::new(7);
    println!("{}", c.view());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/21-unsafe-9.json","config":{"etiqueta":"MyBox","miri":true,"idea":"The block has no owner written on it: for the compiler, p is just an address. We're the ones who supply the owner, with drop.","titulo":"Asking for it and giving it back"}}
```

`alloc` asks for the storage unit, and `dealloc` gives it back. They're the `malloc` and `free` of C. The difference is in the **`drop`**: whoever uses your `MyBox` doesn't have to remember anything.

### 9 · The bug may be on the outside

Someone wants to copy boxes, and adds an innocent line: `#[derive(Clone)]`. There isn't a single `unsafe` in it.

```rust
#[derive(Clone)]
struct MyBox {
    p: *mut i32,
}

impl Drop for MyBox {
    fn drop(&mut self) {
        // SAFETY: each p has just one owner... right?
        unsafe { drop(Box::from_raw(self.p)) }
    }
}

fn main() {
    let a = MyBox { p: Box::into_raw(Box::new(7)) };
    let b = a.clone();
    println!("{}", a.p == b.p);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/21-unsafe-10.json","config":{"etiqueta":"two owners","idea":"a and b have the same address jotted down. How many times is the storage unit given back?","titulo":"The copy of the slip"}}
```

(`into_raw` takes the address out of a `Box`, and `from_raw` makes the `Box` again.)

`clone` has copied **the slip of paper**, not the storage unit. Now there are two owners, and both of them give it back. The system notices and stops the program.

Where is the bug? On line 1, the most harmless of them all. What has been broken is a rule that **wasn't written down anywhere**: each address has just one owner. That's why one line of `unsafe` forces you to go over **everything that touches its data**.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Touching memory with your bare hands | Inside an `unsafe` | On any line | With the `ctypes` module |
| Who answers for it | Whoever signs | You, always | Whoever imports `ctypes` |
| If there's a bug, where do I look? | In the `unsafe` blocks and whatever they touch | In the whole program | In whatever uses `ctypes` |
| The device | Miri | Valgrind, `-fsanitize` | – |

In C, **the whole house is the electrical panel**. And even Python has its little door: `ctypes.string_at(0)` brings the program down.
:::

## Connections

- **Math.** There's a principle in logic called *ex falso quodlibet*: from something false, **anything** follows. The story goes that Bertrand Russell was challenged to prove that, if $1 = 2$, he was the Pope. “The Pope and I are two”, he replied. “Since two equals one, **the Pope and I are one**”. That's exactly what happened in section 5: you gave the compiler a false premise, and its reasoning was perfect.
- **Electricians make mistakes too.** In November 2026, a team at Microsoft published the bugs it had found [inside Rust's own library](https://microsoft.com/en-us/security/blog/2026/11/09/forge-lab-uses-agentic-tools-to-identify-memory-safety-issues-in-rust). With some of them, a program without a single `unsafe` was enough to cause undefined behavior. It isn't the fault of whoever flips the switch: it's the fault of whoever did the wiring. And it can be fixed **once, for everyone**.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/chapters/undefined-behavior","texto":"Undefined behavior, on its home turf. There's no door to open there: you're already inside."},
{"libro":"lean","ruta":"/capitulos/negacion","texto":"From something false, anything follows. Here it's a tactic, and it's used every day."},
{"libro":"haskell","ruta":"/capitulos/io","texto":"It has a door too, and you can read the sign from a long way off: unsafePerformIO."},
{"libro":"go","ruta":"/capitulos/punteros","texto":"Here it's a whole package. In case there was any doubt, it's called unsafe."}
]}
```

## What is still missing

The `MyBox` from section 8 is well made. Miri hasn't said a word. And even so, anyone can write this, **without any `unsafe`**:

```text
let mut c = MyBox::new(7);
c.p = &raw mut something_else;
```

And at the end, `drop` will try to give back a storage unit that it never asked for.

We've put in the door, the sign and the switch. What we haven't put in is **the lock**. The whole program is in a single file, and inside a file everyone sees everything. How do you lock a panel so that nobody can stick their hand in?

## Exercises

1. **Does it compile?**

   ```text
   (a)  let n = 7;
        let p = &raw const n;
        println!("{}", p.is_null());

   (b)  let n = 7;
        let p = &raw const n;
        println!("{}", *p);

   (c)  unsafe {
            let x: i32 = "hello";
        }
   ```

2. **Do you have to sign?** Say whether you need an `unsafe` for: (a) jotting down an address on a slip of paper; (b) reading what's at that address; (c) calling `split_at_mut`; (d) calling `get_unchecked`.

3. **One too many.** What does this program print? And what will Miri say?

   ```text
   let grades = [7, 8, 9];
   let p = grades.as_ptr();
   for i in 0..=3 {
       println!("{}", unsafe { *p.add(i) });
   }
   ```

4. **Without the cover.** Take the `assert!` out of `split`, call `split(&mut grades, 9)` and compile with `-O`. How many items do you think Luis's slice will have?

5. **The salt, again.** Two cooks and one pot. I ran this program and it printed a 2. Is it all right? How would you fix it?

   ```text
   static mut SALT: i32 = 0;

   fn add_salt() {
       unsafe {
           SALT += 1;
       }
   }

   fn main() {
       let a = thread::spawn(add_salt);
       let b = thread::spawn(add_salt);
       a.join().unwrap();
       b.join().unwrap();
       println!("{}", unsafe { SALT });
   }
   ```

6. **Whose fault is it?** A friend gives you this function. You call it with an empty list, and your program starts doing strange things. Who made the mistake? How do you fix it?

   ```text
   fn first(v: &[i32]) -> i32 {
       unsafe { *v.as_ptr() }
   }
   ```

::::{div}
:class: afondo
7. **Your own light switch.** Write `fn swap(v: &mut [i32], i: usize, j: usize)`, which swaps two items using raw pointers. Make it impossible to get hurt with it, and give it its `// SAFETY:`.

8. **Copying the box, properly.** Fix the `MyBox` from section 9 so that it can be copied. Hint: take out the `derive` and write the `impl Clone` yourself.
::::

## Answers

1. (a) Yes. Asking a slip of paper whether it's blank (`is_null`) isn't going anywhere. (b) No: E0133, here you do go there. (c) No: E0308. `unsafe` doesn't change the types.
2. (a) No. (b) Yes. (c) No: it's a light switch. (d) Yes: it's an `unsafe fn`.
3. It prints `7`, `8`, `9` and **anything at all**: on my computer, a 0. Miri lets the first three through and stops at the fourth, because the list takes up twelve bytes and that number starts at the thirteenth.
4. According to the program, **18,446,744,073,709,551,611**. `n - i` is $4 - 9$, and a `usize` can't be negative: with `-O`, it wraps around (chapter 3). Luis thinks he has eighteen quintillion grades, and he can write in all of them. That's what the `assert!` prevents.
5. No. It printed a 2 **by luck**. It's the data race from chapter 19: both of them can taste the broth at the same time. Miri sees it right away: `Data race detected`. It's fixed with a ladle, and without `unsafe`:

   ```text
   static SALT: Mutex<i32> = Mutex::new(0);

   fn add_salt() {
       *SALT.lock().unwrap() += 1;
   }
   ```

6. Your friend. Their function just says `fn`: it promised to be a light switch, and with an empty list it gives you a shock. They can add `assert!(!v.is_empty())`, return an `Option<i32>` or, if they don't want to check anything, declare it `unsafe fn` and put up the sign.

::::{div}
:class: afondo
7. With the `assert!`, nobody can go outside the list:

   ```text
   fn swap(v: &mut [i32], i: usize, j: usize) {
       assert!(i < v.len() && j < v.len());
       let p = v.as_mut_ptr();
       // SAFETY: i and j are inside v, and v is ours for as long as the function lasts.
       unsafe {
           let x = *p.add(i);
           *p.add(i) = *p.add(j);
           *p.add(j) = x;
       }
   }
   ```

   And what if `i` and `j` are the same? Nothing goes wrong then either, and it's worth having thought about it.

8. Copying the box isn't copying the slip of paper. It's asking for **another storage unit** and copying what's inside:

   ```text
   impl Clone for MyBox {
       fn clone(&self) -> MyBox {
           // SAFETY: p is ours, and it lives until the drop.
           let n = unsafe { *self.p };
           MyBox { p: Box::into_raw(Box::new(n)) }
       }
   }
   ```
::::
