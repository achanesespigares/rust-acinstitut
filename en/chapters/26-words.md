---
title: "Project: counting words, from C to Rust"
subtitle: All of Don Quixote, translated without omitting or adding anything
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

In chapter IX of the first part of *Don Quixote*, Cervantes tells how he found the rest of the story. It was in the Alcaná of Toledo, a market, and a boy was selling some old notebooks written in Arabic. A Morisco read him the words “Dulcinea del Toboso” in a margin, he bought the lot for half a real, and he hired the same man to translate them for him.

He asked for them in Spanish, “without omitting or adding anything to them”. The translator was paid two arrobas of raisins, which is about fifty pounds, and two bushels of wheat, and in little more than a month and a half he had translated it all.

(The words are John Ormsby's, from his translation of 1885. A *Morisco* was a Spaniard of Muslim descent, and many of them could still read Arabic.)

A good translator doesn't swap each word for another. They read what each sentence means, and say it the way someone who speaks the other language would. What they can't do is change the story.

## The question

Near the end of the C book in this collection there is a project: a program that reads the whole of *Don Quixote*, in the original Spanish, and says which words Cervantes uses most. It has 173 lines, with its hash table made by hand, its `malloc`s and its `free`s.

How do you translate that program into Rust? Not line by line, but the way someone who thinks in Rust would write it. What disappears? What new things appear? And what happens if, instead of one translator, we use two?

## The idea

The C program does five things, one after another. In Rust, each one already has its piece:

| What it does | In C | In Rust |
|---|---|---|
| **Read** the book | `fread` and `realloc` in a loop | `fs::read_to_string` |
| **Split** it into words | `letter`, looking at the UTF-8 bytes | `split` and `is_alphabetic` |
| **Count** each word | A hash table made by hand | `HashMap` and `entry` |
| **Sort** | `qsort` with `compare` | `sort_by` |
| **Free** | `clear` and several `free`s | Nothing: each owner frees its own |

The translation has to be **faithful**: with the same book and the same rules, it has to print exactly the same thing as the C program. The rules are the usual ones in this collection:

- A **word** is a run of letters. Anything else cuts it: a space, a comma, a dash or a number.
- Everything is turned into **lowercase**, but the accents stay: `á` is not `a`.
- They're **sorted** from most to least frequent and, if they're tied, by the alphabetical order of their bytes.

The text is `textos/quijote.txt`, in the [repository of this book](https://github.com/achanesespigares/rust-acinstitut/blob/main/textos/quijote.txt), the same one that the C book uses. It's *El ingenioso hidalgo don Quijote de la Mancha*, by Miguel de Cervantes (1605 and 1615), in the public domain. The transcription is by Joaquín Cuenca Abela and an anonymous volunteer, taken from [Project Gutenberg](https://www.gutenberg.org/ebooks/2000) without its license or its notices at the beginning and the end. It's 2,168,288 bytes long. To run the programs in this chapter, download it and leave it next to the program.

You don't have to know Spanish to follow the chapter: whenever a word matters, its meaning is next to it.

## Building it

The first four sections translate the pieces, one by one, with short texts. The fifth puts them together and reads the whole book. The sixth tests them. And the last two go further than the C program: without copies, and with two threads.

### 1 · Reading the whole book

:::{tip} Predict
In C, `read_all` started with a small block and kept doubling it with `realloc`. The file is 61 bytes long. How many bytes will the block have in Rust?
:::

```rust
use std::fs;

fn main() {
    let text = fs::read_to_string("mancha.txt").unwrap();
    println!("{} bytes: {text}", text.len());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/26-palabras-1.json","config":{"etiqueta":"reading","titulo":"Just one request","idea":"Before reading, read_to_string asks how much space the file takes up, and requests exactly that."}}
```

(The file holds the famous beginning of the book, “En un lugar de la Mancha, de cuyo nombre no quiero acordarme”: “In a village of La Mancha, the name of which I have no desire to call to mind”, in Ormsby's words.)

One line does what took twenty in C. And it does it better: before reading, `read_to_string` asks the system how much space the file takes up, and requests **exactly 61 bytes**. Not one `realloc`, and no bytes to spare.

But the important thing isn't what it saves you, but what it returns: a `String`. And in Rust a `String` is a promise: there's nothing inside but **valid UTF-8**. In C, the text was bytes, and that was that. What if the file isn't UTF-8?

:::{tip} Predict
`espana.txt` has the word “España” (“Spain”) written the way it was before UTF-8: the `ñ` is a single byte, `0xF1`. What will `read_to_string` do?
:::

```rust
use std::fs;

fn main() {
    match fs::read_to_string("espana.txt") {
        Ok(text) => println!("{text}"),
        Err(e) => println!("It can't be done: {e}"),
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/26-palabras-2.json","config":{"etiqueta":"UTF-8","titulo":"A byte that doesn't fit","idea":"The file can be read without any trouble, but the byte 0xF1, on its own, isn't UTF-8. And a String can't hold it."}}
```

It can't be done: *stream did not contain valid UTF-8*. The C program would have kept going: for its `letter`, the byte `0xF1` isn't a letter, and it would have split “España” into “espa” and “a” without a word of warning.

Rust checks it **once**, when it reads. From then on, the whole program can rely on it: every `&str` that comes out of this text will be valid UTF-8, and nobody will have to look at it again. If you really want the bytes unchecked, there's `fs::read`, which returns a `Vec<u8>`.

### 2 · Splitting it into words

:::{tip} Predict
The text is `"¡Él, SEÑOR!"` (“Him, SIR!”), and it's split at everything that isn't a letter. How many pieces will you get?
:::

```rust
fn main() {
    let text = String::from("¡Él, SEÑOR!");
    for p in text.split(|c: char| !c.is_alphabetic()) {
        let m = p.to_lowercase();
        println!("[{p}] → [{m}]");
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/26-palabras-3.json","config":{"etiqueta":"split","titulo":"Cutting at whatever isn't a letter","idea":"Each piece p is a &str that points inside text: nothing is copied. Only to_lowercase asks for a new block."}}
```

You get **five** pieces, and three are empty. `split` cuts at every character that isn't a letter, and between the start of the text and the `¡` there's nothing: an empty piece. Between the `,` and the space, another. And after the `!`, one more. That's why, in the real program, it will be followed by a `.filter(|p| !p.is_empty())`, which keeps only the ones that have something in them.

Look at the heap. The `p` pieces don't take up any new space: each one is a `&str`, an address and a length that point **inside** `text` (chapter 8). The only thing that asks for a block is `to_lowercase`, which writes the word in lowercase in a new `String`.

And what about the two-byte letters? `is_alphabetic` works with `char`s, and a `char` is already the whole letter: `É` is one `char`, even though it takes up two bytes in UTF-8. All the byte counting that `letter` did in C, Rust does under the hood. For the letters that appear in *Don Quixote*, `is_alphabetic` says the same as the rule in C. For other languages, not always (exercise 8).

### 3 · Counting

:::{tip} Predict
Eight words, and some of them are repeated. How many slots will the `HashMap` have at the end?
:::

```rust
use std::collections::HashMap;

fn main() {
    let mut count: HashMap<&str, u32> = HashMap::new();
    let text = "the sun and the sea and the sky";
    for p in text.split(' ') {
        *count.entry(p).or_insert(0) += 1;
    }
    println!("{} different", count.len());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/26-palabras-4.json","config":{"etiqueta":"entry","titulo":"The filing cabinet that grows by itself","idea":"entry looks for the word. If it isn't there, or_insert puts it in with a 0. And either way it returns where its number is, so that you can add 1 to it."}}
```

It's the filing cabinet from chapter 13. The table from the C book, with its `hash`, its buckets, its `grow` and its `clear`, is one line here:

```text
*count.entry(p).or_insert(0) += 1;
```

`entry` looks for the word **just once**. If it's already there, it returns where its number is. If it isn't, `or_insert(0)` puts it in with a 0. Either way, the `*` goes to the number and adds 1 to it.

And the table grows by itself, like the one in C. Look at the heap: with the first word it asks for a block of 4 slots, and when no more will fit, for one of 8, and moves there. At the end there are 8 slots for 5 words: a full filing cabinet would be slow, so some room is always left free.

### 4 · Sorting

:::{tip} Predict
`the` appears 3 times, `and` twice, and the rest once. Of `sea`, `sky` and `sun`, which are tied, which one will go first?
:::

```rust
use std::collections::HashMap;

fn main() {
    let mut count: HashMap<&str, u32> = HashMap::new();
    for p in "the sun and the sea and the sky".split(' ') {
        *count.entry(p).or_insert(0) += 1;
    }
    let mut all: Vec<(&&str, &u32)> = count.iter().collect();
    all.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    for (p, n) in &all {
        println!("{n:7} {p}");
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/26-palabras-5.json","config":{"etiqueta":"sort_by","titulo":"From most to least","idea":"all doesn't copy the words: each pair is two borrows of what's in count."}}
```

A `HashMap` has no order: it stores each word wherever its hash says. To sort them, you have to take them out into a `Vec` and sort that.

`sort_by` receives a closure (chapter 15) that compares two pairs and says which one goes first. To begin with, `b.1.cmp(a.1)`: the number of times, the other way around, so that it goes from most to least. `then` is only looked at if they're tied: in that case, `a.0.cmp(b.0)`, in alphabetical order. That's how you get `sea`, `sky` and `sun`. It's the same thing that `compare` did in C, with `strcmp`.

`all` doesn't have a single word of its own: `count.iter()` lends out each pair. What if someone emptied `count` before `all` was used?

:::{tip} Predict
Now `count` is freed right after getting the pairs out. In C, it would be calling `clear` before printing. What will happen?
:::

```rust
use std::collections::HashMap;

fn main() {
    let mut count: HashMap<&str, u32> = HashMap::new();
    for p in "the sun and the sea and the sky".split(' ') {
        *count.entry(p).or_insert(0) += 1;
    }
    let mut all: Vec<(&&str, &u32)> = count.iter().collect();
    drop(count);
    all.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    for (p, n) in &all {
        println!("{n:7} {p}");
    }
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/26-palabras-6.json","config":{"etiqueta":"E0505","titulo":"Emptying the filing cabinet with the list in your hand","idea":"all is made of borrows of count. As long as someone is going to use it, you can't let go of count.","vidas":[{"nombre":"count","de":4,"a":9},{"nombre":"all","de":8,"a":12,"presta":"count"}]}}
```

It doesn't compile: E0505, you can't let go of `count` while it's borrowed. In C, the same mistake compiles without a complaint: `all` is left full of pointers to entries that have been freed, and the program prints whatever is in that memory. With luck, garbage. Without it, the right answer, until the day it no longer is. That's exactly what ASan and Valgrind were watching for in the C book. Here the compiler watches for it, before anything runs.

### 5 · The whole book

:::{tip} Predict
How many lines will the program have in Rust? The one in C had 173.
:::

```text
use std::collections::HashMap;
use std::fs;

fn main() {
    let text = fs::read_to_string("quijote.txt").expect("can't read quijote.txt");
    let mut count: HashMap<String, u32> = HashMap::new();
    let mut total = 0;
    for p in text.split(|c: char| !c.is_alphabetic()).filter(|p| !p.is_empty()) {
        *count.entry(p.to_lowercase()).or_insert(0) += 1;
        total += 1;
    }
    let mut all: Vec<(&String, &u32)> = count.iter().collect();
    all.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    println!("{total} words, {} different", count.len());
    for (p, n) in all.iter().take(10) {
        println!("{n:7} {p}");
    }
}
```

Eighteen lines. And this is what it prints:

```text
383633 words, 22943 different
  20769 que
  18410 de
  18272 y
  10492 la
   9876 a
   8285 en
   8265 el
   6346 no
   4769 los
   4752 se
```

It's the same, byte for byte, as the C program and the Python one in the box below: I've checked it with `diff`. The word that Cervantes uses most is `que` (“that”, “which”), followed by `de` (“of”) and `y` (“and”): the ones that join the others together.

There's just one difference from the C one, and you can't see it in the output. Valgrind (chapter 23 of the C book) counts how many blocks each one asks for:

| | Allocations | Frees | Leaks |
|---|---|---|---|
| C | 45,918 | 45,918 | None |
| Rust | 383,660 | 383,658 | None |

Neither of them loses anything. Rust is left with two blocks that aren't freed, which belong to the library itself, and which Valgrind finds still in use when the program ends: they aren't leaks. But Rust asks for **eight times as many blocks**. Why? Look again at the line that counts: `p.to_lowercase()` writes the word in a new `String` **every time**, even if the word is already in the table. That's 383,633 words and 383,633 allocations. The C program only copied a word the first time it saw it. We'll fix it in section 7.

### 6 · Testing the pieces

It's a good sign that the whole book gives the same as the one in C, but that doesn't test the rules one by one. Here are the same nine tests as in the C book, now with `#[test]` (chapter 23):

:::{tip} Predict
The second version uses `is_alphanumeric`, which accepts letters **and numbers**. The third uses `split_whitespace`, which cuts only at the spaces. Which tests will fail with each one?
:::

```rust
fn words(text: &str) -> Vec<String> {
    text
        .split(|c: char| !c.is_alphabetic())
        .filter(|p| !p.is_empty())
        .map(|p| p.to_lowercase())
        .collect()
}

#[test]
fn a_sentence() {
    assert_eq!(words("En un lugar de la Mancha").len(), 6);
}

#[test]
fn empty() {
    assert_eq!(words("").len(), 0);
}

#[test]
fn only_punctuation() {
    assert_eq!(words("¿¡—!?").len(), 0);
}

#[test]
fn accent() {
    assert_eq!(words("¡ÉL!"), ["él"]);
}

#[test]
fn enye() {
    assert_eq!(words("SEÑOR"), ["señor"]);
}

#[test]
fn diaeresis() {
    assert_eq!(words("PINGÜINO"), ["pingüino"]);
}

#[test]
fn hyphen() {
    assert_eq!(words("well-made"), ["well", "made"]);
}

#[test]
fn number() {
    assert_eq!(words("year 1605"), ["year"]);
}

#[test]
fn times_sign() {
    assert_eq!(words("3×4").len(), 0);
}
```

```{anywidget} ../widgets/pruebas.mjs
{"archivo":"datos/pruebas/26-palabras-9.json","config":{"etiqueta":"nine tests","titulo":"The rules, one by one","idea":"The nine tests are always the same. What changes is the way of splitting.","versiones":[{"rotulo":"is_alphabetic","nota":"The real one. One test per rule, and all of them green."},{"rotulo":"is_alphanumeric","cambia":{"!c.is_alphabetic()":"!c.is_alphanumeric()"},"nota":"Numbers pass for words: “1605”, and the “3” and the “4” in “3×4”. The × sign still cuts."},{"rotulo":"split_whitespace","cambia":{".split(|c: char| !c.is_alphabetic())":".split_whitespace()"},"nota":"It's what <code>wc -w</code> does: a word is whatever is between spaces. The punctuation stays stuck to the words: “¡él!”, “well-made”."},{"rotulo":"without the filter","cambia":{"        .filter(|p| !p.is_empty())\n":""},"nota":"Without the filter, the empty pieces count as words. And there are many of them: between a comma and a space there's always one."}]}}
```

Each test is a rule with a name. If someone changes the way of splitting one day, the test that turns red says **which rule** they've broken. (`PINGÜINO` is a penguin.)

### 7 · Without copies

The program in section 5 asks for a block for every word it reads, just to write it in lowercase. The idea for avoiding it is a simple one: turn **the whole book** into lowercase, **just once**, and then count pieces of that text, without copying any of them. The keys of the `HashMap` are no longer `String`s, but `&str`s: borrows of the text.

:::{tip} Predict
`count` returns a `HashMap<&str, u32>`. What do its keys point to?
:::

```rust
use std::collections::HashMap;

fn count(text: &str) -> HashMap<&str, u32> {
    let mut times = HashMap::new();
    for p in text
        .split(|c: char| !c.is_alphabetic())
        .filter(|p| !p.is_empty())
    {
        *times.entry(p).or_insert(0) += 1;
    }
    times
}

fn main() {
    let lowercase = "Sí y SÍ".to_lowercase();
    let times = count(&lowercase);
    println!("{} different; “sí”, {} times", times.len(), times["sí"]);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/26-palabras-7.json","config":{"etiqueta":"&str","titulo":"Borrowed keys","idea":"Each key in the HashMap is a piece of lowercase: an address and a length. The words are never copied."}}
```

The keys point inside `lowercase`. (*Sí* is “yes”.) The signature of `count` says it all: a `&str` goes in and a `HashMap<&str, u32>` comes out. By the rules of chapter 10, the borrows that come out come from the one that goes in. The `HashMap` lives on borrowed goods, and the compiler won't let it outlive the text.

:::{tip} Predict
Now `lowercase` is created inside some braces, and the `HashMap` is used outside. Does it compile?
:::

```rust
use std::collections::HashMap;

fn count(text: &str) -> HashMap<&str, u32> {
    let mut times = HashMap::new();
    for p in text
        .split(|c: char| !c.is_alphabetic())
        .filter(|p| !p.is_empty())
    {
        *times.entry(p).or_insert(0) += 1;
    }
    times
}

fn main() {
    let times;
    {
        let lowercase = "Sí y SÍ".to_lowercase();
        times = count(&lowercase);
    }
    println!("{} different", times.len());
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/26-palabras-8.json","config":{"etiqueta":"E0597","titulo":"A filing cabinet of other people's papers","idea":"The keys of times are pieces of lowercase. When lowercase is freed on line 19, times would be left with keys that don't point to anything.","vidas":[{"nombre":"lowercase","de":17,"a":19},{"nombre":"times","de":18,"a":20,"presta":"lowercase"}]}}
```

E0597: `lowercase` doesn't live long enough. In C, nobody guards this trap: if the table stored pointers to the text instead of copies made with `strdup`, and someone freed the text first, the table would fill up with dangling pointers. That's why the C program copied each new word: so as not to have to trust anyone. In Rust, the compiler checks the dates on every loan, and you can lend without fear.

With the whole book:

| | Allocations | Frees |
|---|---|---|
| C | 45,918 | 45,918 |
| Rust, one copy per word | 383,660 | 383,658 |
| Rust, without copies | 28 | 26 |

From 383,660 blocks to 28: the text, its lowercase copy, the filing cabinet and its moves, and little else. And the output is the same.

### 8 · Two translators

The Morisco in Toledo took a month and a half. With two translators, each with half the book, would they have taken half as long? Only if the two of them work at the same time and neither has to wait for the other. My computer has two cores (chapter 19): two translators.

The plan is this:

1. **Cut** the text into two halves, without splitting any word.
2. Each thread turns **its half** into lowercase and **counts** it in its own `HashMap`. They don't share anything: there's no need for a `Mutex`.
3. At the end, the two `HashMap`s are **joined** into one, adding them up.

```text
fn cut_point(text: &str) -> usize {
    let mut i = text.len() / 2;
    while !text.is_char_boundary(i) || text[i..].starts_with(char::is_alphabetic) {
        i += 1;
    }
    i
}

fn main() {
    let text = fs::read_to_string("quijote.txt").expect("can't read quijote.txt");
    let (a, b) = text.split_at(cut_point(&text));
    let (a, b) = thread::scope(|s| {
        let other = s.spawn(|| a.to_lowercase());
        let b = b.to_lowercase();
        (other.join().unwrap(), b)
    });
    let total = thread::scope(|s| {
        let other = s.spawn(|| count(&a));
        let mut mine = count(&b);
        for (p, n) in other.join().unwrap() {
            *mine.entry(p).or_insert(0) += n;
        }
        mine
    });
    // … and it's sorted and printed as before
}
```

`cut_point` starts in the middle of the text and moves forward to a place where it can be cut. It has to meet two conditions. The first is `is_char_boundary`: not being halfway through a letter, between the two bytes of an `ñ` (In depth, section 9). The second is not being halfway through a word: if what comes next is a letter, it keeps moving.

After that, the same thing twice: `thread::scope` (chapter 19) starts **another** thread with the half `a` and, meanwhile, the main thread does `b`. That way both of them work at once. The threads borrow `a` and `b`, and `scope` guarantees that the threads finish before `a` and `b` are freed. That's why there's no need for `move` or for `Arc`.

And here's what the clock says, as in chapter 25: 101 times each, counting the book from the moment it has been read until the table is full.

:::{tip} Predict
Which will be faster, the C program or the first one in Rust? And how much will the two threads gain?
:::

```{anywidget} ../widgets/medidas.mjs
{"archivo":"datos/medidas/26-palabras-1.json","config":{"etiqueta":"the clock","titulo":"Counting Don Quixote","idea":"The four ways count the same thing. Each bar shows how many of the 101 runs took that long.","rayas":["mediana"],"notas":{"In C (gcc -O2)":"The program from the C book, with its handmade table, compiled with <code>gcc -O2</code>. It copies each new word with <code>strdup</code>, and looks at the UTF-8 bytes one by one.","One copy per word":"The direct translation, the one in section 5. It asks for a block per word, and even so it's as fast as the one in C: asking for a small block is very quick.","No copies":"Turning the whole book into lowercase and counting borrowed pieces. Somewhat faster, and with 28 allocations instead of 383,660.","No copies, two threads":"Two cores, each one with half the book. It doesn't take half as long: joining the two filing cabinets, at the end, is done by a single thread."}}}
```

The C program and the direct translation into Rust are **equally fast**: about 27 to 29 milliseconds. Rust doesn't win just for being Rust. Without copies it gains a little more. And with two threads, about 16 milliseconds: it isn't half, because there's one part that isn't split up. A single thread joins the two filing cabinets, while the other one waits. It's Amdahl's law, from chapter 19.

What does change is what it took to write it. Doing this same thing in C, with two threads, is possible. But each thread would need its own handmade table, you'd have to join them by hand, and no compiler would warn you if both threads touched the same table at once. In Rust, if you try it, it doesn't compile.

::::{div}
:class: afondo
### 9 · Cutting without breaking anything

:::{tip} Predict
`"año"` (“year”) has 3 letters, but 4 bytes. If you cut it in half, at byte 2, what's left on each side?
:::

```rust
fn main() {
    let text = String::from("año");
    let middle = text.len() / 2;
    let (a, b) = text.split_at(middle);
    println!("[{a}] [{b}]");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/26-palabras-10.json","config":{"etiqueta":"panic","titulo":"Half an ñ","idea":"The ñ is bytes 1 and 2. Cutting at 2 would split it in half, and a &str can't start halfway through a letter."}}
```

A panic. Byte 2 is the second half of the `ñ`, and no `&str` can start or end there: it wouldn't be UTF-8. `split_at` checks it, and would rather stop everything than give you a broken piece. It's the same promise as in section 1: a `String` is always valid UTF-8, even when you cut it.

In C, the same cut would be made without a warning, and each half would have half a character. That's why `cut_point` asks first, with `is_char_boundary`.

The second condition of `cut_point`, not splitting words, is watched over by nobody but you. If you cut `caber` (“to fit”) into `c` and `aber`, the program doesn't complain: it simply counts two words that don't exist (exercise 7).

### 10 · C's hash, in Rust

Rust's `HashMap` doesn't use the function `hash` from the C book, but one called **SipHash**. It's slower, but it has an advantage: it carries a random key, a different one on each run. That way nobody can prepare a text with thousands of words that land in the same slot, which is the attack from 2011 that we saw in chapter 13.

But the hash is a part you can swap. All you have to do is write a `Hasher`, a trait (chapter 14) with two methods: `write`, which receives the bytes, and `finish`, which gives the result.

```text
use std::hash::{BuildHasherDefault, Hasher};

#[derive(Default)]
struct Djb2(u64);

impl Hasher for Djb2 {
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = self.0.wrapping_mul(33).wrapping_add(b as u64);
        }
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

type FastDjb2 = BuildHasherDefault<Djb2>;
```

It's the same `h = h * 33 + c` as in the C book. It's missing the 5381 at the start: `Default` leaves it at 0. With `HashMap<&str, u32, FastDjb2>`, the filing cabinet uses this hash instead of SipHash. In the version without copies, counting goes from about 19 milliseconds to about 17. You save 10%, but you give up the protection. When you're counting the words in *Don Quixote*, nobody is going to attack you. For a server that counts whatever it's sent, you'd better stay with SipHash.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| Reading the book | `fs::read_to_string`, which checks the UTF-8 | `fread` and `realloc` | `open(…).read()` |
| Splitting it into words | `split(\|c\| !c.is_alphabetic())` | `letter`, looking at the bytes | `c.isalpha()`, letter by letter |
| Counting | `HashMap` and `entry` | A hash table made by hand | `collections.Counter` |
| Sorting | `sort_by` with `then` | `qsort` with `compare` | `most_common(10)` |
| Freeing | By itself, at the end of each block | `clear` and `free` | The garbage collector |
| With two cores | `thread::scope`, and the compiler keeps watch | Threads by hand, and nobody keeps watch | Processes: threads in regular Python don't compute at the same time |

This is the Python program. It prints exactly the same thing as the ones in Rust and C, checked with `diff`:

```python
from collections import Counter
text = open("quijote.txt", encoding="utf-8").read()
words = "".join(c.lower() if c.isalpha() else " " for c in text).split()
count = Counter(words)
print(len(words), "words,", len(count), "different")
for p, n in count.most_common(10):
    print(f"{n:7d} {p}")
```

In regular Python, a global lock, the GIL, lets only one thread compute at a time. Since Python 3.14 there's also a version without it, which [is now official](https://peps.python.org/pep-0779/), but it's installed separately.
:::

## Connections

- **Zipf's law.** Multiply the rank of each word by the number of times it appears. The tenth, `se` (“himself”, “herself”): 10 × 4752 = 47,520. The twentieth, `como` (“as”, “like”): 20 × 2270 = 45,400. The hundredth, `mis` (“my”): 100 × 388 = 38,800. The thousandth, `obligado` (“obliged”): 1000 × 36 = 36,000. Except for the first one, which goes its own way, from rank 2 to rank 1000 the product always stays between 35,640 and 57,855. The number of times a word appears is, more or less, **inversely proportional** to its rank. The linguist George Zipf noticed it in the 1930s, and it happens in almost any book, in almost any language. That's why there are so many words that appear only once: in *Don Quixote*, 11,151, almost half of the different ones.
- **MapReduce.** What the two threads did, splitting up the work, counting each piece separately and joining them at the end, has a name. In 2004, two engineers at Google, Jeffrey Dean and Sanjay Ghemawat, turned it into a system for splitting up a calculation among thousands of computers. And the example they explained it with in their [paper](https://www.usenix.org/legacy/events/osdi04/tech/full_papers/dean/dean_html/index.html) was this very one: counting how many times each word appears in a pile of documents.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"c","ruta":"/chapters/words","texto":"The original that was translated: the hash table by hand, Valgrind and Cachegrind."},
{"libro":"python","ruta":"/chapters/dictionaries","texto":"Counter, the filing cabinet that already knows how to count."},
{"libro":"cpp","ruta":"/chapters/words","texto":"The same project, with the library's table and with destructors playing the part of free."},
{"libro":"haskell","ruta":"/capitulos/palabras","texto":"The same project, with the same book and the same output, without a single variable that changes."},
{"libro":"go","ruta":"/capitulos/palabras","texto":"The same project. And the two translators, with goroutines and channels."}
]}
```

## What is still missing

The Python program in the box is the shortest of the three. But on my computer it takes about 0.3 seconds to count the book, and the Rust one takes less than 30 milliseconds. Python takes ten times as long.

In chapter 24, Python called Rust functions. What if this counter, the fast one, could be used from Python as if it were Python, with an `import` and nothing else? A real module, which receives a Python string and returns a Python dictionary. It's the last project: *A fast module for Python*.

## Exercises

1. **The top twenty.** Change the `take(10)` to a `take(20)`. Which words are numbers 11 to 20?

2. **The characters.** With `count.get("quijote")`, how many times do `quijote`, `sancho`, `dulcinea` and `rocinante` (Don Quixote's horse) appear? Why does `get` return an `Option`?

3. **Only once.** How many different words appear only once? Hint: `count.values().filter(…).count()`.

4. **The longest one.** Which is the longest word in *Don Quixote*? Is it the same one if you count bytes, with `len`, as if you count letters, with `chars().count()`? Find a word with 18 letters that has 19 bytes.

5. **Without the filter.** Take the `.filter(|p| !p.is_empty())` out of section 5. How many “words” does it count now? Which one comes first, and how many times?

6. **Three and four threads.** Split the book into three pieces, or into four. On a computer with two cores, do you think that will be faster than two pieces? Measure it with the median.

::::{div}
:class: afondo
7. **Cutting without looking.** In the program with two threads, change `cut_point(&text)` to `text.len() / 2`. With *Don Quixote*, is there a panic? Does it give the same result? Which word has been split?

8. **Before or after?** Section 7 turns the whole text into lowercase and then splits it. Section 5 does it the other way around: it splits it and then turns each word into lowercase. With *Don Quixote* the result is the same. What about `"İstanbul"`, with the Turkish capital `İ`, which has a dot? Try it, and look at which letters come out of `"İ".to_lowercase()`.
::::

## Answers

1. `con` (“with”, 4275), `por` (“by”, 3945), `lo` (“it”, 3492), `las` (“the”, 3486), `le` (“him”, “her”, 3420), `su` (“his”, “her”, 3388), `don` (2714), `del` (“of the”, 2536), `me` (“me”, 2345) and `como` (“as”, 2270). The same ones as in the C book.
2. `quijote`, 2241 times; `sancho`, 2174; `dulcinea`, 286; `rocinante`, 207. `get` returns an `Option<&u32>` because the word may not be there: `count.get("rust")` is `None`, and not a made-up 0.
3. 11,151, almost half of the 22,943 different ones (Zipf's law, in the connections).

   ```text
   let once = count.values().filter(|&&n| n == 1).count();
   ```

4. `bienintencionadamente` (“with good intentions”), 21 letters and 21 bytes: it doesn't have any two-byte letters. With `len` and with `chars().count()` you get the same one, but not always the same order: `correspondiéndoles` (“responding to them”) has 18 letters and 19 bytes, because of the `é`.
5. 459,386 pieces, of which 75,753 are empty. And the first on the list would be the empty “word”, 75,753 times, far ahead of `que`. The different ones are now 22,944: all the ones from before plus the empty one.
6. No: on my computer, with two cores, three and four threads are **slower** than two, about 15 and 16 milliseconds against 11 (counting only the book already in lowercase). The extra threads have no free core: they take turns, and on top of that there are more filing cabinets to join at the end.

::::{div}
:class: afondo
7. There's no panic: byte 1,084,144 falls between two letters, not halfway through an `ñ`. But it falls halfway through a word, the second one in “puede caber” (“can fit”): it splits it into `c` and `aber`. You get 383,634 words, one more, and 22,944 different ones, because there was no `aber` before. The top ten don't change. The bug is there, but you can't see it. That's why looking at the output isn't enough: you have to think about where you cut.
8. `"İ".to_lowercase()` gives two characters: an `i` and a dot that goes on top of it, U+0307. And that dot **isn't a letter** for `is_alphabetic`. If you split first, `İstanbul` is one word, `i̇stanbul`. If you turn it into lowercase first, the dot cuts it: you get `i` and `stanbul`. With *Don Quixote* it makes no difference because it doesn't have a single `İ`. The rules of lowercase are more complicated than they look.
::::
