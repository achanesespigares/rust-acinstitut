from collections import Counter
text = open("quijote.txt", encoding="utf-8").read()
words = "".join(c.lower() if c.isalpha() else " " for c in text).split()
count = Counter(words)
print(len(words), "words,", len(count), "different")
for p, n in count.most_common(10):
    print(f"{n:7d} {p}")
