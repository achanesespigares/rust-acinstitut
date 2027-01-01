---
title: "Project: a fast module for Python"
subtitle: Changing the engine without touching the steering wheel
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

When a car gets a new, better engine, the driver doesn't have to learn anything. The steering wheel is in the same place, so are the pedals, and the key starts it just the same. The only thing they notice is that the car goes faster.

Many of the Python libraries that people use every day are made like that. On the outside they're Python: you install them with `pip` and you use them with `import`. On the inside, the engine is written in another language. NumPy has one in C. And more and more of them have one in Rust: the core of Pydantic, which checks the data of half the world, or Polars, which does the same as pandas, only faster.

## The question

In chapter 26, counting the words in *Don Quixote* took Python about 0.3 seconds, and Rust less than 30 milliseconds. In chapter 24, Python was already calling Rust functions, but by hand, with ctypes, and only numbers and addresses could cross.

How do you turn the Rust counter into a real module, one that Python uses with an `import` like any other? One that receives a Python `str` and returns a Python `dict`? What happens at the border with a 2 MB text, with errors, with threads? And how much do you gain in the end?

## The idea

Two tools do the work:

- **PyO3** is a Rust library that plays the part of **customs**. You write ordinary Rust functions with a label, `#[pyfunction]`, and PyO3 writes for you everything that you did by hand in chapter 24: checking the types, converting them and converting the errors.
- **maturin** is the tool that compiles the module and packs it as a Python package, the kind you install with `pip`.

At customs, each thing is converted like this:

| From Python | To Rust | And back |
|---|---|---|
| `str` | `&str`, borrowed and not copied | `String` → a new `str` |
| `int` | `usize`, `u32`, `i64`…, if it fits | `u32` → `int` |
| `dict` | `HashMap` | `HashMap` → a new `dict` |
| `list` | `Vec` | `Vec<(String, u32)>` → a list of tuples |
| | `Err(…)` | → the exception you choose |
| | A panic | → `PanicException` |

What comes in is **borrowed** whenever possible. What goes out is **created**: Python needs objects of its own. And there, as at any customs, you pay.

## Building it

### 1 · A real module

A PyO3 module is a Cargo crate (chapter 22) that is compiled as a library for other languages, just as in chapter 24:

```text
$ cargo new --lib words
$ cd words
$ cargo add pyo3
```

And in its `Cargo.toml`, you make the library one of those that are loaded from outside:

```text
[lib]
crate-type = ["cdylib"]
```

The code is the counter from chapter 26, with three labels. `#[pymodule]` says that the `mod` is a Python module. `#[pyfunction]` says which functions can be seen from Python. And the comments with three slashes, `///`, become the help in Python: what `help(words.count)` prints.

```text
use pyo3::prelude::*;

/// Counting words, with the engine in Rust.
#[pymodule]
mod words {
    use pyo3::exceptions::PyValueError;
    use pyo3::prelude::*;
    use std::collections::HashMap;

    fn pieces(text: &str) -> HashMap<&str, u32> {
        let mut times = HashMap::new();
        for p in text
            .split(|c: char| !c.is_alphabetic())
            .filter(|p| !p.is_empty())
        {
            *times.entry(p).or_insert(0) += 1;
        }
        times
    }

    /// How many times each word appears, in lowercase.
    #[pyfunction]
    fn count(text: &str) -> HashMap<String, u32> {
        let lowercase = text.to_lowercase();
        pieces(&lowercase)
            .into_iter()
            .map(|(p, n)| (p.to_string(), n))
            .collect()
    }
}
```

`pieces` has no label: it belongs in the back room, not on the bakery counter (chapter 22). Python doesn't see it.

To compile it and install it, you use maturin, inside a Python virtual environment:

```text
$ python3 -m venv .venv
$ source .venv/bin/activate
$ pip install maturin
$ maturin develop --release
```

And from Python, like any other module:

```text
>>> import words
>>> count = words.count(open("quijote.txt", encoding="utf-8").read())
>>> count["quijote"]
2241
>>> type(count)
<class 'dict'>
```

A Python `dict`, with the 22,943 words, the same as the one that `Counter` gives: I've checked it word by word. The driver hasn't noticed a thing. And the engine?

:::{tip} Predict
In chapter 26, Rust counted the book in about 27 milliseconds, and Python, in about 280. If you call Rust from Python, how long do you think it will take?
:::

```{anywidget} ../widgets/medidas.mjs
{"archivo":"datos/medidas/27-modulo-1.json","config":{"etiqueta":"the engine","titulo":"The same car, another engine","idea":"Both ways count the whole of Don Quixote and give the same result. Each bar shows how many of the 31 runs took that long.","rayas":["mediana"],"notas":{"Python, with Counter":"The version from chapter 26: Python looks at the letters one by one, and Counter counts.","Rust, from Python":"One line of Python, words.count(text), and Rust does the work. The time includes going through customs both ways."}}}
```

About **275 milliseconds** against about **35**: almost eight times less. It isn't the ten times of chapter 26, because now you have to pay customs. That's what section 3 looks at.

### 2 · Customs, up close

The module has more functions. `most_common(text, n)` returns the `n` words that appear most, and `first_word(text)` returns the first word in the text. That last one has a bug in it on purpose.

:::{tip} Predict
In chapter 24, with ctypes, `twice(4294967301)` returned a 10 without any warning. What do you think will happen now if you give `count` something that isn't a `str`?
:::

```{anywidget} ../widgets/frontera.mjs
{"config":{"titulo":"PyO3's customs","etiqueta":"PyO3","idea":"Python calls the Rust module. Choose a call and step through it: you'll see what crosses, what Rust understands and what comes back.","pyrotulo":"with import","rsrotulo":"the module","rust":["#[pyfunction]","fn count(text: &str) -> HashMap<String, u32> {","    let lowercase = text.to_lowercase();","    pieces(&lowercase)","        .into_iter()","        .map(|(p, n)| (p.to_string(), n))","        .collect()","}"],"llamadas":[{"boton":"count(\"¡Él, SEÑOR! Él\")","python":["import words","print(words.count(\"¡Él, SEÑOR! Él\"))"],"pasos":[{"narr":"Python calls `count` with a `str` (“Him, SIR! Him”). This time Python doesn't have to assume anything, as it did with ctypes: PyO3 has put in writing what each function expects."},{"ida":[["str"]],"idaTxt":"borrowed, in UTF-8: it isn't copied","narr":"PyO3 checks that it's a `str` and asks Python for its text in UTF-8. Rust receives it as a `&str`: a **borrow** of the Python object itself. The text isn't copied, not even if it were the whole of Don Quixote."},{"entiende":"text = \"¡Él, SEÑOR! Él\"","narr":"Rust counts as in chapter 26: it turns the text into lowercase and counts the pieces."},{"vuelta":["dict","str","int","str","int"],"vueltaTxt":"a new dict, with its keys and its numbers","sale":"{'él': 2, 'señor': 1}","narr":"Rust returns a `HashMap<String, u32>`, and PyO3 converts it into a Python `dict`. To do that it creates each key as a Python `str` and each number as an `int`. Here there are just a few. With Don Quixote, one for each of its 22,943 different words, and its number. And the order of the keys can change from one time to the next: a `HashMap` doesn't keep any."}]},{"boton":"count(b\"hello\")","python":["import words","print(words.count(b\"hello\"))"],"pasos":[{"narr":"Now, `b\"hello\"`: some bytes, which aren't a `str`."},{"ida":[],"sale":"TypeError: 'bytes' object is not an instance of 'str'","mal":true,"narr":"PyO3 checks it **before** calling Rust, and refuses with a Python exception. Nothing crosses. Compare it with the `twice(4294967301)` from chapter 24, which got through without a warning."}]},{"boton":"count(\"\\ud800\")","python":["import words","print(words.count(\"\\ud800 hello\"))"],"pasos":[{"narr":"A strange `str`: it starts with `\\ud800`, half a character of the kind that Python lets you store and UTF-8 doesn't."},{"ida":[],"sale":"UnicodeEncodeError: 'utf-8' codec can't encode character '\\ud800' in position 0: surrogates not allowed","mal":true,"narr":"It's a `str`, but it can't be written in UTF-8. And a Rust `&str` is always UTF-8: that's the promise from chapter 26. PyO3 keeps it at the border, and Python gets one of its own errors."}]},{"boton":"most_common(\"yes\", 0)","rust":["#[pyfunction]","fn most_common(text: &str, n: usize) -> PyResult<Vec<(String, u32)>> {","    if n == 0 {","        return Err(PyValueError::new_err(\"n has to be at least 1\"));","    }","    // … counts, sorts and returns the first n","}"],"python":["import words","print(words.most_common(\"yes\", 0))"],"pasos":[{"narr":"`most_common` receives a string and how many words you want. What if you ask for 0?"},{"ida":[["str"],["int"]],"idaTxt":"the text, borrowed, and the 0, which fits in a usize","entiende":"text = \"yes\", n = 0","narr":"0 is a valid number for a `usize`, so it crosses. But it makes no sense to ask for zero words."},{"vuelta":["ValueError"],"vueltaTxt":"the Err is converted into an exception","sale":"ValueError: n has to be at least 1","mal":true,"narr":"The function returns an `Err` (chapter 12) with a `PyValueError`, and PyO3 converts it into a Python `ValueError`, with your message. For whoever calls it from Python, it's an error like any other."}]},{"boton":"most_common(\"yes\", -1)","rust":["#[pyfunction]","fn most_common(text: &str, n: usize) -> PyResult<Vec<(String, u32)>> {","    if n == 0 {","        return Err(PyValueError::new_err(\"n has to be at least 1\"));","    }","    // … counts, sorts and returns the first n","}"],"python":["import words","print(words.most_common(\"yes\", -1))"],"pasos":[{"narr":"Now, −1."},{"ida":[],"sale":"OverflowError: can't convert negative int to unsigned","mal":true,"narr":"A `usize` has no negatives. PyO3 does the conversion carefully, like the `try_from` in chapter 3, and refuses before calling Rust. Your `if n == 0` never even gets looked at."}]},{"boton":"first_word(\"1605\")","rust":["#[pyfunction]","fn first_word(text: &str) -> String {","    let lowercase = text.to_lowercase();","    let p = lowercase","        .split(|c: char| !c.is_alphabetic())","        .find(|p| !p.is_empty());","    p.unwrap().to_string()","}"],"python":["import words","print(words.first_word(\"1605\"))"],"pasos":[{"narr":"`first_word` has a bug in it on purpose: it doesn't allow for a string without words."},{"ida":[["str"]],"idaTxt":"borrowed","entiende":"text = \"1605\"","narr":"`find` doesn't find any word and returns `None`. And `unwrap` panics."},{"vuelta":["PanicException"],"vueltaTxt":"PyO3 catches the panic before it crosses","sale":"PanicException: called `Option::unwrap()` on a `None` value","mal":true,"narr":"A panic can't cross into Python: it would mean unwinding one language's stack from another (chapter 24). PyO3 catches it at the border and converts it into an exception, `PanicException`. But watch out: it isn't an `Exception`, and an `except Exception` **doesn't catch it**. A panic is a bug in the program, not a mistake by whoever uses it."}]}]}}
```

Not one bad call gets to do any harm. PyO3's customs checks everything that comes in, just as the compiler checks everything you write. What was your responsibility in chapter 24, reading the instruction back with `argtypes`, is now done by the function's signature. `fn count(text: &str)` is the instruction, and PyO3 carries it out.

Errors have two routes, and it pays to choose well:

- If the **caller is to blame**, for example for asking for zero words, return an `Err` with the Python exception that suits it. The signature becomes `PyResult<…>`, which is a `Result` with a Python error inside, and `PyValueError::new_err("…")` is the usual `ValueError`.
- If **you're to blame**, for a bug in the program, the panic reaches Python as a `PanicException`. And since it isn't an `Exception`, it doesn't get hidden in any old `except Exception`: you see it.

### 3 · What customs costs

What comes in costs almost nothing: the text is borrowed. What goes out does cost something: each word in the `dict` is a new Python object, with its `str` and its `int`.

:::{tip} Predict
There are three functions that count the whole book, and the only thing that changes is what they return: a number, the top ten or the whole `dict`. Which one will take the longest? And how much longer?
:::

```{anywidget} ../widgets/medidas.mjs
{"archivo":"datos/medidas/27-modulo-2.json","config":{"etiqueta":"customs","titulo":"What you pay at the border","idea":"All five count the whole of Don Quixote. What changes is what they return and how they split up the work. Each one, 101 times.","rayas":["mediana"],"notas":{"Returns a number":"different(text): it counts and returns how many different words there are. Only one int goes through customs.","Returns the top ten":"most_common(text, 10): it counts, sorts the 22,943 words and returns ten tuples. Sorting costs something; sending ten tuples across costs almost nothing.","Returns the whole dict":"count(text): the same, but 22,943 keys and their numbers come back. About 7 milliseconds more than the number alone: that's what it costs to create all those Python objects.","Two threads, with the GIL":"Two Python threads, each one with half the book, calling count. Slower than just one: the GIL lets only one work at a time, and on top of that the two dicts have to be joined.","Two threads, without the GIL":"The same, with count_unlocked, which lets go of the GIL while it counts (section 4). Now they do both work at once."}}}
```

Look at the medians of the first three. Just counting, about 26 milliseconds. The top ten, about 29: sorting 22,943 words costs something. And the whole `dict`, about 33. The 7 milliseconds' difference from the first one is customs: creating 22,943 Python keys and 22,943 Python numbers, and putting them in a `dict`.

The rule is the one from chapter 24: **let few things cross**. If Python only needs the top ten, it shouldn't carry the whole book back to sort it itself (exercise 5).

### 4 · Letting go of the GIL

The GIL, which chapter 26 mentioned, is a lock (chapter 19): Python's global lock. While one thread has it, no other Python thread can work. And when Python calls a Rust function, it hands the lock over to that function: while Rust counts, the rest of Python waits.

But counting words doesn't touch any Python object. The text is already borrowed, and the `HashMap` belongs to Rust. Rust could let go of the GIL while it counts, and another Python thread could do something else, or count the other half of the book.

```text
/// Like count, but it lets go of the GIL while it counts.
#[pyfunction]
fn count_unlocked(py: Python<'_>, text: &str) -> HashMap<String, u32> {
    py.detach(|| {
        let lowercase = text.to_lowercase();
        pieces(&lowercase)
            .into_iter()
            .map(|(p, n)| (p.to_string(), n))
            .collect()
    })
}
```

The parameter `py: Python<'_>` is the **proof that you have the GIL**. PyO3 gives it to you when it calls the function, and the only way to get one is to have the GIL. `py.detach` lets go of the GIL, runs the closure and takes it back at the end. Inside the closure there's no GIL, and that's why you can't touch any Python object there. If you try, it doesn't compile (In depth, section 6).

From Python, two threads, each one with half the book, and at the end the two `dict`s are joined:

```text
from collections import Counter
from concurrent.futures import ThreadPoolExecutor

def two_threads(f):
    with ThreadPoolExecutor(2) as threads:
        a, b = threads.map(f, halves)
    total = Counter(a)
    total.update(b)
    return total
```

Go back to the viewer above and look at the last two series. With `count`, which doesn't let go of the GIL, two threads take about 43 milliseconds: longer than just one. The threads pass the lock back and forth, each one works when the other doesn't, and on top of that the two `dict`s have to be joined at the end. With `count_unlocked`, about 25: both cores work at once.

In C, you do the same thing with two macros, `Py_BEGIN_ALLOW_THREADS` and `Py_END_ALLOW_THREADS`. They work just as well, but if you touch a Python object between the two, nobody warns you: the program simply fails, once in a while. In Rust, it doesn't compile.

::::{div}
:class: afondo
### 5 · A wheel for each Python

`maturin develop` compiles the module and installs it on your computer. To give it to others, `maturin build --release` packs it into a **wheel**, the format of the packages that `pip` installs:

```text
$ maturin build --release
📦 Built wheel for CPython 3.13 to …/target/wheels/words-0.1.0-cp313-cp313-manylinux_2_34_x86_64.whl
```

The name says it all: `words`, version `0.1.0`, for **CPython 3.13** (`cp313`), and for Linux on an `x86_64` processor. It's no good with any other version of Python: the module has been compiled against the insides of 3.13.

There's another option. Part of Python's interface with C promises not to change: the stable ABI, or `abi3`. If the module only uses that part, a single wheel is good for all the versions from a given one onward. In `Cargo.toml`:

```text
pyo3 = { version = "0.30.1", features = ["abi3-py310"] }
```

```text
📦 Built wheel for abi3 Python ≥ 3.10 to …/target/wheels/words-0.1.0-cp310-abi3-manylinux_2_34_x86_64.whl
```

Now it's `cp310-abi3`: one wheel for Python 3.10 and everything after it. Why not from 3.9 on? Because lending a `str` as a `&str` without copying it needs a function that didn't make it into the stable ABI until Python 3.10. With an earlier version, PyO3 still accepts `&str` as an argument, but it copies the whole text on every call without telling you.

### 6 · The GIL, in the types

For Rust, a Python object is a `Bound<'py, PyAny>`: it carries inside it the proof that you have the GIL, with its lifetime `'py` (chapter 10). This function wants to know how many letters a `str` has, and it asks without the GIL:

```text
use pyo3::prelude::*;
use pyo3::types::PyString;

#[pyfunction]
fn letters(py: Python<'_>, text: Bound<'_, PyString>) -> usize {
    py.detach(|| text.len().unwrap())
}
```

```text
error[E0277]: `*mut pyo3::Python<'static>` cannot be shared between threads safely
```

E0277: the `Sync` license from chapter 19. `detach` only accepts closures that could safely be taken to another thread. And a Python object can't be: without the GIL, another thread could be changing it. PyO3 has written that into the types, with a field that doesn't have the license, and the compiler does the rest. It's the same idea as in the whole book: in C you have to remember the rule; here, the compiler enforces it.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust, with PyO3 | C, with the CPython API | Python |
|---|---|---|---|
| Declaring a function | `#[pyfunction]` | A table of `PyMethodDef` | `def` |
| Receiving a `str` | `text: &str`, borrowed | `PyArg_ParseTuple(args, "s", &text)` | It's already its own |
| Returning a `dict` | `HashMap<String, u32>` | `PyDict_New` and `PyDict_SetItem`, one by one | `return` |
| Counting references | PyO3, by itself | `Py_INCREF` and `Py_DECREF`, by hand | By itself |
| Errors | `Err(PyValueError::new_err(…))` | `PyErr_SetString` and return `NULL` | `raise` |
| Letting go of the GIL | `py.detach`, and the compiler keeps watch | `Py_BEGIN_ALLOW_THREADS`, and nobody keeps watch | You can't, except in the Python without a GIL |
| Packaging | maturin | setuptools | setuptools, or any other |

In C, forgetting a single `Py_DECREF` is a leak, and one too many is an object freed twice. It's the whole C book, all over again, in every function.
:::

## Connections

- **The two-language problem.** You try out an idea in a comfortable language, like Python, and when it works you rewrite it in a fast one, like C. This chapter does it on a small scale: the steering wheel in Python and the engine in Rust. In 2012, four researchers introduced Julia precisely so as not to have to do that, with an article titled [*Why We Created Julia*](https://julialang.org/blog/2012/02/why-we-created-julia): a language that would be as comfortable as Python and as fast as C at the same time. Two answers to the same question: split the work between two languages, or make one that is good for both things.
- **The libraries you already use.** What you've done here is what libraries like [Pydantic](https://github.com/pydantic/pydantic-core), whose core is written in Rust with PyO3 and maturin, or [Polars](https://github.com/pola-rs/polars) do on a large scale. The list of projects at [PyO3](https://github.com/PyO3/pyo3) has dozens more.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"python","ruta":"/chapters/modules","texto":"The other side of customs: import doesn't care which language the engine is written in."},
{"libro":"julia","ruta":"/chapters/performance","texto":"The other answer to the two-language problem: just one, comfortable and fast at the same time."},
{"libro":"c","ruta":"/chapters/words","texto":"The counter that this one came from, with its table made by hand."},
{"libro":"go","ruta":"/chapters/measuring#id-9-crossing-over-to-c-cgo","texto":"cgo: Go's customs for talking to C, with its own price for crossing."}
]}
```

## What is still missing

This is where the book ends. You've seen ownership and borrowing, types that don't let you forget a case, threads that don't get in each other's way, what the compiler does internally, and two real projects. But Rust has more corners than can fit in one book: the macros that write code, programs for boards with no operating system, Rust in the browser with WebAssembly, or the border of `unsafe` taken all the way.

And the biggest thing of all is still missing: the other languages. The same *Don Quixote*, with the same rules, is also counted in the C, C++, Haskell and Go books of this collection. Haskell does it without a single variable that changes. Go, with two translators who pass each other messages instead of sharing anything. Each language answers the same question differently, and that's where you learn what you gain and what you pay with each one.

## Exercises

1. **One more function.** Add to the module `times(text: &str, word: &str) -> u32`, which says how many times a word appears. What does `words.times(quijote, "quijote")` return? And with `"Quijote"`, with a capital letter?

2. **An empty string.** What does `words.count("")` return? Is it an error?

3. **No text.** What happens with `words.count(None)`? Which one raises the error, Rust or PyO3?

4. **Why not a `ValueError`?** `most_common("yes", 0)` gives a `ValueError` with your message, but `most_common("yes", -1)` gives an `OverflowError` that you haven't written. Why?

5. **Sorting in Python.** `Counter(words.count(text)).most_common(10)` and `words.most_common(text, 10)`: do they give the same thing? Which one do you think takes less time? Measure it.

6. **Who catches the panic?** Wrap `words.first_word("1605")` in a `try` with `except Exception`. What happens? And with `except BaseException`?

::::{div}
:class: afondo
7. **The universal wheel.** Compile the module with `abi3-py310` and look at the name of the wheel. Change `text: &str` to `text: String` in `count`: what changes in the cost of going through customs? Why would you no longer need Python 3.10 with `String`?

8. **Without the GIL, really.** In `count_unlocked`, why can `text` be used inside `detach`, if it comes from a Python object? Hint: look at its type, and at what section 6 says about the `Sync` license.
::::

## Answers

1. 2241. With `"Quijote"` it gives 0: the module turns the text into lowercase, but not the word you're looking for. The right thing is to turn that into lowercase too, inside `times`, with `word.to_lowercase()`.

   ```text
   #[pyfunction]
   fn times(text: &str, word: &str) -> u32 {
       let lowercase = text.to_lowercase();
       pieces(&lowercase)
           .get(word.to_lowercase().as_str())
           .copied()
           .unwrap_or(0)
   }
   ```

2. An empty `dict`, `{}`. It isn't an error: a string without words has zero words.
3. `TypeError: 'None' is not an instance of 'str'`. PyO3 raises it, at customs, before calling Rust. Rust never sees the `None`: as far as it's concerned, `text` is always a `&str`.
4. Because the `-1` never reaches your function. `n` is a `usize`, which has no negatives, and PyO3 has to convert the Python `int` before calling. It doesn't fit, and that conversion fails with an error of its own, `OverflowError`. If you wanted your `ValueError` for negatives too, `n` would have to be an `i64`, and the check, `if n < 1`.
5. They give the same thing. But `most_common` takes less time: on my computer, about 29 milliseconds against about 39. The Python version brings the 22,943 words through customs just to keep ten of them.
6. `except Exception` doesn't catch it: the program stops with the `PanicException`. `except BaseException` does. It's on purpose: a panic is a bug in the program, and it shouldn't be hidden among the normal errors.

::::{div}
:class: afondo
7. The wheel is now called `…-cp310-abi3-…`, and it's good for Python 3.10 and later. With `text: String`, PyO3 copies the whole text into a Rust `String` on each call: with *Don Quixote*, 2 MB more per call. But copying is something the stable ABI has allowed since before 3.10. Lending without copying isn't.
8. Because `text` is a `&str`, not a Python object: some bytes and a length. A `&str` does have the `Sync` license, and it doesn't care who has the GIL. What you can't do is use the Python object it came from, and there's no need to. For as long as the call lasts, Python can't free or change the original `str`, because it's in use and Python's `str`s can't be changed.
::::
