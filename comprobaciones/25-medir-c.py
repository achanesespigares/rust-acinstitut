"""Capítulo 25, apartado 6 y A fondo 9: contar instrucciones con callgrind."""
import pathlib
import re
import subprocess
import time

def rustc(fuente, salida, *mas):
    subprocess.run(["rustc", "--edition", "2024", "-O", "-g", *mas, fuente, "-o", salida], check=True)

def cuenta(*orden):
    subprocess.run(["valgrind", "--tool=callgrind", "--callgrind-out-file=cg.out", *orden],
                   capture_output=True, check=True)
    anotado = subprocess.run(["callgrind_annotate", "--inclusive=yes", "cg.out"],
                             capture_output=True, text=True).stdout
    total = int(re.search(r"([\d,]+) \(100\.0%\)\s+PROGRAM TOTALS", anotado).group(1).replace(",", ""))
    partes = {}
    for f in ("lee", "ordena", "mediana"):
        m = re.search(r"([\d,]+) \([^)]*\)\s+=> \S*::" + f + r" \(1x\)", anotado)
        if m:
            partes[f] = int(m.group(1).replace(",", ""))
    return total, partes

# Las notas, con la burbuja
rustc("programa.rs", "p")
total, partes = cuenta("./p")
print(f"~ con la burbuja: {total:,} instrucciones; ordena {partes['ordena']:,}, lee {partes['lee']:,}, mediana {partes['mediana']:,}")
print("ordena se lleva más del 90 %:", partes["ordena"] / total > 0.9, "| lee, menos del 2 %:", partes["lee"] / total < 0.02)
t = time.perf_counter(); subprocess.run(["./p"], capture_output=True); solo = time.perf_counter() - t
t = time.perf_counter(); cuenta("./p"); con = time.perf_counter() - t
print(f"~ sin callgrind {solo * 1000:.0f} ms, con callgrind {con * 1000:.0f} ms")

# Con sort_unstable
texto = pathlib.Path("programa.rs").read_text().replace("ordena(&mut notas);", "notas.sort_unstable();")
pathlib.Path("q.rs").write_text(texto)
rustc("q.rs", "q", "-A", "dead_code")
print("con sort_unstable, la mediana:", subprocess.run(["./q"], capture_output=True, text=True).stdout.strip())
total_q, _ = cuenta("./q")
print(f"~ con sort_unstable: {total_q:,} instrucciones")
print("con sort_unstable, menos de la décima parte:", total_q < total / 10)

# La suma del apartado 1, dos veces
pathlib.Path("s.rs").write_text("""fn suma(hasta: u64) -> u64 {
    let mut t = 0;
    for n in 0..hasta {
        t += n * n % 7;
    }
    t
}

fn main() {
    println!("{}", suma(10_000_000));
}
""")
rustc("s.rs", "s")
a, _ = cuenta("./s")
b, _ = cuenta("./s")
print(f"~ la suma: {a:,} y {b:,} instrucciones")
print("dos veces, el mismo número:", a == b)

# En orden y a saltos: el mismo trabajo, distinto tiempo
pathlib.Path("h.rs").write_text(pathlib.Path("25-medir-c.saltos").read_text())
rustc("h.rs", "h")
orden, _ = cuenta("./h", "orden")
saltos, _ = cuenta("./h", "saltos")
print(f"~ en orden {orden:,} instrucciones, a saltos {saltos:,}")
print("casi las mismas (menos de una por cada millón de diferencia):", abs(orden - saltos) < orden / 1e6)
tiempos = {m: subprocess.run(["./h", m], capture_output=True, text=True).stderr.strip() for m in ("orden", "saltos")}
print(f"~ tiempo de las sumas: en orden {tiempos['orden']}, a saltos {tiempos['saltos']}")
