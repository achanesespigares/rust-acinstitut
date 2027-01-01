---
title: "Performance: measuring"
subtitle: How long does it take you to get to work?
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

How long does it take you to get to work?

On a Monday in August, with the city empty, fifteen minutes. On a rainy Wednesday, with an accident on the ring road, forty-five. If someone asks you, you don't say fifteen or forty-five. You say: “usually, about twenty”.

And if a friend tells you that their shortcut is faster, it isn't enough to try it for one day. If there was no traffic that day, any route looks fast.

Measuring **one day** says almost nothing. You have to measure many and look at them all together.

## The question

Chapter 24 ended with a confession. I gave figures, “fifty times” and “more than three times as long”, after running the program once and looking at the clock.

How do you really measure how fast a program is? And how do you know where to start speeding it up?

## The idea

Measuring a program has three traps, and each one has its remedy:

| The trap | The remedy |
|---|---|
| The compiler skips the work that nobody looks at | `--release`, and `black_box` |
| You get a different number every time | Measure many times and keep the **median** |
| You speed up something that doesn't matter | **Profile** before you touch anything |

## Building it

### 1 · A stopwatch

Rust comes with a stopwatch, `Instant`. You start it with `now`, and `elapsed` says how much time has gone by:

```text
use std::time::Instant;

fn sum(up_to: u64) -> u64 {
    let mut t = 0;
    for n in 0..up_to {
        t += n * n % 7;
    }
    t
}

fn main() {
    let clock = Instant::now();
    let r = sum(10_000_000);
    println!("{r}, in {:?}", clock.elapsed());
}
```

On my computer, compiled in the usual way, it takes about **70 milliseconds**. With `-O`, or with `cargo run --release`, about **11**. Six or seven times less, with the same program.

So the first rule is an easy one: **never measure without optimizing**. It would be like timing a runner in hiking boots.

### 2 · The work that nobody looks at

Now, with `-O`, we measure the same thing, but without keeping the result:

```text
let clock = Instant::now();
sum(10_000_000);
println!("{:?}", clock.elapsed());
```

**About 60 nanoseconds**: almost two hundred thousand times less. Have we discovered a trick? No: the compiler has seen that nobody uses the result, and **it hasn't done the sum**.

:::{tip} Predict
There are two functions. Both of them call the same sum. How many instructions will each one have?
:::

```rust
use std::hint::black_box;

fn sum(up_to: u64) -> u64 {
    let mut t = 0;
    for n in 0..up_to {
        t += n * n % 7;
    }
    t
}

pub fn ignored() {
    sum(10_000_000);
}

pub fn watched() {
    let n = black_box(10_000_000);
    black_box(sum(n));
}
```

```{anywidget} ../widgets/ensamblador.mjs
{"archivo":"datos/ensamblador/25-medir-1.json","config":{"etiqueta":"black_box","titulo":"The work that nobody looks at","idea":"Both of them call the same sum of ten million numbers. The only thing that changes is who looks at the result.","antes":"How many instructions will each one have?","fichas":[{"fn":"ignored","rotulo":"Nobody looks"},{"fn":"watched","rotulo":"With black_box","calla":true}],"despues":"Nobody looks: <b>just one instruction</b>, the return. With <code>black_box</code>, the whole sum, for real","notas":[["Returns. And nothing else: no loop, no multiplications, no sum"]]}}
```

It's the sheet on the fridge from chapter 18: the cook doesn't make a dish that nobody is going to eat.

**`black_box`** is just that, a black box. When you put something in it, the compiler doesn't know where it's going or where it came from. So it has to really work it out, and it can't guess it ahead of time. You put it at both ends: around what goes in and around what comes out.

### 3 · The same thing a thousand times

There's no trap left now. But if you run it twice, you'll get two different numbers. Let's take a thousand measurements of the same sum, one after another, and then a thousand more while the computer is busy with four other programs:

```text
for _ in 0..1000 {
    let clock = Instant::now();
    black_box(sum(black_box(&v)));
    println!("{}", clock.elapsed().as_nanos());
}
```

:::{tip} Predict
With the computer busy, which will move more: the median or the mean?
:::

```{anywidget} ../widgets/medidas.mjs
{"archivo":"datos/medidas/25-medir-1.json","config":{"etiqueta":"the noise","titulo":"The same thing a thousand times","idea":"Each bar counts how many of the thousand measurements took that long. Turn on the lines and compare the two series.","rayas":["mediana"],"notas":{"Quiet computer":"Almost all of them fall into one narrow pile. But there are a few, on the right, that took quite a bit longer: at that moment, the computer was busy with something else.","With four more programs":"The pile is almost the same, and the median barely moves. But turn on the mean: two measurements of more than a millisecond have sent it <b>through the roof</b>. Now 988 of the thousand measurements take less than the mean."}}}
```

The **median** is the measurement in the middle: if you line them up from fastest to slowest, the one that ends up in 500th place. The **mean** adds them all up and shares them out.

Any odd measurement throws the mean off, because a single very large one is enough to drag it along. Not the median: the one in 500th place doesn't care how long the one in 1000th place takes.

So, to say how long a program takes, use the median. And if you want to know how long it might take at worst, for example for a web page that can't keep anyone waiting, look at the tail: the 990th out of a thousand.

### 4 · Benchmarks

Doing all that by hand gets tiring. That's what benchmarking libraries are for. A simple one is [`divan`](https://crates.io/crates/divan): it repeats each function hundreds of times, and gives you the minimum, the median and the mean.

Do you remember the fight in chapter 18? We counted instructions, and the pretty one had **one fewer per pass**. We said that it won. Let's measure it:

```text
#[divan::bench]
fn by_hand(b: divan::Bencher) {
    let v: Vec<i32> = (0..10_000).map(|n| n % 100).collect();
    b.bench(|| by_hand(black_box(&v)));
}
```

```text
$ cargo bench
sum         fastest       │ slowest       │ median        │ mean
├─ by_hand  3.502 µs      │ 52.27 µs      │ 3.505 µs      │ 4.037 µs
╰─ pretty   3.501 µs      │ 7.094 µs      │ 3.505 µs      │ 3.546 µs
```

**A tie**: the same median, to the nanosecond. I've repeated it several times, and sometimes one wins by a whisker and sometimes the other. One fewer instruction, of the cheapest kind, doesn't show on the clock. Counting instructions gives you clues, but **it isn't measuring**.

And look at the `slowest` column: one of the hundred measurements of `by_hand` took fifteen times longer than the rest. That's why the `mean` of `by_hand` comes out higher. The median doesn't even flinch.

### 5 · The shelf

But sometimes the clock says something that you can't see in the code.

The processor doesn't go to memory to get one number. It gets **a whole strip**: 64 bytes, eight of our numbers. And it keeps them in a pocket it has right beside it, the **cache**, and taking them out of there is very fast. It's like going to the library for a book and finding that the librarian doesn't bring you one book: they bring you the shelf.

:::{tip} Predict
Three ways of storing the same million numbers. In all three, a million additions. Will they take the same time?
:::

```{anywidget} ../widgets/medidas.mjs
{"archivo":"datos/medidas/25-medir-2.json","config":{"etiqueta":"the cache","titulo":"The same million additions","idea":"The three sums do exactly the same thing: a million numbers, from 0 to 999,999. The only thing that changes is where they're stored. Each one, 101 times.","rayas":["mediana"],"notas":{"Vec, in order":"All the numbers, one after another. Every time the processor goes to memory, it brings back a whole strip, and the next seven are already in its pocket.","Linked list":"Each number is in a storage unit of its own, and each storage unit says where the next one is. The processor can't ask for the next one until it has opened this one.","Vec, jumping around":"The same numbers, in the same Vec, but added up in a jumbled order. From each strip it brings back, it uses one and throws away the rest."}}}
```

Look at the medians. The same work, **ten times** slower.

With the Vec in order, every trip to the shelf gives you eight additions. Jumping around, just one: the other seven stay in the pocket unused, and by the time they're finally needed, they're gone. And the linked list is worse than it looks: to know where the next number is, you have to wait until you've read this one. Nothing can be asked for in advance.

That's why, in Rust, the answer is almost always **a Vec**. We said so in chapter 13, in the table “Which one do I choose?”. Now you know why.

### 6 · Where does the time go?

Suppose that a program reads two thousand grades, sorts them and finds the one in the middle, and you want it to go faster. Where do you start?

**By not guessing.** A **profiler** runs the program and writes down which function each instruction is spent in. One that comes with almost every Linux is `valgrind --tool=callgrind`:

```text
fn read(text: &str) -> Vec<u32>          // splits the text into numbers
fn sort(v: &mut [u32])                   // bubble sort
fn median(v: &[u32]) -> u32              // takes the one in the middle
```

```text
$ valgrind --tool=callgrind ./grades
$ callgrind_annotate --inclusive=yes callgrind.out.*
20,745,982 (100.0%)  PROGRAM TOTALS
19,019,519 (91.68%)  => …::sort (1x)
   379,566 ( 1.83%)  => …::read (1x)
         7 ( 0.00%)  => …::median (1x)
```

More than 90% of the work is in `sort`. If you had spent the afternoon improving `read`, the most you could have gained is less than 2%. And `median`, seven instructions: don't even look at it.

If you swap the bubble sort for the library's `sort_unstable`, the whole program goes from about 20.7 million instructions to **1.8**. A single line, in just the right place.

Donald Knuth put it in writing in 1974, in an [article](https://doi.org/10.1145/356635.356640) that is often quoted and seldom read: we should forget about small efficiencies almost all the time, because premature optimization is **the root of all evil**. And in the next sentence he added that we **shouldn't pass up** the remaining 3%. But to find that 3%, first you have to measure.

### 7 · What I owed you from chapter 24

Now I've measured it properly: each thing seven times, the median, and everything inside functions, so that Python gets a level playing field.

| | Once, in 24 | Seven times, the median |
|---|---|---|
| Ten million calculations, Python against Rust | 53 times faster | **about 60** times |
| `twice`, a million times, crossing the border | more than three times as slow | **about 4 and a half times** as slow |

The conclusions hold up: doing all the work in Rust pays off, and crossing the border for every little thing doesn't. But the numbers weren't exact. Nor are these: one afternoon I got 56 times, and another, 64. That's why they're given as round numbers. And the first time, without realizing it, I wasn't even measuring exactly the same thing.

::::{div}
:class: afondo
### 8 · When the statistics get fooled too

Another benchmarking library, [Criterion](https://crates.io/crates/criterion), goes one step further: it compares each measurement with the previous one and tells you whether the change is real or just noise. I ran it twice in a row, **without changing so much as a comma**:

```text
pretty    time:   [3.6308 µs 3.6526 µs 3.6779 µs]
          change: [−8.0824% −5.8042% −3.7494%] (p = 0.00 < 0.05)
          Performance has improved.
```

A 6% improvement, it says, and it's very sure of itself. But I haven't touched anything. And a third time, once again without touching anything:

```text
pretty    time:   [3.7056 µs 3.7467 µs 3.7942 µs]
          change: [+3.6086% +4.9928% +6.3919%] (p = 0.00 < 0.05)
          Performance has regressed.
```

Now it's 5% worse.

The calculations are right. What fails is one of the assumptions: that the computer is in the same state for both measurements. Mine is a server that shares its processor with others, and between one measurement and the next, someone had finished their work. In statistics it's called a **systematic error**: repeating more times doesn't fix it, because it pushes all the measurements the same way.

Remedies: **interleave** the measurements of the two versions, instead of doing one after the other; repeat the experiment another day; and be suspicious of any small improvement that you can't explain.

### 9 · Counting instead of timing

There's another way to measure that has no noise: **counting instructions**. Callgrind runs the program on a make-believe processor, and counts. The sum from section 1, with `-O`:

```text
$ valgrind --tool=callgrind ./sum
I   refs:      115,299,407
$ valgrind --tool=callgrind ./sum
I   refs:      115,299,407
```

The same number, down to the last digit, time after time. It's perfect for comparing two versions of a program without the noise getting in the way.

But it has two drawbacks. The program is far slower while you're counting it: the one from section 6, which takes about 5 milliseconds, takes more than 400 with callgrind.

And, above all, an instruction that waits for memory counts the same as one that doesn't. I've counted the Vec from section 5, added up in order and jumping around, with the same program:

| | Instructions | Time spent adding |
|---|---|---|
| In order | 132,434,246 | about 10 ms |
| Jumping around | 132,434,257 | about 27 ms |

Eleven instructions' difference, out of a hundred and thirty-two million. For callgrind, it's the same work. The clock, on the other hand, says that it takes almost three times as long.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| The stopwatch | `Instant::now()` | `clock_gettime` | `time.perf_counter()` |
| Not letting it skip the work | `black_box` | `volatile`, or a trick with assembly | No need: it never skips it |
| The benchmark | `divan`, Criterion | A loop by hand with the stopwatch | `timeit` |
| Where does the time go? | callgrind, `perf` | callgrind, `perf` | `cProfile` |

Python never skips the work because it doesn't have a compiler that optimizes like Rust's. That's why, in Python, the trap in section 2 doesn't exist. And that's also why it's slower.
:::

## Connections

- **Mathematics.** If there are ten people in a bar who earn 2000 euros a month and someone who earns two million walks in, the **mean** salary in the bar becomes about 180,000 euros. The **median** is still 2000. That's why salary statistics give the median, and that's why benchmarks do too. In statistics, the median is called **robust**: it puts up with a few wild numbers.
- **Knuth's 3%.** The program in section 6 spent more than 90% of its time in a nine-line function. That's no coincidence: in almost every program, the time is concentrated in very few places. The hard part isn't fixing them, but **finding them**. And Amdahl's law, which we saw with threads in chapter 19, says how much you can gain at most: if a part weighs less than 2%, however much you improve it, the program won't even be 2% faster.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"julia","ruta":"/chapters/performance","texto":"Measuring is a habit there: with @btime, which also repeats and keeps the best one."},
{"libro":"c","ruta":"/chapters/optimizer","texto":"What the optimizer does when nobody is looking, and why you have to hide the results from it."},
{"libro":"python","ruta":"/chapters/tuples-and-sets#measuring-with-timeit","texto":"timeit, built in: it repeats, and advises you to look at the fastest measurement."},
{"libro":"go","ruta":"/chapters/measuring","texto":"Benchmarks come with the language: go test -bench."}
]}
```

## What is still missing

You now have all the tools. You know how to let the compiler help you, split the program into modules, test it, talk to other languages and measure.

It's time to use them all together, on something real. In the C book, one of the last projects was **counting the words in *Don Quixote***: more than two million bytes, with a hash table made by hand, its `malloc`s and its `free`s, in about thirty to fifty milliseconds.

How do you do that in Rust? Will it be just as fast without touching a single pointer? And what if we use both of the computer's cores at once?

## Exercises

1. **Three flaws.** This program wants to know how long `sort` takes. Find three things that make the measurement worthless. Hint: it's compiled with `rustc program.rs`.

   ```text
   let clock = Instant::now();
   sort(&mut grades);
   println!("{:?}", grades);
   println!("{:?}", clock.elapsed());
   ```

2. **Mean or median.** Nine measurements, in microseconds: 12, 11, 13, 12, 250, 12, 11, 13 and 12. Work out the mean and the median. Which would you give, if someone asks you how long it takes?

3. **Too fast.** A classmate proudly shows you that their squaring function now takes 0 nanoseconds. This is their measurement. What has happened? How would you fix it?

   ```text
   let clock = Instant::now();
   for n in 0..1_000_000 {
       let _ = square(n);
   }
   println!("{:?}", clock.elapsed());
   ```

4. **Rows or columns.** A table of 2000 × 2000 numbers is stored in a Vec, row after row. Which will be faster, adding it up going along the rows or going down the columns? Why?

5. **Where is it worth it?** A program takes 10 seconds. The profiler says: `sort`, 92%; `read`, 2%; the rest, 6%. How long will it take if you make `read` ten times faster? And if you do the same with `sort`?

6. **Is it fair?** Someone compares the same algorithm in Rust and in Python. They compile the Rust one with `cargo build` and measure it once, while the system is updating. What would you tell them?

::::{div}
:class: afondo
7. **Always the HashMap?** To look up a name among ten, which do you think will be faster: going through a `Vec` of ten pairs, or asking a `HashMap`? Write a benchmark with `divan` and check it.

8. **What the counter doesn't see.** Callgrind says that the program that adds up the Vec in order and the one that adds it up jumping around run the same instructions, give or take eleven. How can one of them take almost three times as long? What would you measure to see it?
::::

## Answers

1. (1) It isn't optimized: you have to compile with `-O`. (2) It measures just once. (3) The `println!` of the grades is also inside the stopwatch, and printing to the terminal is terribly slow: the `elapsed` should come right after `sort`. And there's even a fourth: if the grades were already sorted beforehand, the measurement says nothing about an unsorted list.
2. Sorted: 11, 11, 12, 12, **12**, 12, 13, 13, 250. The median is 12. The mean, $346 / 9 \approx 38.4$: three times as much, and none of the nine measurements looks anything like it. I'd say 12 µs, and that once it took 250.
3. Nobody looks at the result, and the compiler has skipped the whole loop (section 2). With `black_box(square(black_box(n)))`.
4. Along the rows, because it goes through memory in order, and every strip that the processor brings back is used in full. Down the columns, it jumps 2000 numbers each time. On my computer, about 12 milliseconds along the rows and about 17 down the columns. The difference is small because its cache is huge and almost the whole table fits in it. On a laptop it's much more noticeable.
5. `read` goes from 0.2 s to 0.02: the program takes 9.82 s. You've gained less than 2%. `sort` goes from 9.2 s to 0.92: the program takes **1.72** s, almost six times less.
6. Three things: to compile with `--release`; to measure many times and give the median; and to do it with the computer quiet. And, while they're at it, to measure the Python one with `timeit` too, under the same conditions.

::::{div}
:class: afondo
7. With ten, the `Vec`. On my computer, looking it up in the Vec takes about 5 nanoseconds, and in the HashMap it takes about 17: to answer, the HashMap first has to work out a hash of the name, and that costs more than looking at ten pairs that are all together in the cache. With a thousand names, it's a different story. That's why you measure.
8. Because instructions aren't everything: jumping around, many of them have to **wait** for the number to arrive from memory, and waiting doesn't count as an instruction. You have to look at the clock, or count the cache misses. Callgrind can count those too, with `--cache-sim=yes`.
::::
