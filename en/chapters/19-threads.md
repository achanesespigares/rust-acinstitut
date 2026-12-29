---
title: "Threads, channels and Mutex"
subtitle: Two cooks and just one pot
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

A restaurant kitchen can't take on any more work, so you hire a second cook. Each one has **their own notepad** and does their own thing. The pantry belongs to both.

Everything goes smoothly until they both end up at **the same pot**. The first one tastes the broth: it's bland. At that very moment, the second one tastes it too: it's bland. The first one adds a spoonful of salt. The second one adds another.

Neither of them has made a mistake. And the broth is ruined.

Restaurants solve this in two ways. One is that nobody touches anyone else's work: dishes are passed through **a serving window**. The other is to hang **a single ladle** next to the pot: without it in your hand, you don't touch.

## The question

Every program in this book has had just one cook. Your computer has several processors, and almost all of them have been looking on.

Can we put them to work at the same time? And who guarantees that they won't salt the broth twice?

## The idea

Each cook is a **thread**. It has **its own stack**, the notepad with its unfinished business, but **the heap belongs to everyone**.

The danger is that two threads use the same data at the same time and one of them changes it. And that, in this book, was already forbidden: **many visitors or just one builder**. Rust hasn't had to invent anything. They are the rules from chapter 7, applied to more people.

## Building it

### 1 · A helper

:::{tip} Predict
In what order will the three lines be printed?
:::

```rust
use std::thread;

fn main() {
    let helper = thread::spawn(|| {
        println!("peeling potatoes");
    });
    println!("chopping onions");
    helper.join().unwrap();
    println!("dinner is served");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/19-hilos-1.json","config":{"etiqueta":"spawn","idea":"From line 4 on there are two cooks, and each one has its own stack. The number on the arrow says whose turn it is.","titulo":"Two stacks at once","hilos":{"azar":true}}}
```

`thread::spawn` starts a new thread, and you tell it what to do in a closure. `join` means **waiting for it**: until it finishes, you don't get past that point.

That's why “dinner is served” always comes last. And the other two? **There's no telling.** The viewer shows one order, and it could have been the other. For this book it was run ten thousand times in a row: 9997 times the onions came first. **And three times, the potatoes.**

Hold on to those three, because they are what this chapter is about. If you try it a hundred times, you'll swear that it always comes out the same. And the day it really matters, the potatoes will come first.

:::{note} If you don't wait for it
When `main` ends, the program is over, and the helpers vanish halfway through a potato. Try removing the line with the `join`.
:::

### 2 · Taking it along

The helper needs a list that `main` has. A closure can look at what's around it (chapter 15), so it doesn't seem hard:

```rust
use std::thread;

fn main() {
    let v = vec![1, 2, 3];
    let helper = thread::spawn(|| {
        println!("{v:?}");
    });
    helper.join().unwrap();
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/19-hilos-2.json","config":{"etiqueta":"E0373","idea":"The closure asks to borrow v. What's wrong with that, if main waits for the helper on line 8?","titulo":"A loan with no due date"}}
```

The helper is on its own. It could still be looking at `v` when `main` has already gone home and thrown it away. You can see the `join`, but the inspector only reads the front of `spawn` (chapter 17), and it doesn't say there when anyone finishes.

It's fixed with one word: `move`. Let it take the list along.

:::{tip} Predict
The list is on the heap. Who will throw it away now, `main` or the helper?
:::

```rust
use std::thread;

fn main() {
    let v = vec![1, 2, 3];
    let helper = thread::spawn(move || {
        let mut sum = 0;
        for n in &v {
            sum += n;
        }
        sum
    });
    let total = helper.join().unwrap();
    println!("{total}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/19-hilos-3.json","config":{"etiqueta":"move","idea":"The card to the storage unit changes stacks. The storage unit stays where it is.","titulo":"It has taken it along"}}
```

The helper, which is the owner. Look at the block on the heap: not one number has been copied. Only the card has changed hands.

Look at the way back too. What the closure returns, the 6, comes out through the `join`. So what `spawn` gives you is **a receipt**: you exchange it for the dish when it's ready.

### 3 · Lending it half a list

Taking everything along is taking a lot. The natural thing would be for each cook to look at **half the list**, and for the list to still be ours at the end. Someone has to guarantee that the helper will finish in time:

```rust
use std::thread;

fn sum(slice: &[i32]) -> i32 {
    slice.iter().sum()
}

fn main() {
    let v = vec![1, 2, 3, 4];
    let total = thread::scope(|s| {
        let helper = s.spawn(|| sum(&v[..2]));
        let mine = sum(&v[2..]);
        mine + helper.join().unwrap()
    });
    println!("{total}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/19-hilos-4.json","config":{"etiqueta":"scope","idea":"Both of them are inside sum at the same time, each with its own slice. And nobody takes the list along.","titulo":"Both in the same function","hilos":{"orden":"1222"}}}
```

It's `thread::scope`, and its `{ }` is a door that **doesn't open until everyone has come out**. Since the front does say that, the inspector allows the lending. Without `move` and without copying anything.

Two visitors at once to the same list. What if there were twenty? The same. Looking doesn't bother anyone.

### 4 · The serving window

Now, the opposite: nobody shares anything. The dishes go from hand to hand through a **channel**, which has two ends: `tx`, where you put things in, and `rx`, where you take them out.

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        tx.send(String::from("soup")).unwrap();
        tx.send(String::from("bread")).unwrap();
    });
    for dish in rx {
        println!("{dish}");
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/19-hilos-5.json","config":{"etiqueta":"channel","idea":"Watch the window, and who owns each block on the heap.","titulo":"A dish changes hands","hilos":{"orden":"11211111"}}}
```

The `for` **waits** if the window is empty, and ends when there is nobody left on the other side.

:::{tip} Predict
The cook passes a dish through the window and then wants to take one last look at it. Can they?
:::

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let dish = String::from("soup");
        tx.send(dish).unwrap();
        println!("{dish}");
    });
    println!("{:?}", rx.recv());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/19-hilos-6.json","config":{"etiqueta":"E0382","idea":"Another cook could be eating it.","titulo":"What you pass on is no longer yours"}}
```

No. It's the oldest error in the book, the E0382 from chapter 6: what is handed over **moves**. That rule, which looked like a quirk, now stops two threads from having the same dish.

### 5 · Two at the same pot

The moment has come. They both add salt to the same broth:

```rust
use std::thread;

fn main() {
    let mut salt = 0;
    thread::scope(|s| {
        s.spawn(|| {
            salt += 1;
        });
        s.spawn(|| {
            salt += 1;
        });
    });
    println!("{salt}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/19-hilos-7.json","config":{"etiqueta":"E0499","idea":"Two builders at once in the same place.","titulo":"Rust won't let you salt it twice","traduce":{"argument requires that `salt` is borrowed for `'1`":"the thread may be using `salt` until the `scope` ends","has type `&'1 Scope<'1, '_>`":"the `scope`: the compiler calls its lifetime `'1`"}}}
```

And would that be so bad? They only add one. But `salt += 1` is **three steps**: read, add and store. And one cook's steps can slip in between the other's:

| One cook | The other | `salt` |
|---|---|---|
| reads 0 | | 0 |
| | reads 0 | 0 |
| adds: gets 1 | | 0 |
| | adds: gets 1 | 0 |
| stores 1 | | 1 |
| | stores 1 | **1** |

Two spoonfuls, and only one has been counted. It's a **data race**. This same program, in C and with a million spoonfuls each, compiles without a single warning. It should give two million. These are five runs in a row:

```text
1120266
1378707
1026940
988088
1332369
```

A different number each time. None of them is the right one. And in one, **more than half** were lost.

In Rust there are no data races. It isn't that they're rare: **they don't compile**.

### 6 · Just one ladle

But sometimes you really do have to share the pot. Then you hang up a ladle: a **`Mutex`**, short for *mutual exclusion*.

:::{tip} Predict
The second cook arrives when the first one has the ladle in hand. What do they do?
:::

```rust
use std::sync::Mutex;
use std::thread;

fn main() {
    let salt = Mutex::new(0);
    thread::scope(|s| {
        s.spawn(|| {
            let mut ladle = salt.lock().unwrap();
            *ladle += 1;
        });
        s.spawn(|| {
            let mut ladle = salt.lock().unwrap();
            *ladle += 1;
        });
    });
    println!("{}", salt.into_inner().unwrap());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/19-hilos-8.json","config":{"etiqueta":"Mutex","idea":"Watch thread 3. It arrives at a bad moment.","titulo":"Wait your turn","hilos":{"orden":"1111233223"}}}
```

They wait. `lock` asks for the ladle and, if someone else has it, **stays there** until it's back on the hook. Now you get two, always.

Rust's `Mutex` has two things that you won't find in almost any other language:

- **You can't forget it.** The data is *inside* the `Mutex`. Without asking for the ladle there is no way to get to it.
- **It gives itself back.** You don't have to write anything: when the variable `ladle` disappears, as the `{ }` close, it goes back to its place.

Does it ring a bell? It's the doorkeeper from `RefCell` (chapter 16), with a better temper: they don't make a scene when someone arrives at a bad time. They just make that person wait.

### 7 · A license to leave the kitchen

With `scope`, threads can borrow the `Mutex`. With `spawn`, they can't: each one has to **be an owner**. Several owners of the same data? That was `Rc`.

```rust
use std::rc::Rc;
use std::thread;

fn main() {
    let kitty = Rc::new(5);
    let other = Rc::clone(&kitty);
    thread::spawn(move || {
        println!("{other}");
    });
    println!("{kitty}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/19-hilos-9.json","config":{"etiqueta":"E0277","idea":"Nobody is going to change the kitty. Why isn't it allowed?","titulo":"An Rc can't travel","traduce":{"within this `{closure@program.rs:7:19: 7:26}`":"inside this closure","`Rc<i32>` cannot be sent between threads safely":"an `Rc<i32>` can't safely go from one thread to another"}}}
```

The kitty doesn't change, but **the counter** on the door does: it adds one each time a copy of the card is made. Two threads at once, and there's our lost spoonful again. A counter that falls short tears the house down with people inside.

And how does the compiler know? Through a **license**, a trait (chapter 14) called **`Send`**: “it can go from one thread to another”. Almost every type has it, and it's handed out automatically. `Rc` doesn't have it.

The one that does have it is **`Arc`**: an `Rc` whose counter can take the jostling. It costs a little more, and that's why both exist. You'll see the pair `Arc<Mutex<…>>`, several owners and one ladle, everywhere:

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let salt = Arc::new(Mutex::new(0));
    let theirs = Arc::clone(&salt);
    let helper = thread::spawn(move || {
        *theirs.lock().unwrap() += 1;
    });
    helper.join().unwrap();
    println!("{}", salt.lock().unwrap());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/19-hilos-10.json","config":{"etiqueta":"Arc<Mutex>","idea":"Just one pot, on the heap, with two owners: one on each stack.","titulo":"Several owners and one ladle"}}
```

### 8 · Which one do I choose?

| I want the thread to… | I use |
|---|---|
| **look at** something of mine, and come back | `thread::scope`, and a borrow |
| **keep** something | `thread::spawn`, and `move` |
| **pass me** things as it goes | A channel |
| **change** something that belongs to everyone | `Mutex`, and an `Arc` if there is no `scope` |

In that order. Sharing a pot is the last thing to try.

::::{div}
:class: afondo
### 9 · When everyone is waiting

Rust prevents data races. It doesn't prevent this:

```text
// one cook
let a = pot.lock().unwrap();
let b = pan.lock().unwrap();

// the other
let b = pan.lock().unwrap();
let a = pot.lock().unwrap();
```

Each one takes a ladle and waits for the other's. Forever. It's a **deadlock**: the program doesn't fail, doesn't warn, doesn't do anything. It compiles perfectly.

The recipe is an obvious one: **have everyone take them in the same order**.

### 10 · Other ladles

- **`RwLock`** tells visitors and builders apart: it lets many in to look, or just one to change. Chapter 7, with a line at the door.
- **`AtomicI32`** and company do the `+= 1` in a single step, without a ladle: `salt.fetch_add(1, Ordering::Relaxed)`. The counter in an `Arc` is one of these.
- **The `unwrap` in `lock().unwrap()`** is there in case a thread panics with the ladle in its hand. The `Mutex` is left **poisoned**, and the others find out: whatever is in the pot may be half done.

There is a second license, **`Sync`**: “several threads can look at it at once”. A `Mutex<i32>` has it; a `RefCell<i32>` doesn't, because its doorkeeper's notebook can't take the jostling either.

### 11 · How much do you gain?

Less than it seems. Nine cooks don't make a roast nine times faster: the oven takes as long as it takes.

If a part $p$ of the work can be split up and the rest can't, with $n$ cooks you go, at most,

$$\frac{1}{(1-p) + \dfrac{p}{n}}$$

times faster. It's **Amdahl's law**. If 90% can be split up, with ten cooks you won't even go six times faster. And with a million, you won't reach ten.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Two threads really at the same time? | Yes | Yes | In the standard version, they take turns |
| Two threads change the same data | Doesn't compile | Compiles, and goes wrong | You can, and nobody warns you |
| Forgetting the ladle | Impossible: the data is inside | Compiles | You can, and nobody warns you |
| Giving the ladle back | On its own | You do it | On its own, with `with` |
| The serving window | `mpsc` | You make your own | `queue.Queue` |

Checked with Rust 1.100, GCC 13 and Python 3.13. Since 3.14, Python also officially supports [a version without turns](https://peps.python.org/pep-0779/), which has to be installed separately.
:::

## Connections

- **Math.** Why isn't it enough to test the program many times? Count the possible orders. With two threads of 3 steps each, there are $\binom{6}{3} = 20$. With 10 steps, $\binom{20}{10} = 184{,}756$. And a real program takes millions of steps. You can test a thousand orders and have the bad one be number one thousand and one.
- **History.** Between 1985 and 1987, a radiation therapy machine, the **Therac-25**, gave six patients brutal doses of radiation. Several of them died. One of the bugs was a race: it only showed up if the operator corrected the data **very quickly**. That's why nobody found it when testing the machine. The [investigation](https://web.mit.edu/6.033/2004/wwwdocs/papers/Therac_1.html) is still studied today.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"sql","ruta":"/chapters/transactions","texto":"The same pot, with a thousand people in front of it. A database is, to a large extent, a system for handing out ladles."},
{"libro":"go","ruta":"/capitulos/canales","texto":"A whole language built around the serving window."},
{"libro":"haskell","ruta":"/capitulos/stm","texto":"What if instead of waiting, you try it, and if someone crossed your path you do it again?"},
{"libro":"cpp","ruta":"/chapters/threads","texto":"The same threads and the same ladles. But the ladle is outside the pot, and you can forget it."}
]}
```

## What is still missing

A restaurant with ten thousand tables. Do we hire ten thousand cooks? Each one needs a burner, a notepad, a salary. They don't fit.

And besides, look at what they're doing. This one is waiting for the water to boil. That one is waiting for the cake to rise. The one over there is waiting for someone to bring the fish. Ten thousand cooks **with their arms folded**, staring at the oven.

A single cook, if they were smart, would put the water on to boil and, in the meantime, **do something else**.

## Exercises

1. **What can be printed?** Of these six outputs, which are possible?

   ```text
   let a = thread::spawn(|| println!("A"));
   let b = thread::spawn(|| println!("B"));
   a.join().unwrap();
   println!("C");
   b.join().unwrap();
   ```

   `ABC` · `ACB` · `BAC` · `BCA` · `CAB` · `CBA`

2. **Does it compile?** In all of them, `let mut v = vec![1, 2, 3];`.

   ```text
   (a)  let h = thread::spawn(move || v.len());
        println!("{v:?}");
   (b)  thread::scope(|s| { s.spawn(|| println!("{v:?}")); println!("{v:?}"); });
   (c)  thread::scope(|s| { s.spawn(|| v.push(4)); s.spawn(|| v.push(5)); });
   (d)  thread::scope(|s| { s.spawn(|| v.push(4)); });
        println!("{v:?}");
   ```

3. **Four cooks.** Add up the numbers in a list with four threads. Hint: `v.chunks(n)` gives the slices, `n` at a time, and the receipts can be stored in a `Vec`.

4. **The restaurant that never closes.** Two cooks use the same window, each with their own copy of `tx`. The dishes arrive, but the program **never ends**. Why? Fix it with one line.

   ```text
   let (tx, rx) = mpsc::channel();
   for name in ["Ana", "Luis"] {
       let theirs = tx.clone();
       thread::spawn(move || theirs.send(name).unwrap());
   }
   for dish in rx {
       println!("{dish}");
   }
   ```

5. **Ladle and all.** Two threads run this, and they use a `Mutex`. At the end, `salt` is sometimes 2 and sometimes 1. How can that be?

   ```text
   let n = *salt.lock().unwrap();
   *salt.lock().unwrap() = n + 1;
   ```

6. **Who has the license?** Which of these types can be taken to another thread? `i32`, `String`, `Rc<String>`, `Arc<String>`, `Vec<Rc<i32>>`, `Mutex<i32>`.

::::{div}
:class: afondo
7. **Breaking the deadlock.** The program in section 9 doesn't necessarily get stuck every time. What does it depend on? Write it out in full, with a `thread::sleep` that makes it get stuck **for certain**, and then fix it.

8. **Eighteen out of twenty.** Two threads do `salt += 1`, each in its three steps: read, add and store. There are 20 possible orders. In how many does it turn out right?
::::

## Answers

1. `ABC`, `ACB` and `BAC`. The only sure thing is that the A comes before the C, because there is a `join` in between. The B comes whenever it likes.
2. (a) No (E0382): the thread has taken `v` along. (b) Yes: two visitors. (c) No (E0499): two builders. (d) Yes: just one builder, and when `main` looks, the `scope` has already ended.
3. With a `scope`, which allows lending:

   ```text
   let v: Vec<i32> = (1..=100).collect();
   let total: i32 = thread::scope(|s| {
       let receipts: Vec<_> = v.chunks(25).map(|t| s.spawn(move || t.iter().sum::<i32>())).collect();
       receipts.into_iter().map(|r| r.join().unwrap()).sum()
   });
   println!("{total}");   // 5050
   ```

   You do need the `collect` in the middle: without it, the queue is lazy and no thread would start until the previous one had finished.
4. The `for` ends when there is **no** sender left, and there is one left: the original `tx`, which is still in `main` without anyone using it. You throw it away before the `for`, with `drop(tx);`.
5. The ladle is taken twice, and **it's put back in between**. One reads 0 and puts it back; the other reads 0 and puts it back; and each one stores 1. It isn't a data race, but it is a race. You have to do it all without putting it back: `*salt.lock().unwrap() += 1;`. Rust saves you from memory bugs. It doesn't save you from logic bugs.
6. All of them except `Rc<String>` and `Vec<Rc<i32>>`. The license is inherited: one part without a license is enough for the whole not to have it.

::::{div}
:class: afondo
7. It depends on both of them getting to the second ladle when the other one already has its own. If one is far ahead, nothing happens. With a pause in the middle, it gets stuck for certain:

   ```text
   let pot = Mutex::new(0);
   let pan = Mutex::new(0);
   thread::scope(|s| {
       s.spawn(|| {
           let _a = pot.lock().unwrap();
           thread::sleep(Duration::from_millis(100));
           let _b = pan.lock().unwrap();
       });
       s.spawn(|| {
           let _b = pan.lock().unwrap();
           thread::sleep(Duration::from_millis(100));
           let _a = pot.lock().unwrap();
       });
   });
   ```

   You fix it by having the second one also take the pot first and then the pan.
8. In **two**. For no spoonful to be lost, one has to read when the other has already stored. That is, either the first one goes through completely and then the second one does, or the other way around. In the other eighteen, both read the same 0.
::::
