---
title: Rust from Python and with C
subtitle: The language of the control tower
---

```{anywidget} ../widgets/rutas.mjs
{}
```

## Starting point

A Japanese plane is landing in Lima. The pilot doesn't speak Spanish, and the controller in the tower doesn't speak Japanese. And yet they understand each other perfectly.

They speak **aviation English**, which is hardly anyone's mother tongue. Since 2008, [the ICAO has required](https://www.icao.int/operational-safety/language-proficency) a minimum level of it from pilots and controllers on international flights. And it's a very limited kind of English. It's no use for telling a joke or for talking about poetry. It has numbers, runway names and a handful of set phrases. And when the pilot gets an instruction, they **read it back** word for word, so that the tower can check that they've understood it.

It isn't much, but it's what **everyone** can speak.

## The question

The last chapter ended at work, with a program in Python that nobody is going to throw away.

How do two programs written in different languages talk to each other? Can Python use your Rust function, and Rust use one from C?

## The idea

Programs have their own control-tower English too: **the language of C**. Python can speak it, because it's written in C. So can Rust.

And it's just as limited. Only **numbers** and **addresses** cross the border. No `String`, `Vec` or `Option`; no owners and no loans.

To speak it, Rust needs three things:

| | What it is | In the tower |
|---|---|---|
| `extern "C"` | This function speaks the common language | Speaking aviation English |
| `#[unsafe(no_mangle)]` | Its name is written exactly as it is | Giving your call sign, no nicknames |
| A `cdylib` | A library that others can load | Having a radio frequency |

## Building it

### 1 · A name that can be understood

This is a library with two functions. One of them has the sign on it, and the other doesn't:

```text
#[unsafe(no_mangle)]
pub extern "C" fn twice(n: i32) -> i32 {
    n * 2
}

pub extern "C" fn triple(n: i32) -> i32 {
    n * 3
}
```

You compile it as a library that others can load:

```text
$ rustc --edition 2024 --crate-type cdylib border.rs
```

And out comes `libborder.so` (on Windows it would be a `.dll`, and on a Mac a `.dylib`). If you ask it what it has to offer to outsiders, with `nm -D`, it answers:

```text
twice
```

Not a trace of `triple`. For Rust it's a function like any other, with a name that Rust makes up (something like `_RNvCs…_6border6triple`, because a program can have many `triple`s, each in its own module), and it hasn't been put out by the door. With `no_mangle` you ask it to leave the name exactly as it is, so that it can be called from outside.

Notice that the sign says `unsafe`: if two libraries had a function called `twice`, they would clash. And that is something the compiler can't check.

### 2 · Python knocks at the door

From Python, you open the door with `ctypes`, which comes built in:

```text
import ctypes

r = ctypes.CDLL("./libborder.so")
print(r.twice(21))
```

It prints 42. But it doesn't always go so well.

:::{tip} Predict
Before you step through each call, guess what Python will print.
:::

```{anywidget} ../widgets/frontera.mjs
{"config":{"titulo":"What crosses the border","etiqueta":"ctypes","idea":"Python calls a Rust function. Choose a call and step through it: you'll see which bytes go out, what Rust understands and what comes back.","rust":["#[unsafe(no_mangle)]","pub extern \"C\" fn twice(n: i32) -> i32 {","    n * 2","}"],"llamadas":[{"boton":"twice(21)","python":["import ctypes","r = ctypes.CDLL(\"./libborder.so\")","print(r.twice(21))"],"pasos":[{"narr":"Python knows nothing about `twice`: neither what it receives nor what it returns. So it **assumes** the simplest thing: a C integer, which is 4 bytes long."},{"ida":[["15","00","00","00"]],"idaTxt":"the 21, in 4 bytes","narr":"It puts the 21 into 4 bytes and leaves it at the border. Watch out, they go backwards: the small byte comes first (chapter 2)."},{"entiende":"n = 21","narr":"Rust picks up those 4 bytes and reads them as an `i32`: 21. So far everything fits, because what Python assumed is exactly what it was."},{"vuelta":["2a","00","00","00"],"vueltaTxt":"the 42","sale":"42","narr":"Rust leaves the result at the border, and Python turns it into one of its own numbers. It prints `42`."}]},{"boton":"twice(4294967301)","python":["import ctypes","r = ctypes.CDLL(\"./libborder.so\")","print(r.twice(4294967301))"],"pasos":[{"narr":"Now, a very big number. Python assumes once again that `twice` receives 4 bytes."},{"ida":[["05","00","00","00"]],"idaTxt":"only the 4 lowest bytes fit","narr":"But 4,294,967,301 doesn't fit in 4 bytes. Python keeps the four lowest ones, which are a 5, and **it doesn't tell you**."},{"entiende":"n = 5","narr":"Rust receives a 5. It has no way of knowing that it was meant to be something else."},{"vuelta":["0a","00","00","00"],"vueltaTxt":"the 10","sale":"10","mal":true,"narr":"And Python prints `10`, without batting an eye. It's the most dangerous kind of error: the one that gives no error at all."}]},{"boton":"twice(2.5)","python":["import ctypes","r = ctypes.CDLL(\"./libborder.so\")","print(r.twice(2.5))"],"pasos":[{"narr":"Now, a number with decimals."},{"ida":[],"sale":"ArgumentError: argument 1: TypeError: Don't know how to convert parameter 1","mal":true,"narr":"Python doesn't know how to turn a decimal into a C integer, and it refuses: `ArgumentError`. This time, at least, it tells you. Nothing has crossed."}]},{"boton":"average(7.0, 8.0)","rust":["#[unsafe(no_mangle)]","pub extern \"C\" fn average(a: f64, b: f64) -> f64 {","    (a + b) / 2.0","}"],"python":["import ctypes","r = ctypes.CDLL(\"./libborder.so\")","r.average.argtypes = [ctypes.c_double, ctypes.c_double]","print(r.average(7.0, 8.0))"],"pasos":[{"narr":"So that it doesn't happen again, we tell Python what `average` receives: two `c_double`s, 8-byte decimals. We've forgotten to say what it returns."},{"ida":[["00","00","00","00","00","00","1c","40"],["00","00","00","00","00","00","20","40"]],"idaTxt":"the 7.0 and the 8.0","narr":"That's better: two decimal numbers cross, 8 bytes each."},{"entiende":"a = 7.0, b = 8.0","narr":"Rust reads them correctly, and works out 7.5."},{"vuelta":["00","00","00","00","00","00","1e","40"],"vueltaTxt":"the 7.5, in the drawer for decimals","narr":"And it leaves the 7.5 where decimals are left: in a **drawer** of the processor. Integers are left in a different one."},{"sale":"2","mal":true,"narr":"Python, which doesn't know that the answer is a decimal, looks in the drawer **for integers**, and prints whatever is there. On my computer, a `2`. It's fixed with one more line: `r.average.restype = ctypes.c_double`."}]},{"boton":"divide(7, 0)","rust":["#[unsafe(no_mangle)]","pub extern \"C\" fn divide(a: i32, b: i32) -> i32 {","    a / b","}"],"python":["import ctypes","r = ctypes.CDLL(\"./libborder.so\")","print(r.divide(7, 0))","print(\"still here\")"],"pasos":[{"narr":"Last of all, a division by zero. Python has no idea that this can't be done."},{"ida":[["07","00","00","00"],["00","00","00","00"]],"idaTxt":"the 7 and the 0","narr":"A 7 and a 0 cross."},{"entiende":"a = 7, b = 0: panic!","narr":"Rust tries to divide and **panics**. Normally, a panic unwinds the functions one by one until it gets to `main`. But there's no Rust `main` here: what lies further down is Python."},{"vuelta":[],"sale":"Aborted: all of Python has crashed","mal":true,"narr":"A panic **can't cross** the border. So Rust stops the whole process, right there and then. And the process was Python: with its windows, its charts and whatever you hadn't saved. It never gets to print `still here`."}]}]}}
```

Behind the first three surprises there's the same cause: **Python hasn't been able to read the function's signature**. What travels across the border is loose bytes, with no label. So Python assumes, and what it assumes isn't always true.

That's why it's a good habit to do what the pilot does: **read the instruction back**. Before calling, you tell Python what the function receives and what it returns:

```text
r.average.argtypes = [ctypes.c_double, ctypes.c_double]
r.average.restype = ctypes.c_double
```

And there's no way to check that what you're telling it is true. If you get it wrong, nobody will warn you.

### 3 · Now the other way around: Rust calls C

Calling C from Rust is the same thing, but from the other side. C has a function, `abs`, that takes away a number's sign. To use it, you have to tell Rust what it's like:

```rust
unsafe extern "C" {
    fn abs(n: i32) -> i32;
}

fn main() {
    println!("{}", abs(-7));
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/24-frontera-1.json","config":{"etiqueta":"E0133","idea":"Rust knows that abs exists, but it can't see what's inside.","titulo":"A function from C","traduce":{"call to unsafe function":"a dangerous function is called here","call to unsafe function `abs` is unsafe and requires unsafe block":"calling `abs` is dangerous, and it has to be done inside an `unsafe`"}}}
```

Rust can't read the code of `abs`: it's in another library, written in another language. It only has **your word** for what it's like. That's why any function from outside is dangerous, and calling it has to be signed for.

But some functions can't do any harm, whatever number you give them. For those, whoever writes the declaration signs **once**, and writes `safe fn`:

```rust
unsafe extern "C" {
    safe fn abs(n: i32) -> i32;
}

fn main() {
    let cold = -7;
    let degrees = abs(cold);
    println!("{degrees}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/24-frontera-2.json","config":{"etiqueta":"safe fn","idea":"This time, whoever declares it signs that abs is safe with any number.","titulo":"Already signed for"}}
```

It's the light switch from chapter 21: the signature is **in just one place**, and whoever uses it doesn't have to worry.

### 4 · A string is an address

What if you want to give a string to C? A string doesn't cross. What crosses is **where it starts**.

And where does it end? In C, a string ends wherever there's a byte that is zero, the `\0`. That's why, to know how long it is, you have to go through the whole thing. That's what `strlen` does:

```rust
use std::ffi::c_char;

unsafe extern "C" {
    unsafe fn strlen(p: *const c_char) -> usize;
}

fn main() {
    let text = b"hello\0how are you\0";
    let p = text.as_ptr() as *const c_char;
    let n = unsafe { strlen(p) };
    println!("{n}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/24-frontera-3.json","config":{"etiqueta":"strlen","idea":"There are two phrases in text. Each one ends with a \\0, as in C.","titulo":"Counting up to the zero"}}
```

Five. It stops at the first zero, and it doesn't see what comes after it. What if there were no zero at all? It would go on reading, storage unit after storage unit, until it happened to come across one. That's why `strlen` is an `unsafe fn`: it's your signature that promises that the zero is there.

In Rust, a string keeps a note of how long it is (chapter 8), and it has no zero at the end. To give it to C you have to make one in C's style, with `CString`, or write it like this from the start: `c"hello"`.

### 5 · A list is two slips of paper

The same goes for lists: what crosses is **where they start** and **how many items they have**, on two separate slips. It's a slice from chapter 8, taken apart.

On the Rust side, the first thing you do is put it back together:

```rust
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sum(p: *const i32, n: usize) -> i32 {
    // SAFETY: the caller promises that there are n numbers at p.
    let grades = unsafe { std::slice::from_raw_parts(p, n) };
    let mut total = 0;
    for grade in grades {
        total += grade;
    }
    total
}

fn main() {
    let list = [7, 8, 9];
    let total = unsafe { sum(list.as_ptr(), 3) };
    println!("{total}");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/24-frontera-4.json","config":{"etiqueta":"sum","idea":"main plays the part of Python: it gives sum an address and a number.","titulo":"A slice, on two slips of paper"}}
```

Look at its shape: the signature is ugly, with its raw pointers, but from line 4 on you're home again. A real slice, and the inspector on duty once more.

From Python, this is how you call it:

```text
r.sum.argtypes = [ctypes.POINTER(ctypes.c_int), ctypes.c_size_t]
grades = (ctypes.c_int * 3)(7, 8, 9)
print(r.sum(grades, 3))
```

### 6 · Who clears the table?

Owners don't cross the border either. If Rust gives Python something that lives on the heap, who gives it back?

:::{tip} Predict
`new` asks for a piggy bank on the heap and gives `main` its address. When the program ends, is it given back?
:::

```rust
pub struct PiggyBank {
    coins: u32,
}

#[unsafe(no_mangle)]
pub extern "C" fn new() -> *mut PiggyBank {
    Box::into_raw(Box::new(PiggyBank { coins: 0 }))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn insert(p: *mut PiggyBank, n: u32) {
    unsafe {
        (*p).coins += n;
    }
}

fn main() {
    let p = new();
    unsafe {
        insert(p, 5);
    }
    println!("done");
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/24-frontera-5.json","config":{"etiqueta":"into_raw","idea":"main plays the part of Python: it asks for a piggy bank, puts 5 coins in… and leaves.","titulo":"Who clears the table?"}}
```

No. `into_raw` takes the piggy bank out of its `Box`, and from that moment on **it has no owner**: it's an address on a slip of paper (chapter 21). Nobody is going to give it back of their own accord.

Does Python give it back? It doesn't know how. As far as Python is concerned, `p` is a number. What if it asks C to free it, with `free`? No good either: Rust was the one who asked for it, and everyone gives storage units back **at their own window**.

The rule is the same as in any restaurant: **whoever brings the plate clears it away**. The library provides a function for that:

```text
#[unsafe(no_mangle)]
pub unsafe extern "C" fn discard(p: *mut PiggyBank) {
    unsafe { drop(Box::from_raw(p)) }
}
```

`from_raw` puts the piggy bank back into a `Box`, and the `Box` does what it knows how to do: at the end, it gives it back. Now all Python has to do is remember to call it, once and only once. Nobody checks that either.

### 7 · A scare doesn't cross

In the viewer in section 2, a division by zero brought down **all of Python**. To stop that from happening, everything that can go wrong has to be turned into a number, as is done in C:

```text
#[unsafe(no_mangle)]
pub unsafe extern "C" fn divide(a: i32, b: i32, out: *mut i32) -> i32 {
    if b == 0 {
        return 1;                  // 1: it can't be done
    }
    unsafe { *out = a / b };
    0                              // 0: all good
}
```

The result travels on a slip of paper, and what the function returns only says whether it went well. Thousands of C libraries work this way. It does the job, but you have to check the number every time, and nobody makes you do it.

### 8 · An interpreter: PyO3

All of this is a lot of work, and very delicate. So someone has written an interpreter: [PyO3](https://github.com/PyO3/pyo3), a crate that translates **everything else**. With it, you write your function in everyday Rust:

```text
#[pyfunction]
fn sum(grades: Vec<i32>) -> i32 {
    grades.iter().sum()
}
```

And from Python you call it like anything else: `calc.sum([7, 8, 9])`. Look at what the interpreter does when things go wrong:

| From Python | With `ctypes` | With PyO3 |
|---|---|---|
| `sum("hello")` | Anything at all crosses | `TypeError` |
| A number that doesn't fit | It gets cut, without warning | `OverflowError` |
| A panic in Rust | All of Python crashes | `PanicException`, which can be caught |
| Who gives the list back | You, by hand | It takes care of that |

Behind the scenes, numbers and addresses are still crossing, but you no longer see them. We'll use PyO3 in a big way in the last chapter, 27.

### 9 · Is it worth it?

I've measured it on my computer, with PyO3. This calculation makes ten million passes:

```text
sum(n * n % 7 for n in range(10_000_000))
```

In Python it takes about **0.6 seconds**. The same function written in Rust takes **0.011**: about **fifty times less**.

Now, the other way around. `twice(n)`, a million times. In Python, 0.07 seconds. Asking Rust for it through `ctypes`, one at a time: **0.24**. More than three times as long!

The border has **customs**. Crossing it costs far more than multiplying by two. So you don't cross it for every little thing: you cross **once**, with all the work, and come back with the result.

That's what many of the Python libraries that everyone uses have done, such as Polars or Pydantic, or the linter Ruff. On the outside they're Python. On the inside, Rust.

::::{div}
:class: afondo
### 10 · The order of the fields

If what crosses is a `struct`, there's one more problem. In chapter 9 we saw that Rust **reorders the fields** so that they take up less room. C never does: it leaves them in the order they were written in. If each one lays them out in its own way, the fields that get read will be the wrong ones.

```rust
struct Mixed {
    a: u8,
    b: u32,
    c: u8,
}

#[repr(C)]
struct MixedC {
    a: u8,
    b: u32,
    c: u8,
}

fn main() {
    let one = Mixed { a: 1, b: 2, c: 3 };
    let two = MixedC { a: 1, b: 2, c: 3 };
    println!("{} {}", size_of_val(&one), size_of_val(&two));
    println!("{}", one.a + one.c + two.a + two.c);
    println!("{}", one.b + two.b);
}
```

```{anywidget} ../widgets/traza-rust.mjs
{"archivo":"datos/trazas/24-frontera-6.json","config":{"etiqueta":"repr(C)","idea":"The same three fields, in the same order. Only one line changes.","titulo":"The order of the fields"}}
```

With `#[repr(C)]`, the `struct` is laid out the way C would do it, gaps and all: 12 bytes instead of 8. It's what you have to put on everything that is going to cross.

And if you forget, the compiler warns you: a `struct` without `repr(C)`, a `String` or a `Vec` in an `extern "C"` function gives you a warning, `improper_ctypes_definitions`: “it isn't safe to send this across”.

### 11 · Getting called back

The border can be crossed backwards too: Python can give Rust **a function of its own**, for Rust to call. What travels across the border is the function's address:

```text
#[unsafe(no_mangle)]
pub extern "C" fn apply(f: extern "C" fn(i32) -> i32, n: i32) -> i32 {
    f(f(n))
}
```

```text
TYPE = ctypes.CFUNCTYPE(ctypes.c_int, ctypes.c_int)
plus_one = TYPE(lambda n: n + 1)
print(r.apply(plus_one, 5))
```

It prints 7. Rust has called a Python closure twice, and each time the border has been crossed there and back.
::::

:::{admonition} The same idea in three languages
:class: seealso
| | Rust | C | Python |
|---|---|---|---|
| The common language | Speaks it with `extern "C"` | It's its mother tongue | Speaks it with `ctypes` |
| A string | An address, and a zero at the end | An address, and a zero at the end | `ctypes.c_char_p` |
| If something goes wrong | A number, and not a panic | A number | An exception, if someone translates it |
| Who gives the storage units back | Whoever asked for them | Whoever asked for them | Whoever asked for them |

Python has spoken C since it was born: it's written in C, and that's why it can load libraries from any language that knows how to speak it.
:::

## Connections

- **Mathematics.** If you have to raise a matrix to the power of 100, you don't multiply it a hundred times. You switch to the basis in which it's **diagonal**, raise each number on the diagonal, and come back: $A^{100} = P\,D^{100}\,P^{-1}$. Changing basis is expensive, so you do it once on the way there and once on the way back, and you do all the work over there. It's section 9.
- **Los Rodeos, 1977.** At what is now Tenerife North Airport, a co-pilot said over the radio, *we are now at takeoff*, and the tower took it to mean that they were lined up at the end of the runway, waiting. They weren't: the plane was already racing down the runway, and it ran into another one. 583 people died, and it's [the worst accident in the history of aviation](https://en.wikipedia.org/wiki/Tenerife_airport_disaster). Ever since, the word *takeoff* has only been used to clear a plane to take off. A common language isn't enough. **Each word has to mean just one thing**.

```{anywidget} ../widgets/hilo.mjs
{"hilos":[
{"libro":"python","ruta":"/chapters/modules","texto":"The other side of the border: Python doesn't care whether a module is written in Python, in C or in Rust."},
{"libro":"c","ruta":"/chapters/pointers","texto":"The common language, at home: here everything is addresses and numbers."},
{"libro":"julia","ruta":"/chapters/performance#calling-c","texto":"Julia calls C without an interpreter: with ccall, in a single line."},
{"libro":"go","ruta":"/chapters/measuring#id-9-crossing-over-to-c-cgo","texto":"Its door to C is called cgo. And crossing it, as here, has a cost."}
]}
```

## What is still missing

“About fifty times less”, I said. And “more than three times as long”, just below it.

How do I know? I ran the programs once and looked at the clock. But what if the computer was busy with something else that time? What if the compiler noticed that the result wasn't used and skipped the work? What if it changes from one day to the next?

We've given figures **without measuring them properly**. How do you really measure how fast a program is?

## Exercises

1. **Does it cross?** Which of these types can go in an `extern "C"` function? (a) `i32`; (b) `f64`; (c) `String`; (d) `*const u8`; (e) `Vec<i32>`; (f) `bool`.

2. **No sign.** Python says `AttributeError: undefined symbol: triple`, and the function is in the library. What's missing?

3. **Two endings.** Python calls `twice(1500000000)`. With the library compiled without `-O`, all of Python crashes. With `-O`, it prints `-1294967296`. What happened in each case?

4. **A plate that no longer exists.** What's wrong with this function?

   ```text
   #[unsafe(no_mangle)]
   pub extern "C" fn seven() -> *const i32 {
       let x = 7;
       &raw const x
   }
   ```

5. **Customs.** A classmate wants to add up ten million numbers from a Python list, and calls a Rust function **for each one**: `total = r.add(total, n)`. Will it be faster than in Python? What would you suggest?

6. **An empty list.** What happens if Python calls `sum` with an empty list, `n = 0`? And with `n = 5` and a list of 3?

::::{div}
:class: afondo
7. **Counting vowels.** Write `vowels(p: *const c_char) -> usize`, which receives a C string and counts its vowels. Hint: `std::ffi::CStr::from_ptr(p)` builds a `&CStr`, which knows where it ends, and `to_bytes()` gives you its bytes.

8. **A piggy bank that clears itself away.** In Python, `with` is for getting something cleared away when you leave a block, whatever happens. Write a class `PiggyBank` in Python that calls `new` when it's created and `discard` when it leaves the `with`. What advantage does it have over calling `discard` by hand?
::::

## Answers

1. (a), (b), (d) and (f). They're numbers or addresses, and C has the same ones. (c) and (e) can't: a `String` is three pieces, with an owner, and C knows nothing about that. The compiler warns you: `not FFI-safe`.
2. `#[unsafe(no_mangle)]`. Without it, the function has a name made up by Rust and it isn't in sight. Python looks for `triple`, and can't find it.
3. Three billion doesn't fit in an `i32`. Without `-O`, Rust checks it and panics, and the panic can't cross the border: everything crashes (section 7). With `-O`, it doesn't check and wraps around (chapter 3). Both are bad, but the second one is worse: you don't notice.
4. `x` lives on the stack of `seven`, and when `seven` ends, its frame disappears. Python receives the address of a place that already belongs to someone else: it's the old slip from chapter 21. You have to ask for space on the heap (with `Box::into_raw`) and also provide the function that gives it back.
5. It will be **slower**: it crosses the border ten million times (section 9). They should hand over the whole list, with `sum(p, n)`, and cross just once.
6. With `n = 0`, `from_raw_parts` builds an empty slice and you get 0: nothing is read. Mind you, the address has to be a good one, even if it isn't used. With `n = 5` and 3 items, two numbers that aren't in the list get read: **undefined behavior**. The caller had promised that there were `n` numbers at `p`, and they lied.

::::{div}
:class: afondo
7. One way:

   ```text
   #[unsafe(no_mangle)]
   pub unsafe extern "C" fn vowels(p: *const c_char) -> usize {
       // SAFETY: the caller promises that p is a string that ends in zero.
       let text = unsafe { CStr::from_ptr(p) };
       text.to_bytes().iter().filter(|b| b"aeiou".contains(*b)).count()
   }
   ```

   Careful: this only counts vowels without an accent. Letters with an accent take up two bytes (chapter 8).

8. One way:

   ```text
   class PiggyBank:
       def __enter__(self):
           self.p = r.new()
           return self
       def __exit__(self, *_):
           r.discard(self.p)
   ```

   With `r.new.restype = ctypes.c_void_p` and `r.discard.argtypes = [ctypes.c_void_p]`: an address is 8 bytes long, not 4. The advantage is that `__exit__` is called **even if there's an error** halfway through. It's Rust's `drop`, done by hand.
::::
