---
title: "Box, Rc and RefCell"
subtitle: Last one out, turn off the lights
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

Three friends start a band and rent a storage unit to keep the drums in. Whose is it? Nobody's in particular. Each of them has **their own card**, and on the door there is **a counter** that says how many cards have been given out.

If one of them leaves the band, they give theirs back and the counter goes down. It makes no difference to the others: the drums are still there. Only when **the last one** is given back does the unit get emptied.

## The question

Until now, each piece of data has had **exactly one owner** and **a known size**. And that leaves out two fairly normal things:

- Something **whose size you don't know**. The list in chapter 11, which contained itself, or the rules in chapter 15, each of a different size.
- Something that **belongs to several**, like the drums.

Do you have to break the rules?

## The idea

No. You have to hire a service, and the contract can be read in the type:

- **`Box`**: a storage unit for **a single piece of data**, with just one card.
- **`Rc`**: a storage unit with **several cards** and a counter on the door.
- **`RefCell`**: a **doorkeeper** who writes down who goes in and who comes out, so that building work can be done in a shared place.

## Building it

### 1 · A storage unit for a single piece of data

With `Box::new`, any piece of data is stored on the heap:

```rust
fn main() {
    let n = Box::new(7);
    let m = *n + 1;
    println!("{n} {m}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/16-box-1.json","config":{"etiqueta":"Box","idea":"The 7 is on the heap. All that's left of it on the stack is the card, which takes up 8 bytes.","titulo":"A 7 in a storage unit"}}
```

To get to the data you write `*n`, as with borrows. And as with borrows, often you don't need to: `println!` does it on its own, and so do methods.

For a simple 7 it's no use at all. The interesting part is what stays on the stack: whatever it's holding, the card **is always the same size**.

### 2 · The list, at last

In chapter 11, this list didn't compile because a `List` contained another `List`, which contained another… Now it only contains **a card**:

```rust
enum List {
    End,
    Node(i32, Box<List>),
}

use List::{End, Node};

fn sum(l: &List) -> i32 {
    match l {
        End => 0,
        Node(n, rest) => {
            n + sum(rest)
        }
    }
}

fn main() {
    let list = Node(10, Box::new(Node(20, Box::new(End))));
    println!("{}", sum(&list));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/16-box-2.json","config":{"etiqueta":"Box<List>","idea":"Inside each storage unit is the card for the next one. Follow the arrows.","titulo":"A treasure hunt"}}
```

It's like a treasure hunt: each clue says where the next one is, and the last one says there aren't any more.

And look at how it ends. When `main` finishes, `list` disappears. It was the owner of the first block, which was the owner of the second… **They all get emptied, one after another**, and you haven't written a single line to free them.

### 3 · Each one a different size

We can now answer what was missing in chapter 15. The rules don't fit in the same `Vec` because each one is a type of its own, and each type can be a different size. But **their cards** are all the same size:

```rust
fn main() {
    let cutoff = 5;
    let step = 2;
    let mut rules: Vec<Box<dyn Fn(i32) -> bool>> = Vec::new();
    rules.push(Box::new(move |n| n >= cutoff));
    rules.push(Box::new(move |n| n % step == 0));
    for rule in &rules {
        println!("{}", rule(4));
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/16-box-3.json","config":{"etiqueta":"Box<dyn …>","idea":"The list doesn't hold the rules, but their cards. Each rule is in its own block, with what it took with it.","titulo":"A list of rules"}}
```

The type is scary, but it can be read piece by piece: a `Vec` of `Box`es of **something that** (`dyn`) can be called with an `i32` and answers with a `bool`. It's the `dyn` from chapter 14: the card also carries where the methods are, and that's why it takes up 16 bytes here.

### 4 · Several owners

Now, the drums. Or better, the band's **kitty**: a hundred euros that belong to everyone.

:::{tip} Predict
On line 7, `ana` leaves the band. Is `luis` left without the kitty?
:::

```rust
use std::rc::Rc;

fn main() {
    let ana = Rc::new(100);
    let luis = Rc::clone(&ana);
    println!("{}", Rc::strong_count(&ana));
    drop(ana);
    println!("{}", Rc::strong_count(&luis));
    println!("{luis}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/16-box-4.json","config":{"etiqueta":"Rc","idea":"Just one block and two cards. Watch the counter.","titulo":"The band's kitty"}}
```

No. **`Rc`** stands for *reference counted*: it keeps count of the cards.

`Rc::clone` **doesn't copy the data**. It makes another card and adds one to the counter; no matter how big the contents are, it costs the same. `drop` gives one back and subtracts one. And when it gets to zero, the block is freed.

### 5 · For looking only

:::{tip} Predict
`luis` needs to spend 30 euros from the kitty. Will they let him?
:::

```rust
use std::rc::Rc;

fn main() {
    let ana = Rc::new(100);
    let luis = Rc::clone(&ana);
    *luis -= 30;
    println!("{ana} {luis}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/16-box-5.json","config":{"etiqueta":"E0594","idea":"What belongs to several can't be changed by any of them.","titulo":"Luis wants to spend","traduce":{"cannot assign":"it can't be changed","cannot assign to data in an `Rc`":"what's inside an `Rc` can't be changed"}}}
```

It's the rule from chapter 7, many visitors or just one builder. With several cards given out, nobody can be sure that there isn't someone inside looking. So an `Rc` is **for looking only**.

### 6 · The doorkeeper

The compiler keeps watch by reading the program, on the ground. But who runs into whom in front of a shared kitty isn't always known until the program is **in the air**. For that you put a doorkeeper at the entrance: a `RefCell`.

```rust
use std::cell::RefCell;

fn main() {
    let kitty = RefCell::new(100);
    *kitty.borrow_mut() -= 30;
    let view = kitty.borrow();
    println!("{view}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/16-box-6.json","config":{"etiqueta":"RefCell","idea":"You ask the doorkeeper for permission: borrow for a visitor and borrow_mut for a builder.","titulo":"Permission at the door"}}
```

Look at line 4: `kitty` **has no `mut`**, and even so what's inside has changed. As far as the compiler is concerned, `kitty` doesn't change; the one who answers for whatever happens in there is the doorkeeper.

The building work on line 5 started and ended on that same line. That's why, when the visitor arrives, the doorkeeper has nobody written down.

### 7 · The doorkeeper doesn't forgive

What if the visitor hasn't left when the builder arrives?

```rust
use std::cell::RefCell;

fn main() {
    let kitty = RefCell::new(100);
    let ana = kitty.borrow();
    let mut luis = kitty.borrow_mut();
    *luis -= 30;
    println!("{ana}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/16-box-7.json","config":{"etiqueta":"panic","idea":"With an & and an &mut, this wouldn't have compiled. With a RefCell, it does.","titulo":"A visitor and a builder at once"}}
```

**Panic.** The rules haven't been relaxed: they're the same ones, but they are checked later. What used to be an error on the ground is an accident in the air here.

And the doorkeeper is stricter than the compiler. They don't look at whether you're going to use the visit again: they have you written down until you **leave**, when the `{ }` close or with a `drop(ana)`.

### 8 · All together

Several owners who can change what they share: an `Rc` with a `RefCell` inside. The storage unit with a counter **and** a doorkeeper.

```rust
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let ana = Rc::new(RefCell::new(100));
    let luis = Rc::clone(&ana);
    *luis.borrow_mut() -= 30;
    println!("{}", ana.borrow());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/16-box-8.json","config":{"etiqueta":"Rc<RefCell>","idea":"Luis spends, and Ana notices: there is only one kitty.","titulo":"A kitty that can be spent"}}
```

This is, more or less, what Python does with **everything**, without telling you. In Rust you have to ask for it, and you can see it in the type.

### 9 · Which one do I choose?

| If you need… | Use | What it costs |
|---|---|---|
| The usual | The data and, if it has to be lent, `&` | Nothing |
| To store something when you don't know how big it is | `Box` | Asking for a block |
| For it to have several owners | `Rc` | Keeping count |
| To change what is shared | `RefCell` | Checking it every time, and the risk of a panic |

Always start with the first row. A program full of `Rc<RefCell<…>>` is usually a program in which nobody has decided **who owns what**.

And a warning for later: `Rc` and `RefCell` are no good with several threads. In chapter 19 you'll meet their cousins, `Arc` and `Mutex`.

::::{div}
:class: afondo
### 10 · Removing without leaving a gap

A stack made of nodes. To put one on top you have to take out the list that was there and put it after the new one. But `self` is only borrowed, and **you can't take anything out of a borrow**: it would leave a gap.

The solution is **`take`**, which takes out what's in an `Option` and leaves `None` in its place.

```rust
struct Node {
    value: i32,
    next: Option<Box<Node>>,
}

struct Stack {
    top: Option<Box<Node>>,
}

impl Stack {
    fn put(&mut self, value: i32) {
        let before = self.top.take();
        let new_node = Node { value, next: before };
        self.top = Some(Box::new(new_node));
    }
}

fn main() {
    let mut stack = Stack { top: None };
    stack.put(10);
    stack.put(20);
    if let Some(node) = &stack.top {
        println!("{} {}", node.value, node.next.is_some());
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/16-box-9.json","config":{"etiqueta":"take","idea":"The top is empty for a moment, and right away it receives the new node. Look at who owns each block.","titulo":"Putting one on top"}}
```

Compare it with C: there the arrows are the same, but nobody stops you from losing one along the way.

### 11 · The circle that can't be broken

The counter has a weak point. Ana and Eva are partners. Ana keeps a card to Eva's storage unit, and Eva keeps one to Ana's:

```rust
use std::cell::RefCell;
use std::rc::Rc;

struct Partner {
    other: RefCell<Option<Rc<Partner>>>,
}

impl Drop for Partner {
    fn drop(&mut self) {
        println!("Goodbye");
    }
}

fn main() {
    let ana = Rc::new(Partner { other: RefCell::new(None) });
    let eva = Rc::new(Partner { other: RefCell::new(None) });
    *ana.other.borrow_mut() = Some(Rc::clone(&eva));
    *eva.other.borrow_mut() = Some(Rc::clone(&ana));
    println!("{}", Rc::strong_count(&ana));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/16-box-10.json","config":{"etiqueta":"a cycle","idea":"Drop says what to do when something disappears: here, say goodbye. How many times is it printed?","titulo":"Nobody says goodbye"}}
```

None. When `main` ends, the cards of `ana` and `eva` are given back, and both counters go down to 1. But not to zero: each storage unit has the other one's card inside. They are locked, with the lights on, and **nobody can get in anymore to turn them off**.

Rust promises that you won't use memory that isn't yours, but not that you won't lose it. The remedy is called **`Weak`**: a guest card, which knows where the storage unit is but **doesn't count**. Since there may no longer be anything there when you arrive, you have to ask first, with `upgrade`, which returns an `Option`.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| A piece of data on the heap | `Box::new(7)` | `malloc`, and remembering the `free` | They all are |
| Several owners | `Rc`, if you ask for it | Several pointers, and agreeing on who frees it | Always: each object has its own counter |
| Changing what is shared | `RefCell`: it's checked | You can, without checking anything | You can, without checking anything |
| A circle | It isn't freed | It isn't freed | A garbage collector finds it |

Checked with Rust 1.100, GCC 13 and Python 3.13.
:::

## Connections

- **Math.** The natural numbers can be built like this: **zero** is a number, and the **successor** of a number is one too. It's exactly our `List`, without the data. And that's why `sum` has two branches, just like a proof by **induction**: the base case, `End`, and the step, in which `rest` is assumed to be solved.
- **Turning off the lights.** Python keeps count of the cards for each object, and frees whichever one gets to zero. And since the circles would slip past it, from time to time a guard comes by looking for storage units that nobody can get into: that's the **garbage collector**.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/chapters/linked-lists","texto":"The same list, with the pointers in plain sight. Look at what you have to do to free it."},
{"libro":"c","ruta":"/chapters/trees","texto":"If each node has two arrows instead of one, you get a tree."},
{"libro":"lean","ruta":"/capitulos/induccion","texto":"The base case and the step, but for proving instead of calculating."},
{"libro":"cpp","ruta":"/chapters/owners","texto":"The same storage units under another name: `unique_ptr`, `shared_ptr` and `weak_ptr`."},
{"libro":"haskell","ruta":"/capitulos/data","texto":"The list is defined the same way and without `Box`: there, everything is already on the heap."}
]}
```

## What is still missing

A `RefCell`'s doorkeeper sees who actually goes in. The compiler, on the other hand, only has the plans. And sometimes it falls short:

```text
let mut v = vec![1, 2];
let a = &mut v[0];
let b = &mut v[1];
*a += 1;
*b += 1;
```

They are two **different** elements. Nobody is getting in anyone's way, and yet it doesn't compile (E0499). The program is correct and the compiler rejects it.

How exactly does it reason? And what do you do when it tells you no, and you're right?

## Exercises

1. **Which one?** Choose between nothing special, `Box`, `Rc` and `Rc<RefCell<…>>`:

   (a) a function that adds up the numbers in a list; (b) a folder that can contain other folders; (c) an enormous photo that appears in three albums; (d) a scoreboard that both teams update.

2. **What does it print?**

   ```text
   let a = Rc::new(5);
   {
       let b = Rc::clone(&a);
       println!("{} {}", b, Rc::strong_count(&a));
   }
   println!("{}", Rc::strong_count(&a));
   ```

3. **The length.** Write `how_many(l: &List) -> u32`, which says how many numbers there are in a list like the one in section 2.

4. **Error, panic or nothing?**

   ```text
   (a)  let x = Box::new(5);  let y = x;  println!("{x} {y}");
   (b)  let x = Rc::new(5);  let y = x;  println!("{x} {y}");
   (c)  let c = RefCell::new(5);  let a = c.borrow();  let b = c.borrow();  println!("{a} {b}");
   (d)  let c = RefCell::new(5);  let a = c.borrow_mut();  println!("{a} {}", c.borrow());
   ```

5. **Show the visitor out.** This program panics, even though `ana` has already finished looking. Why? Fix it without deleting or changing any line.

   ```text
   let kitty = RefCell::new(100);
   let ana = kitty.borrow();
   println!("{ana}");
   *kitty.borrow_mut() -= 30;
   println!("{}", kitty.borrow());
   ```

6. **The last one.** Write `last(l: &List) -> Option<i32>`, which gives the last number in the list, if there is one.

::::{div}
:class: afondo
7. **A sorted tree.** In a search tree, to the left of each number go the smaller ones and to the right, the rest. With `enum Tree { Empty, Branch(Box<Tree>, i32, Box<Tree>) }`, write `insert`, which adds a number, and `show`, which prints them from smallest to largest. Try it with 5, 2, 8 and 1.

8. **Backward.** Write `reverse`, which receives a list of `Option<Box<Node>>`, like the one in section 10, and returns it in reverse order **without asking for any new block**.
::::

## Answers

1. (a) Nothing special: lending it is enough, `&[i32]`. (b) `Box`: it contains itself (or a `Vec<Folder>`, which internally is a card too). (c) `Rc`: several owners, and they only look. (d) `Rc<RefCell<…>>`.
2. `5 2` and `1`. When the `{ }` close, `b` gives back its card.
3. Like `sum`, but each node counts as one:

   ```text
   fn how_many(l: &List) -> u32 {
       match l {
           End => 0,
           Node(_, rest) => 1 + how_many(rest),
       }
   }
   ```

4. (a) Error (E0382): just one card, and it has moved. (b) **The same** (E0382): without `Rc::clone`, the card moves; you don't get a second one. (c) Nothing: `5 5`. Two visitors can be there together. (d) Panic: there is building work going on.
5. `ana` stays written down in the doorkeeper's notebook until the `{ }` close, even if it isn't used again. All you need is to add `drop(ana);` after the first `println!`. It prints `100` and `70`.
6. The last one is the one that has an `End` after it:

   ```text
   fn last(l: &List) -> Option<i32> {
       match l {
           End => None,
           Node(n, rest) => match **rest {
               End => Some(*n),
               _ => last(rest),
           },
       }
   }
   ```

   The first asterisk goes through the borrow, and the second goes through the `Box`.

::::{div}
:class: afondo
7. It prints `1`, `2`, `5` and `8`, one per line:

   ```text
   enum Tree {
       Empty,
       Branch(Box<Tree>, i32, Box<Tree>),
   }

   use Tree::{Branch, Empty};

   fn insert(a: Tree, x: i32) -> Tree {
       match a {
           Empty => Branch(Box::new(Empty), x, Box::new(Empty)),
           Branch(left, n, right) => {
               if x < n {
                   Branch(Box::new(insert(*left, x)), n, right)
               } else {
                   Branch(left, n, Box::new(insert(*right, x)))
               }
           }
       }
   }

   fn show(a: &Tree) {
       if let Branch(left, n, right) = a {
           show(left);
           println!("{n}");
           show(right);
       }
   }

   fn main() {
       let mut a = Empty;
       for x in [5, 2, 8, 1] {
           a = insert(a, x);
       }
       show(&a);
   }
   ```

8. You keep removing the first one and putting it in front of the ones that are already reversed. It prints `3`, `2` and `1`:

   ```text
   struct Node {
       value: i32,
       next: Option<Box<Node>>,
   }

   fn reverse(mut list: Option<Box<Node>>) -> Option<Box<Node>> {
       let mut done = None;
       while let Some(mut node) = list {
           list = node.next.take();
           node.next = done;
           done = Some(node);
       }
       done
   }

   fn main() {
       let mut list = None;
       for value in [3, 2, 1] {
           list = Some(Box::new(Node { value, next: list }));
       }
       let mut p = &reverse(list);
       while let Some(node) = p {
           println!("{}", node.value);
           p = &node.next;
       }
   }
   ```
::::
