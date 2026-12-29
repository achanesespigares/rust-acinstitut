---
title: "async and await"
subtitle: Nobody stands there staring at the toaster
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

Breakfast for one: coffee and toast. The coffee takes five minutes to brew. The toast takes four. How long does it take you in all?

If you said nine, I picture you standing in the kitchen, with your arms folded, **staring at the toaster**. Nobody has breakfast like that. You put the coffee on and, while it's brewing, you put the bread in. In five minutes you're sitting down.

And there's still only **one** of you. You haven't grown another pair of arms. The thing is that a breakfast is mostly a matter of **waiting**. And you can wait for several things at once.

There's just one detail to take care of: when you come back to each recipe, remembering where you were. That's what **the bookmark** was invented for.

## The question

Threads were more cooks. But if all they're going to do is stare at the oven, what do we want more of them for?

Can you write a function that stops **halfway**, lets us do something else and then picks up where it left off?

## The idea

An ordinary function, once it starts, doesn't let go of the kitchen until it ends. An **`async`** function is a recipe with a bookmark. At each **`.await`** it can stop: it leaves the bookmark in, steps aside, and the kitchen is free.

Someone goes from recipe to recipe asking “**is it ready yet?**”. There are only two answers:

- **`Pending`**: not yet.
- **`Ready`**: done, here it is.

And that's it. Everything else is details.

## Building it

### 1 · A recipe is not a dish

:::{tip} Predict
What does this program print?
:::

```rust
async fn toast() {
    println!("the toast pops up");
}

fn main() {
    println!("good morning");
    toast();
    println!("where is the toast?");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/20-async-1.json","config":{"etiqueta":"async","idea":"Line 7 calls toast. Or does it?","titulo":"A function that does nothing"}}
```

There is no toast. Calling an `async` function **doesn't run it**: it gives you the recipe. That's called a **future**.

The compiler suspects as much, and says so in the warning: *futures do nothing unless you `.await` or poll them*. In other words, they do nothing unless someone waits for them or asks them.

So let's wait for it:

```rust
async fn toast() {
    println!("the toast pops up");
}

fn main() {
    toast().await;
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/20-async-2.json","config":{"etiqueta":"E0728","idea":"What is main missing?","titulo":"main has no bookmark","traduce":{"this is not `async`":"`main` isn't `async`","only allowed inside `async` functions and blocks":"`.await` can only be used inside something `async`"}}}
```

`.await` means “if it isn't ready, leave it halfway”. And `main` is an ordinary function: it can't be left halfway.

What if we write `async fn main`? That's no good either (E0752). It would be just another recipe, and **someone has to do the cooking**.

### 2 · The bookmark

We're going to do the cooking ourselves. I've prepared a short file, [`kitchen.rs`](https://github.com/achanesespigares/rust-acinstitut/blob/main/en/support/kitchen.rs), with two utensils:

- **`ask(&mut recipe)`** asks “is it ready yet?”. The recipe moves forward as far as it can, and answers.
- **`minutes(n)`** is something that takes time. The first `n` times it's asked, it says no. One minute is one question: that way we don't really have to wait.

And `Box::pin` puts the recipe in a storage unit on the heap, where it will stay put.

:::{tip} Predict
It gets asked three times. How many times is “putting the bread in” printed?
:::

```rust
mod kitchen;

use kitchen::{ask, minutes};

async fn toast() -> i32 {
    println!("putting the bread in");
    let slices = 2;
    minutes(2).await;
    println!("the toast pops up");
    slices
}

fn main() {
    let mut t = Box::pin(toast());
    println!("{:?}", ask(&mut t));
    println!("{:?}", ask(&mut t));
    println!("{:?}", ask(&mut t));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/20-async-3.json","config":{"etiqueta":"poll","idea":"Watch two things: the frame of toast, which appears and disappears, and the block on the heap, which doesn't go away.","titulo":"It leaves, and it remembers"}}
```

Once. And what you've just seen isn't like anything in the previous nineteen chapters.

When the toast answers `Pending`, **its frame disappears from the stack**. As if it had ended. But it hasn't ended: the line it was on and the `slices` it needs are stored on the heap. At the next question, a new frame appears and jumps straight to line 8.

An ordinary function writes its things down on the stack, and the stack is wiped when it leaves. An `async` function **takes the notepad with it**.

### 3 · And who puts the bookmark in?

The compiler. And there's no mystery to it, because you already know everything it takes to do it yourself.

It takes the function and **cuts it at the `.await`s**. With the pieces it makes an `enum` (chapter 11): one option for each place where it can stop, and inside each option, what has to be remembered.

```rust
enum Toast {
    NotStarted,
    Waiting { slices: i32 },
    Finished,
}

impl Toast {
    fn ask(&mut self) -> Option<i32> {
        match self {
            Toast::NotStarted => {
                println!("putting the bread in");
                *self = Toast::Waiting { slices: 2 };
                None
            }
            Toast::Waiting { slices } => {
                println!("the toast pops up");
                let ready = *slices;
                *self = Toast::Finished;
                Some(ready)
            }
            Toast::Finished => panic!("it's already done!"),
        }
    }
}

fn main() {
    let mut t = Toast::NotStarted;
    println!("{:?}", t.ask());
    println!("{:?}", t.ask());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/20-async-4.json","config":{"etiqueta":"by hand","idea":"t goes through the three options. The enum's label is the bookmark.","titulo":"async, done by hand"}}
```

Where it says `None`, read `Pending`. Where it says `Some(2)`, read `Ready(2)`.

That's `async`: an `enum` and a `match` that you don't have to write. Even the `panic!` part is true: you don't ask a finished recipe again.

### 4 · Just one cook

Now we can have breakfast. Two recipes, and someone going from one to the other:

:::{tip} Predict
The coffee takes two minutes and the toast, one. In what order are the four lines printed?
:::

```rust
mod kitchen;

use kitchen::{Recipe, ask, minutes};

async fn coffee() {
    println!("putting the water on");
    minutes(2).await;
    println!("pouring the coffee");
}

async fn toast() {
    println!("putting the bread in");
    minutes(1).await;
    println!("spreading the butter");
}

fn main() {
    let mut recipes: Vec<Recipe> =
        vec![Box::pin(coffee()), Box::pin(toast())];
    while !recipes.is_empty() {
        recipes.retain_mut(|recipe| {
            ask(recipe).is_pending()
        });
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/20-async-5.json","config":{"etiqueta":"executor","idea":"Two recipes on the heap, each with its own bookmark. And just one stack.","titulo":"Breakfast"}}
```

The water, the bread, the butter and the coffee. Both things **at once**, and there's no thread here.

That `while` is an **executor**. `retain_mut` goes over the list and keeps only the ones that answer “not yet”. When there are none left, breakfast is served. Five lines. The real ones have thousands, but this is what they do.

### 5 · `.await` means waiting

Now, the mistake that everyone makes the first time:

:::{tip} Predict
Does the bread toast while the coffee is brewing?
:::

```rust
mod kitchen;

use kitchen::{ask, minutes};

async fn coffee() {
    println!("putting the water on");
    minutes(1).await;
    println!("pouring the coffee");
}

async fn toast() {
    println!("putting the bread in");
    minutes(1).await;
    println!("spreading the butter");
}

async fn breakfast() {
    coffee().await;
    toast().await;
}

fn main() {
    let mut b = Box::pin(breakfast());
    while ask(&mut b).is_pending() {}
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/20-async-6.json","config":{"etiqueta":".await","idea":"On the heap there is just one recipe, breakfast, with another one inside.","titulo":"Staring at the toaster"}}
```

No. First all of the coffee, and then the toast.

`.await` means **“I'm not going any further until it's ready”**. The cook may go off to do something else, but *this recipe* stays stopped there. And since there is no other one, the cook has nowhere to go either.

For them to go at the same time, you have to **give the cook both**. As in section 4, or with `join!`, which you'll see in a moment.

### 6 · Ten thousand tables

Back to the restaurant. Rust comes with the recipes, but it **doesn't come with a cook**: you choose one. Almost everyone uses [Tokio](https://tokio.rs).

```text
use std::time::Duration;
use tokio::time::sleep;

async fn table() {
    sleep(Duration::from_secs(1)).await;
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let mut tables = vec![];
    for _ in 0..10_000 {
        tables.push(tokio::spawn(table()));
    }
    for t in tables {
        t.await.unwrap();
    }
}
```

`#[tokio::main]` writes the real `main` for you, and puts the cook inside. `tokio::spawn` passes the cook a recipe and gives you a receipt, just like `thread::spawn`. And if there are only two, `tokio::join!(coffee(), toast())` cooks them together.

Each dish takes one second. One table after another, almost **three hours**. This is how long it really took:

| Ten thousand tables | With threads | With Tokio |
|---|---|---|
| Cooks | 10,000 | **1** |
| Time | 1.5 s | **1.0 s** |
| Memory it uses | 98 MB | **6 MB** |
| Memory it reserves | 22,000 MB | **7 MB** |

And a confession. In the previous chapter I told you that ten thousand cooks don't fit. **They do**, but look at the last row: each thread asks up front for [2 MiB of stack](https://doc.rust-lang.org/std/thread/index.html#stack-size), just in case. A stopped recipe takes up only what it needs: its bookmark and its few belongings.

### 7 · Threads or `async`?

There is just one question: does your program **work** or **wait**?

| The program… | Use |
|---|---|
| **does calculations** nonstop | Threads. A cook doesn't chop onions any faster for having a bookmark |
| **waits for many things** at once: web pages, messages, files | `async` |
| **waits for three or four** things | Threads. It's simpler |

And two warnings:

- **It's contagious.** You can only wait from inside something `async`. If your function waits, it's `async`; and so is whichever one calls it, and whichever one calls that one. And so on, all the way up.
- **It's a gentlemen's agreement.** The system takes the turn away from a thread that overdoes it. Not from a recipe: if it doesn't get to an `.await`, **it doesn't let go of the kitchen**. A single bad-mannered recipe brings the whole restaurant to a stop.

::::{div}
:class: afondo
### 8 · The kitchen, from the inside

This is `kitchen.rs`, all of it:

```text
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

pub type Recipe = Pin<Box<dyn Future<Output = ()>>>;

pub fn ask<F: Future + ?Sized>(recipe: &mut Pin<Box<F>>) -> Poll<F::Output> {
    let mut context = Context::from_waker(Waker::noop());
    recipe.as_mut().poll(&mut context)
}

pub async fn minutes(n: u32) {
    for _ in 0..n {
        let mut has_passed = false;
        std::future::poll_fn(|_| {
            if has_passed {
                return Poll::Ready(());
            }
            has_passed = true;
            Poll::Pending
        })
        .await;
    }
}
```

A future is any type with the trait **`Future`**, which has just one method, **`poll`**: “is it ready yet?”. When you ask, you give it a `Context`, and inside that goes **a bell**, the `Waker`. It's there so that the recipe can let you know when there is news.

Ours is `noop`: a bell that doesn't ring. That's why our cook keeps asking, like a child in the back seat. Are we there yet? Are we there yet? Are we there yet?

### 9 · The bell

A good cook doesn't ask twenty million times. They sit down, and get up when the oven rings:

```text
struct Bell(Thread);

impl Wake for Bell {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

fn cook<F: Future>(recipe: F) -> F::Output {
    let mut recipe = pin!(recipe);
    let bell = Arc::new(Bell(thread::current())).into();
    let mut context = Context::from_waker(&bell);
    loop {
        match recipe.as_mut().poll(&mut context) {
            Poll::Ready(dish) => return dish,
            Poll::Pending => thread::park(),
        }
    }
}
```

`park` puts the thread to sleep, and `unpark` wakes it up. Whoever puts something on the stove keeps a copy of the bell, and rings it when it's ready.

I tried it with a sponge cake that takes one second. The cook with the bell asked **twice**: once when putting it in and again when taking it out. The one in the back seat asked **twenty million** times.

### 10 · Please do not move

What is that `pin` that crops up everywhere? Look at this recipe:

```text
async fn paella() {
    let grams = [400, 2];
    let rice = &grams[0];
    minutes(1).await;
    println!("{rice}");
}
```

When it stops, two things have to be stored: `grams` and `rice`. And `rice` is a borrow that **points to `grams`**, which is on the same notepad. Inside its storage unit, the recipe points to itself.

If someone moved it (and moving, since chapter 6, means copying the bytes to another place), `rice` would still be pointing **to the old house**.

`Pin` is the promise that there will be no relocation. `Box::pin` pins the recipe to the heap, and `pin!` pins it to the stack. Unless you pin it, the compiler won't even let you ask it anything.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| A function with a bookmark | `async fn` | There isn't one: you make the `struct` and the `switch` yourself | `async def` |
| Calling it | Does nothing | – | Does nothing |
| If you forget to wait for it | Warns at compile time | – | Warns at runtime: `was never awaited` |
| The cook | You choose it: Tokio | You write it, with `poll` or `epoll` | It's built in: `asyncio` |
| A stopped recipe is… | An `enum`, exactly the right size | Whatever you make | An object on the heap |

Checked with Rust 1.100 and Python 3.13.
:::

## Connections

- **Math.** One thing after another, the times **add up**. When they run at the same time, only **the longest** counts. What if you mix them? For the coffee you have to boil water (3 minutes) and then filter it (2). And in the meantime, the bread (4): $\max(3 + 2,\ 4) = 5$. Draw a graph of what depends on what, and look for **the longest path**. It's called the *critical path*, and it's used to plan construction projects. It makes no difference how fast you go with everything else.
- **Chess.** In February 2011, in Tehran, grandmaster Ehsan Ghaem Maghami played [604 people at once](https://www.chess.com/news/view/simul-record-back-to-iran). It took him a little over a day. If he had played the games one after another, at two hours each, he would have needed **fifty days**. His secret? Not waiting: move, and on to the next board. The bookmark is the board itself.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"go","ruta":"/capitulos/planificador","texto":"Here you don't write async or await anywhere. The cook comes built into the language."},
{"libro":"haskell","ruta":"/capitulos/stm","texto":"Its threads are so light that ten thousand of them don't scare anyone."},
{"libro":"cpp","ruta":"/chapters/threads#coroutines","texto":"The same bookmark, under another name: co_await. And it doesn't come with a cook either."},
{"libro":"c","ruta":"/chapters/stack-and-heap","texto":"The stack, where everything is wiped when you leave. It's exactly what wouldn't do here."}
]}
```

## What is still missing

We've spent twenty chapters with an inspector looking over our shoulder. Nothing gets past them.

But today you've used `Pin`, which promises that nothing will move. And before that `Vec`, which asks for storage units and gives them back. And `Mutex`, which lets you change something that belongs to everyone. Someone wrote them, in Rust. And **how did the inspector let them**, if all of that is forbidden?

At the back of the kitchen there is a locked door, with a sign: *“The inspector doesn't go beyond this point. Whatever happens inside is **your responsibility**”*.

## Exercises

1. **What does it print?**

   ```text
   async fn greet(n: i32) {
       println!("hello {n}");
   }

   fn main() {
       let a = Box::pin(greet(1));
       let mut b = Box::pin(greet(2));
       println!("goodbye");
       let _ = ask(&mut b);
   }
   ```

2. **How many questions?** How many times do you have to ask each one until it answers `Ready`?

   ```text
   (a)  async fn one() { minutes(3).await; }
   (b)  async fn two() { minutes(1).await; minutes(2).await; }
   (c)  async fn three() {}
   ```

3. **Packing the suitcase.** This recipe stops at the `.await`. Which variables does it have to take with it?

   ```text
   async fn paella() {
       let rice = 400;
       let salt = 2;
       let double = salt * 2;
       minutes(double).await;
       println!("{rice} grams, ready");
   }
   ```

4. **Turns.** The cook from section 4 has these two recipes, in this order. What does it print?

   ```text
   async fn a() {
       println!("a1");
       minutes(1).await;
       println!("a2");
       minutes(1).await;
       println!("a3");
   }

   async fn b() {
       println!("b1");
       minutes(3).await;
       println!("b2");
   }
   ```

5. **The sleeping cook.** Someone has written the recipe like this, and with ten tables the restaurant takes **ten seconds** instead of one. What did they do wrong?

   ```text
   async fn table() {
       std::thread::sleep(Duration::from_secs(1));
   }
   ```

6. **Threads or `async`?** (a) A chat with five thousand people connected. (b) Turning a thousand photos black and white. (c) Downloading two hundred web pages. (d) Looking for prime numbers.

::::{div}
:class: afondo
7. **The coffee enum.** Write this function by hand, as in section 3. How many options does your `enum` have? The one the compiler writes has one more. What could it be for?

   ```text
   async fn coffee() -> i32 {
       println!("putting the water on");
       minutes(1).await;
       println!("adding the coffee");
       minutes(1).await;
       1
   }
   ```

8. **Two at once.** Write a function `async fn together(a: Recipe, b: Recipe)` that cooks both at the same time and ends when both are ready. Hint: `std::future::poll_fn` turns into a future any closure that receives the context and answers `Poll::Pending` or `Poll::Ready(())`.
::::

## Answers

1. `goodbye` and `hello 2`. Nobody asks the first one, so it doesn't do anything.
2. (a) Four: three “not yet” and one “done”. (b) Four too: $1 + 2$ times no, and one yes. (c) One. Even if it doesn't wait for anything, you have to ask it.
3. Only `rice`. `salt` has already done its job, and `minutes` has taken `double`. What isn't used again isn't stored.
4. `a1`, `b1`, `a2`, `a3`, `b2`. On each pass both are asked. `a` ends on the third, and `b`, which has to wait three minutes, on the fourth.
5. There is no `.await`: the recipe doesn't let go of the kitchen. `thread::sleep` puts **the cook** to sleep, and with the cook the whole restaurant. Only the recipe should be put to sleep: `tokio::time::sleep(Duration::from_secs(1)).await`.
6. `async` in (a) and (c), which spend their lives waiting. Threads in (b) and (d), which don't wait for anyone.

::::{div}
:class: afondo
7. Four. The fifth is for when the recipe panics: it's left **broken**, and you can't ask it again either.

   ```text
   enum Coffee {
       NotStarted,
       Heating,
       Brewing,
       Finished,
   }

   impl Coffee {
       fn ask(&mut self) -> Option<i32> {
           match self {
               Coffee::NotStarted => {
                   println!("putting the water on");
                   *self = Coffee::Heating;
                   None
               }
               Coffee::Heating => {
                   println!("adding the coffee");
                   *self = Coffee::Brewing;
                   None
               }
               Coffee::Brewing => {
                   *self = Coffee::Finished;
                   Some(1)
               }
               Coffee::Finished => panic!("you've already drunk it"),
           }
       }
   }
   ```

8. It's the cook from section 4, turned into a recipe:

   ```text
   async fn together(a: Recipe, b: Recipe) {
       let mut remaining = vec![a, b];
       std::future::poll_fn(|context| {
           remaining.retain_mut(|r| r.as_mut().poll(context).is_pending());
           if remaining.is_empty() { Poll::Ready(()) } else { Poll::Pending }
       })
       .await
   }
   ```

   Now `together(Box::pin(coffee()), Box::pin(toast())).await` really does make a proper breakfast.
::::
