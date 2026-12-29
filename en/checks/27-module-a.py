import statistics, time
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import words

text = open("quijote.txt", encoding="utf-8").read()

def with_counter(t):
    return Counter("".join(c.lower() if c.isalpha() else " " for c in t).split())

def median_ms(f, times=7):
    ts = []
    for _ in range(times):
        t = time.perf_counter()
        f()
        ts.append(time.perf_counter() - t)
    return statistics.median(ts) * 1e3

# Section 1: the same as Counter
c = with_counter(text)
d = words.count(text)
print("count returns a", type(d).__name__, "with", len(d), "words; the same as Counter:", d == dict(c))
print("the top ten, the same:", words.most_common(text, 10) == c.most_common(10))
print(words.most_common(text, 3))
print("different:", words.different(text))
print("the help:", words.count.__doc__)

# Section 2: the border, call by call
# a HashMap keeps no order: it is sorted by times so that the output is always the same
print(dict(sorted(words.count("¡Él, SEÑOR! Él").items(), key=lambda kv: -kv[1])))
print(words.most_common("¡Él, SEÑOR! Él", 1))
print(words.count(""))
for call in ['words.count(b"hello")', 'words.count(None)', 'words.count("\\ud800 hello")',
                'words.most_common("yes", 0)', 'words.most_common("yes", -1)', 'words.first_word("1605")']:
    try:
        print(call, "→", eval(call))
    except BaseException as e:
        print(call, "→", type(e).__name__ + ":", e, "| is it an Exception?", isinstance(e, Exception))
print(words.first_word("Hello, world!"))

# Section 5: two Python threads, with the GIL and without it
i = len(text) // 2
while text[i].isalpha():
    i += 1
halves = [text[:i], text[i:]]

def two_threads(f):
    with ThreadPoolExecutor(2) as threads:
        a, b = threads.map(f, halves)
    total = Counter(a)
    total.update(b)
    return total

print("two threads, with the GIL, the same:", two_threads(words.count) == c)
print("two threads, without the GIL, the same:", two_threads(words.count_unlocked) == c)

# Exercise 5: the top ten, in Python or in Rust
print("Counter(count).most_common(10) == most_common(10):", Counter(d).most_common(10) == words.most_common(text, 10))
print(f"~ Python with Counter {median_ms(lambda: with_counter(text), 3):.0f} ms; Rust, the whole dict {median_ms(lambda: words.count(text)):.1f} ms")
print(f"~ just counting {median_ms(lambda: words.different(text)):.1f} ms; top ten {median_ms(lambda: words.most_common(text, 10)):.1f} ms")
print(f"~ two threads with the GIL {median_ms(lambda: two_threads(words.count)):.1f} ms; without the GIL {median_ms(lambda: two_threads(words.count_unlocked)):.1f} ms")
print(f"~ top ten in Python, over the dict from Rust {median_ms(lambda: Counter(words.count(text)).most_common(10)):.1f} ms")
