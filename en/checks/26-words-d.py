import statistics, time
from collections import Counter
text = open("quijote.txt", encoding="utf-8").read()
times = []
for _ in range(5):
    t = time.perf_counter()
    words = "".join(c.lower() if c.isalpha() else " " for c in text).split()
    count = Counter(words)
    times.append(time.perf_counter() - t)
print(len(words), "words,", len(count), "different")
print(f"~ Python, counting: {statistics.median(times):.2f} s")
