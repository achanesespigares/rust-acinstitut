---
title: "Vec and HashMap"
subtitle: A lot of data together
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

A doctor opens her practice. On the first day she has three patients, and she leaves their records **in a row** on the desk. When the fourth one arrives, she puts it at the end. If the desk gets too small, she takes them all to a longer one.

Five years later she has five thousand. Going along the row to find one is maddening. She buys **a filing cabinet with drawers**: from the last name she knows which drawer each one is in, and she goes straight to it.

## The question

An array always has the same elements: you have to say how many when you write the program. And to find one you have to look at them all.

How do you store a list that **grows**? And how do you find a piece of data **without searching for it**?

## The idea

Rust comes with both of the doctor's solutions ready-made.

- **`Vec`** is the row. It stores its data one element after another, on the heap, and when it runs out of room it relocates to a bigger place.
- **`HashMap`** is the filing cabinet. It stores **pairs**: a key, which is what you search by, and a value, which is what you want to find.

Both follow the usual rules. They are **owners** of what they store: what you put in moves inside, and when they disappear, everything disappears with them.

## Building it

### 1 · A list that grows

:::{tip} Predict
`pop` takes out the last element. What could happen when you call it? So what type will `last` be?
:::

```rust
fn main() {
    let mut grades = Vec::new();
    grades.push(7);
    grades.push(9);
    grades.push(5);
    let last = grades.pop();
    println!("{grades:?} {last:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/13-colecciones-1.json","config":{"etiqueta":"Vec","idea":"push adds at the end and pop removes from the end. Watch the length and the capacity.","titulo":"Adding and removing"}}
```

It could be empty, so it's an `Option`. With the previous chapter behind you, collections start to speak for themselves.

A `Vec` has the same three parts as a `String`: pointer, length and capacity. It's no coincidence: internally, a `String` **is** a `Vec` of bytes. That's why it also relocates when it runs out of room, as in chapter 8.

If you already know what goes inside, you write it all at once: `vec![7, 9, 5]`.

### 2 · Going through it in three ways

```rust
fn main() {
    let mut grades = vec![7, 9];
    for n in &grades {
        println!("{n}");
    }
    for n in &mut grades {
        *n += 1;
    }
    for n in grades {
        println!("{n}");
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/13-colecciones-2.json","config":{"etiqueta":"&, &mut, nothing","idea":"The same list three times: as a visitor, as a builder and to take it away.","titulo":"Three loops"}}
```

These are the three modes you already know:

| You write | `n` is | Is the list still there afterward? |
|---|---|---|
| `for n in &grades` | A visitor to each element | Yes, unchanged |
| `for n in &mut grades` | A builder at each element | Yes, perhaps changed |
| `for n in grades` | The element, which becomes yours | No |

The usual one is the first. The `*` in `*n += 1` means “what's at the place `n` points to”.

### 3 · Don't touch it while going through it

```rust
fn main() {
    let mut grades = vec![7, 9, 5];
    for n in &grades {
        if *n == 5 {
            grades.push(10);
        }
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/13-colecciones-3.json","config":{"etiqueta":"E0502","idea":"The loop has borrowed the list to look at it, from the first pass to the last.","titulo":"Changing the floor under your feet"}}
```

Think about it in bytes. The loop points to one element after another. If halfway along `push` needs more room, the list **relocates**, and the loop is left pointing to an empty storage unit.

This mistake is a classic in almost every language. In C it's a memory bug; in Python, the loop skips elements or never ends. Here it's a warning on the ground.

### 4 · You can't take anything out with square brackets

```rust
fn main() {
    let names = vec![String::from("Ana"), String::from("Luis")];
    let first = names[0];
    println!("{first}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/13-colecciones-4.json","config":{"etiqueta":"E0507","idea":"A number would be copied. A String moves, and it would leave a gap in the row.","titulo":"A gap in the row"}}
```

With numbers it works, because they are copied. But a `String` would move, and the list would be left with a gap in the middle. That isn't allowed.

Before fixing it, think about what you want:

- **To look at it**: a visitor, `&names[0]`.
- **A copy**: `names[0].clone()`.
- **To take it away**: `names.remove(0)`, which closes the gap.

### 5 · Really taking it away

```rust
fn main() {
    let mut names = vec![String::from("Ana"), String::from("Luis")];
    let first = names.remove(0);
    let new = String::from("Eva");
    names.push(new);
    println!("{first} and {names:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/13-colecciones-5.json","config":{"etiqueta":"remove, push","idea":"One leaves the list and another comes in. Look at who owns each block.","titulo":"One goes out and another comes in"}}
```

`remove(0)` takes Ana out and moves everyone else forward one position. With two it makes no difference; with a million, that's a million steps. At the end, with `pop` and `push`, nobody has to be moved.

### 6 · The filing cabinet

Now, the address book. The key is the name, and the value is the phone number. `HashMap` isn't always at hand: you have to bring it in with `use`.

:::{tip} Predict
Ana is added twice. How many pairs will there be at the end?
:::

```rust
use std::collections::HashMap;

fn main() {
    let mut contacts = HashMap::new();
    contacts.insert("Ana", 600);
    contacts.insert("Luis", 700);
    contacts.insert("Ana", 611);
    let ana = contacts.get("Ana");
    let eva = contacts.get("Eva");
    println!("{ana:?} {eva:?}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/13-colecciones-6.json","config":{"etiqueta":"HashMap","idea":"insert stores a pair and get searches by the key. No name is there twice.","titulo":"A real address book"}}
```

Two: each key is there **just once**. When Ana is stored again, the new phone number replaces the old one.

And `get` returns, of course, an `Option`: it may not be there.

If the key is a `String`, it moves inside, as in a `Vec`. After `contacts.insert(name, 600)` you can't use `name` anymore.

### 7 · Counting

How many times does each word appear? It's the problem `HashMap` seems to have been invented for.

```rust
use std::collections::HashMap;

fn main() {
    let mut count = HashMap::new();
    for word in ["sun", "sea", "sun"] {
        let n = count.entry(word).or_insert(0);
        *n += 1;
    }
    println!("{:?}", count.get("sun"));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/13-colecciones-7.json","config":{"etiqueta":"entry","idea":"Find the drawer for the word. If it's empty, put a 0 in it. And then add 1.","titulo":"Sun, sea, sun"}}
```

`entry` opens the drawer for that key, and `or_insert(0)` says what to put in it if it's empty. What it returns is a borrow for changing it, a `&mut`: that's why `*n += 1` changes what's inside the map.

You're going to write these two lines many times. They'll be back in the project in chapter 26, with a whole book.

### 8 · In no order at all

You can also go through a `HashMap`, and each pass gives a pair:

```text
for (name, phone) in &contacts {
    println!("{name}: {phone}");
}
```

But **there is no order whatsoever**. Not the order of arrival, and not alphabetical: if you run the program twice, you may get a different order. (So that you can read it at your own pace, the viewer in this book always hands out the drawers in the same way.)

If you need the keys in order, use a **`BTreeMap`**. You handle it the same way, and it returns them from smallest to largest.

::::{div}
:class: afondo
### 9 · Straight to the drawer

How does `HashMap` know which slot `"Tuesday"` is in? By doing a calculation. A **hash function** turns the key into an enormous number, and from that number you get the slot. To look it up, it does the same calculation and looks only there.

```rust
use std::collections::HashMap;

fn main() {
    let mut letters = HashMap::new();
    for day in ["Monday", "Tuesday", "Thursday", "Friday"] {
        letters.insert(day, day.len());
    }
    println!("{:?}", letters.get("Tuesday"));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/13-colecciones-8.json","config":{"etiqueta":"slots","idea":"With four slots, three pairs fit. When the fourth arrives, it relocates to a filing cabinet with eight.","titulo":"Four days and four slots"}}
```

It always leaves some slot free. If two keys get the same one, which is called a **collision**, the second one goes in another slot that is empty; and the fewer there are left, the longer the search. That's why it never fills up completely: when seven out of every eight slots are taken, it relocates to twice as many slots and **does all the calculations over again**.

The C book explains how to build a table like this from scratch: there's a link further down.

### 10 · Which one do I choose?

| I want… | I use | Finding one among a million |
|---|---|---|
| A list in order | `Vec` | Up to a million steps |
| To search by a key | `HashMap` | A few |
| To search by a key, with the keys in order | `BTreeMap` | About twenty |
| Only to know whether something is there | `HashSet`, a `HashMap` without values | A few |
| To add and remove at both ends | `VecDeque` | Up to a million |

If in doubt, `Vec`. For small lists it's the fastest, because everything is next to each other in memory and processors love reading things that are next to each other.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| A list that grows | `Vec` | By hand, with `realloc` | `list` |
| `grades[8]`, if there are 3 | Panic | Reads whatever is there | `IndexError` |
| Changing the list while going through it | Doesn't compile | Compiles, and may read memory that has already been freed | Skips elements, without warning |
| Searching by a key | `HashMap` | It doesn't come with one: you have to make your own | `dict` |
| If the key isn't there | `get` gives `None` | — | `KeyError`; `get` gives `None` |
| The order when going through it | Any | — | The order of arrival |

Checked with Rust 1.100, GCC 13 and Python 3.13.
:::

## Connections

- **Security.** Why does Rust hand out the drawers at random? In December 2011 it was shown that [many languages always used the same calculation](https://kb.cert.org/vuls/id/903934). Anyone who knows it can prepare thousands of keys that land **all in the same slot**, send them to a server and leave it stuck searching. With a different calculation on each run, that can't be done.
- **Math.** There are infinitely many possible names and a limited number of slots, so there are bound to be two names with the same one. It's the **pigeonhole principle**: if there are more pigeons than holes, some hole will have two in it. No hash function, however good, is free of collisions.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/chapters/hash-tables","texto":"The same filing cabinet, built from scratch, with its hash function and its collisions."},
{"libro":"python","ruta":"/chapters/dictionaries","texto":"A dictionary is a `HashMap` that also remembers the order in which the keys arrived."},
{"libro":"sql","ruta":"/chapters/indexes","texto":"An index solves the same problem, finding without searching, when the data is on a disk."},
{"libro":"cpp","ruta":"/chapters/containers","texto":"They are called `std::vector` and `std::unordered_map`. And changing the list while you go through it does compile."}
]}
```

## What is still missing

A `Vec` stores numbers, strings, students or whatever you need. It's just one type, `Vec<T>`, and it works for all of them. How do you write something like that? If you make a function that finds the largest in a list of integers, do you have to write it again for decimals, and yet again for strings?

And there is something else. Try using a grade with decimals as the key of a `HashMap`:

```text
error[E0599]: the method `insert` exists for struct `HashMap<f64, &str>`,
              but its trait bounds were not satisfied
  = note: the following trait bounds were not satisfied:
          `f64: Eq`
          `f64: Hash`
```

It says that `f64` is missing two **traits**. What is a trait?

## Exercises

1. **Array, `Vec` or `HashMap`?** (a) The names of the seven days of the week. (b) The songs in a playlist. (c) The price of each product, by its barcode. (d) A runner's heart rate, one reading per second.

2. **What does it print?**

   ```text
   let mut v = vec![3, 1, 2];
   v.push(5);
   v.sort();
   let x = v.pop();
   println!("{v:?} {} {x:?}", v.len());
   ```

3. **The average.** Write `average(grades: &[f64]) -> Option<f64>`. Why does it have to return an `Option`?

4. **Does it compile?** In all of them, `let mut v = vec![7, 9, 5];` comes first.

   ```text
   // (a)
   for n in v {
       println!("{n}");
   }
   println!("{}", v.len());

   // (b)
   let p = &v[0];
   v.push(4);
   println!("{p}");

   // (c)
   let p = v[0];
   v.push(4);
   println!("{p}");
   ```

5. **Only the passing ones.** Write `passing(grades: &[i32]) -> Vec<i32>`, which returns a new list with the grades that are 5 or more.

6. **Letters.** With a `HashMap`, count how many times each letter appears in `"banana"`. You go through them with `"banana".chars()`. How many `a`s are there?

::::{div}
:class: afondo
7. **Two that add up.** Write `add_up_to(list: &[i32], total: i32) -> Option<(i32, i32)>`, which finds two numbers in the list that add up to `total`. It's easy with two loops, one inside the other. Do it with **just one**: write down in a `HashSet` the ones you've already seen, and for each number ask whether the one that would complete it has come by before.

8. **The other way around.** Write `invert(contacts: HashMap<String, u32>) -> HashMap<u32, String>`, for looking up a name by its phone number. Why is it better to receive the address book **without `&`**? What happens if two people share a phone number?
::::

## Answers

1. (a) Array: there are seven and there always will be. (b) `Vec`: they get added and removed, and the order matters. (c) `HashMap`: you search by the code. (d) `Vec`: you don't know how many there will be, and they go in order.
2. `[1, 2, 3] 3 Some(5)`.
3. Because an empty list has no average: you'd have to divide by zero.

   ```text
   fn average(grades: &[f64]) -> Option<f64> {
       if grades.is_empty() {
           return None;
       }
       let mut sum = 0.0;
       for n in grades {
           sum += n;
       }
       Some(sum / grades.len() as f64)
   }

   fn main() {
       println!("{:?} {:?}", average(&[7.0, 9.0]), average(&[]));
   }
   ```

4. (a) No: the loop has taken the list (E0382). You fix it with `for n in &v`. (b) No: `p` is a visitor, and `push` needs a builder (E0502). (c) Yes: an `i32` is copied, and `p` no longer has anything to do with the list.
5. With `[7, 3, 5]` it gives `[7, 5]`:

   ```text
   fn passing(grades: &[i32]) -> Vec<i32> {
       let mut good = Vec::new();
       for n in grades {
           if *n >= 5 {
               good.push(*n);
           }
       }
       good
   }

   fn main() {
       println!("{:?}", passing(&[7, 3, 5]));
   }
   ```

6. Three. The key is a `char`, and to look it up you have to lend it: `&'a'`.

   ```text
   use std::collections::HashMap;

   fn main() {
       let mut count = HashMap::new();
       for letter in "banana".chars() {
           let n = count.entry(letter).or_insert(0);
           *n += 1;
       }
       println!("{:?}", count.get(&'a'));
   }
   ```

::::{div}
:class: afondo
7. With `[3, 8, 5, 4]` and 9 it gives `Some((5, 4))`. With two loops, a list of a million needs up to half a trillion checks; this way, a million.

   ```text
   use std::collections::HashSet;

   fn add_up_to(list: &[i32], total: i32) -> Option<(i32, i32)> {
       let mut seen = HashSet::new();
       for n in list {
           let missing = total - n;
           if seen.contains(&missing) {
               return Some((missing, *n));
           }
           seen.insert(*n);
       }
       None
   }

   fn main() {
       println!("{:?}", add_up_to(&[3, 8, 5, 4], 9));
       println!("{:?}", add_up_to(&[3, 8, 5, 4], 100));
   }
   ```

8. Without the `&`, the names are yours and **they move** from one address book to the other, without copying any of them. If two people share a phone number, the second one throws out the first. And since a `HashMap` has no fixed order, there's no telling which of the two stays!

   ```text
   use std::collections::HashMap;

   fn invert(contacts: HashMap<String, u32>) -> HashMap<u32, String> {
       let mut other = HashMap::new();
       for (name, phone) in contacts {
           other.insert(phone, name);
       }
       other
   }

   fn main() {
       let mut contacts = HashMap::new();
       contacts.insert(String::from("Ana"), 600);
       contacts.insert(String::from("Luis"), 700);
       println!("{:?}", invert(contacts).get(&700));
   }
   ```
::::
