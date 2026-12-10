#!/usr/bin/env python3
"""probar.py · pasa las pruebas (#[test]) de algunos programas del libro.

Para cada programas/NOMBRE.rs que lleva al lado un NOMBRE.opciones con "pruebas" (lo escribe
extraer.py a partir del visualizador widgets/pruebas.mjs), y para cada versión del programa:
  1. cambia en el programa lo que diga esa versión;
  2. lo compila con rustc --test, que es lo que hace «cargo test» por dentro, y lo ejecuta;
  3. apunta qué pruebas pasan, cuáles no y por qué, y lo guarda en datos/pruebas/NOMBRE.json.

Uso:  python3 herramientas/probar.py [programas/NOMBRE.rs ...]
"""
import json
import pathlib
import re
import shutil
import subprocess
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from trazar import RAIZ, RUTA, ENTORNO, opciones, sin_pid   # noqa: E402


def version(ruta, base, cambia):
    codigo = base
    for de, a in cambia.items():
        if codigo.count(de) != 1:
            sys.exit(f"{ruta.name}: «{de}» tiene que estar una vez, y está {codigo.count(de)}")
        codigo = codigo.replace(de, a)
    if RUTA.exists():
        shutil.rmtree(RUTA)
    RUTA.mkdir(parents=True)
    (RUTA / "programa.rs").write_text(codigo, encoding="utf-8")
    r = subprocess.run(["rustc", "--edition", "2024", "--test", "programa.rs", "-o", "pruebas"], cwd=RUTA, capture_output=True, text=True, env=ENTORNO)
    if r.returncode or r.stderr:
        sys.exit(f"{ruta.name}: rustc dice\n{r.stderr}")
    r = subprocess.run(["./pruebas", "--test-threads=1", "--color=never"], cwd=RUTA, capture_output=True, text=True, env=dict(ENTORNO, RUST_BACKTRACE="0"))
    salida = re.sub(r"; finished in [\d.]+s", "", sin_pid(r.stdout)).strip("\n") + "\n"
    salida = re.sub(r"note: run with `RUST_BACKTRACE=1`.*\n", "", salida)
    salida = re.sub(r"\n{3,}", "\n\n", salida)
    lineas, antes = codigo.rstrip("\n").split("\n"), base.rstrip("\n").split("\n")
    t = {"codigo": codigo, "cambiadas": [n + 1 for n, l in enumerate(lineas) if l not in antes], "salida": salida, "pruebas": []}
    for nombre, como in re.findall(r"^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED)$", salida, re.M):
        fn = nombre.split("::")[-1]
        p = {"nombre": nombre, "linea": next(n + 1 for n, l in enumerate(lineas) if re.search(rf"\bfn {fn}\(", l)), "ok": como == "ok"}
        if not p["ok"]:
            m = re.search(rf"---- {re.escape(nombre)} stdout ----\n(.*?)(?=\n\n----|\n\n+failures:)", salida, re.S).group(1)
            if x := re.search(r"panicked at programa\.rs:(\d+):\d+:\n(.*)", m, re.S):
                p["en"] = int(x.group(1))
                iguales = re.search(r"left: (.*)\n right: (.*)", x.group(2))
                p.update({"sale": iguales.group(1), "toca": iguales.group(2)} if iguales else {"panico": x.group(2).strip()})
            else:
                p["sinpanico"] = True
        t["pruebas"].append(p)
    t["pruebas"].sort(key=lambda p: p["linea"])
    return t


def prueba(ruta):
    ruta = pathlib.Path(ruta)
    base = ruta.read_text(encoding="utf-8")
    t = {"versiones": [version(ruta, base, c) for c in opciones(ruta)["pruebas"]]}
    destino = RAIZ / "datos" / "pruebas" / (ruta.stem + ".json")
    destino.parent.mkdir(parents=True, exist_ok=True)
    destino.write_text(json.dumps(t, ensure_ascii=False, separators=(",", ":")) + "\n", encoding="utf-8")
    print("Pruebas:", ruta.stem)


if __name__ == "__main__":
    for r in sys.argv[1:] or sorted(str(p) for p in (RAIZ / "programas").glob("*.rs") if opciones(p).get("pruebas")):
        prueba(r)
