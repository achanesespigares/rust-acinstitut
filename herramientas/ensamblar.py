#!/usr/bin/env python3
"""ensamblar.py · el código máquina que hace rustc con algunas funciones del libro.

Para cada programas/NOMBRE.rs que lleva al lado un NOMBRE.opciones con "ensamblador" (lo escribe
extraer.py a partir del visualizador widgets/ensamblador.mjs):
  1. compila el archivo como biblioteca, sin optimizar («0») y con -O («O»), y le pide a rustc el
     ensamblador (--emit asm, con la sintaxis de Intel);
  2. se queda con las funciones que se comparan. Para encontrarlas por su nombre se compila una copia
     en la que llevan delante #[unsafe(no_mangle)]: no cambia sus instrucciones;
  3. limpia cada instrucción (los saltos, al número de la instrucción a la que van; las llamadas, al
     nombre corto de la función; las de los pánicos, a «pánico») y lo guarda en datos/ensamblador/NOMBRE.json.

Uso:  python3 herramientas/ensamblar.py [programas/NOMBRE.rs ...]
"""
import json
import pathlib
import re
import shutil
import subprocess
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from trazar import RAIZ, RUTA, ENTORNO   # noqa: E402

ORDEN = ["rustc", "--edition", "2024", "--crate-type", "lib", "--emit", "asm", "-C", "codegen-units=1",
         "-C", "llvm-args=--x86-asm-syntax=intel", "programa.rs", "-o", "programa.s"]
TAMANO = re.compile(r"\b(?:byte|word|dword|qword|xmmword) ptr ")


def opciones(ruta):
    o = pathlib.Path(ruta).with_suffix(".opciones")
    return json.loads(o.read_text(encoding="utf-8")).get("ensamblador") if o.exists() else None


def corto(simbolo):
    """_RNvCs…_8programa5doble → doble (el último nombre de un símbolo de Rust)."""
    s, i, nombres = simbolo.split("@")[0], 0, []
    while m := re.compile(r"(\d+)_?").search(s, i):
        n = int(m.group(1))
        trozo = s[m.end():m.end() + n]
        if n and len(trozo) == n and re.fullmatch(r"[A-Za-z_]\w*", trozo):
            nombres.append(trozo)
            i = m.end() + n
        else:
            i = m.start() + 1
    return nombres[-1] if nombres else s


def limpia(texto):
    t = re.sub(r"\s+", " ", TAMANO.sub("", texto)).strip()
    t = re.sub(r"\[rip \+ (_R\w+)@GOTPCREL\]", lambda m: corto(m.group(1)), t)
    t = re.sub(r"\[rip \+ \.L[\w.]+\]", "[…]", t)
    t = re.sub(r"\b_R\w+", lambda m: corto(m.group(0)), t)
    return re.sub(r"\bcall panic_\w+", "call pánico", t)


def funciones(asm):
    """{nombre: [instrucciones]} y {alias: nombre} del archivo de ensamblador."""
    fs, alias, actual, sitio = {}, {}, None, {}
    for l in asm.splitlines():
        if m := re.match(r"^([A-Za-z_]\w*):", l):
            actual, sitio = fs.setdefault(m.group(1), {"ins": [], "sitio": {}}), None
        elif m := re.match(r"^([A-Za-z_]\w*) = (\w+)$", l) or re.match(r"^\s+\.set ([A-Za-z_]\w*), (\w+)$", l):
            alias[m.group(1)] = m.group(2)
        elif l.startswith(".Lfunc_end"):
            actual = None
        elif actual is not None and (m := re.match(r"^(\.L\w+):", l)):
            actual["sitio"][m.group(1)] = len(actual["ins"]) + 1
        elif actual is not None and re.match(r"^\s+[a-z]", l):
            actual["ins"].append(l.split("#")[0].strip())
    out = {}
    for nombre, f in fs.items():
        lista = []
        for texto in f["ins"]:
            m = re.match(r"^(j\w+)\s+(\.L\w+)$", texto)
            lista.append({"t": m.group(1), "a": f["sitio"][m.group(2)]} if m else {"t": limpia(texto)})
        out[nombre] = lista
    return out, alias


def ensambla(ruta):
    ruta = pathlib.Path(ruta)
    pedidas = opciones(ruta)
    codigo = ruta.read_text(encoding="utf-8")
    copia = codigo
    for nombre in sorted({n for n, _ in pedidas}):
        copia, veces = re.subn(rf"^(?=pub (?:unsafe )?fn {nombre}\b)", "#[unsafe(no_mangle)]\n", copia, flags=re.M)
        if veces != 1:
            sys.exit(f"{ruta.name}: no está la función «pub fn {nombre}»")
    t = {"codigo": codigo, "funciones": {}}
    for nivel in sorted({n for _, n in pedidas}):
        if RUTA.exists():
            shutil.rmtree(RUTA)
        RUTA.mkdir(parents=True)
        (RUTA / "programa.rs").write_text(copia, encoding="utf-8")
        r = subprocess.run(ORDEN + (["-O"] if nivel == "O" else []), cwd=RUTA, capture_output=True, text=True, env=ENTORNO)
        if r.returncode != 0 or r.stderr:
            sys.exit(f"{ruta.name}: rustc dice\n{r.stderr}")
        fs, alias = funciones((RUTA / "programa.s").read_text(encoding="utf-8"))
        for nombre, n in pedidas:
            if n == nivel:
                d = {"ins": fs[alias.get(nombre, nombre)]}
                if nombre in alias:
                    d["es"] = alias[nombre]      # rustc las ha fundido: hay una sola
                t["funciones"][f"{nombre}/{nivel}"] = d
    destino = RAIZ / "datos" / "ensamblador" / (ruta.stem + ".json")
    destino.parent.mkdir(parents=True, exist_ok=True)
    destino.write_text(json.dumps(t, ensure_ascii=False, separators=(",", ":")) + "\n", encoding="utf-8")
    print("Ensamblador:", ruta.stem)


if __name__ == "__main__":
    for r in sys.argv[1:] or sorted(str(p) for p in (RAIZ / "programas").glob("*.rs") if opciones(p)):
        ensambla(r)
