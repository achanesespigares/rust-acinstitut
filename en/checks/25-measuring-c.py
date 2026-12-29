"""Chapter 25, section 6 and In depth 9: counting instructions with callgrind."""
import pathlib
import re
import subprocess
import time

def rustc(source, output, *more):
    subprocess.run(["rustc", "--edition", "2024", "-O", "-g", *more, source, "-o", output], check=True)

def count(*order):
    subprocess.run(["valgrind", "--tool=callgrind", "--callgrind-out-file=cg.out", *order],
                   capture_output=True, check=True)
    annotated = subprocess.run(["callgrind_annotate", "--inclusive=yes", "cg.out"],
                             capture_output=True, text=True).stdout
    total = int(re.search(r"([\d,]+) \(100\.0%\)\s+PROGRAM TOTALS", annotated).group(1).replace(",", ""))
    parts = {}
    for f in ("read", "sort", "median"):
        m = re.search(r"([\d,]+) \([^)]*\)\s+=> \S*::" + f + r" \(1x\)", annotated)
        if m:
            parts[f] = int(m.group(1).replace(",", ""))
    return total, parts

# The grades, with the bubble sort
rustc("program.rs", "p")
total, parts = count("./p")
print(f"~ with the bubble sort: {total:,} instructions; sort {parts['sort']:,}, read {parts['read']:,}, median {parts['median']:,}")
print("sort takes more than 90%:", parts["sort"] / total > 0.9, "| read, less than 2%:", parts["read"] / total < 0.02)
t = time.perf_counter(); subprocess.run(["./p"], capture_output=True); alone = time.perf_counter() - t
t = time.perf_counter(); count("./p"); with_it = time.perf_counter() - t
print(f"~ without callgrind {alone * 1000:.0f} ms, with callgrind {with_it * 1000:.0f} ms")

# With sort_unstable
text = pathlib.Path("program.rs").read_text().replace("sort(&mut grades);", "grades.sort_unstable();")
pathlib.Path("q.rs").write_text(text)
rustc("q.rs", "q", "-A", "dead_code")
print("with sort_unstable, the median:", subprocess.run(["./q"], capture_output=True, text=True).stdout.strip())
total_q, _ = count("./q")
print(f"~ with sort_unstable: {total_q:,} instructions")
print("with sort_unstable, less than a tenth:", total_q < total / 10)

# The sum from section 1, twice
pathlib.Path("s.rs").write_text("""fn sum(up_to: u64) -> u64 {
    let mut t = 0;
    for n in 0..up_to {
        t += n * n % 7;
    }
    t
}

fn main() {
    println!("{}", sum(10_000_000));
}
""")
rustc("s.rs", "s")
a, _ = count("./s")
b, _ = count("./s")
print(f"~ the sum: {a:,} and {b:,} instructions")
print("twice, the same number:", a == b)

# In order and jumping around: the same work, a different time
pathlib.Path("h.rs").write_text(pathlib.Path("25-measuring-c.saltos").read_text())
rustc("h.rs", "h")
order, _ = count("./h", "order")
jumps, _ = count("./h", "jumps")
print(f"~ in order {order:,} instructions, jumping around {jumps:,}")
print("almost the same (less than one in a million apart):", abs(order - jumps) < order / 1e6)
times = {m: subprocess.run(["./h", m], capture_output=True, text=True).stderr.strip() for m in ("order", "jumps")}
print(f"~ time spent adding: in order {times['order']}, jumping around {times['jumps']}")
