#!/usr/bin/env python3
"""medir.py · mide de verdad, en este ordenador, los programas del capítulo 25.

Para cada apoyo/medidas/NOMBRE.json ({"programa": …, "pasadas": [{"serie"?, "ruido"}]}):
  1. compila apoyo/medidas/PROGRAMA con rustc -O, como el lector (o con gcc -O2, si es un .c;
     cada pasada puede llevar su propio "programa");
  2. lo ejecuta una vez por pasada. Con "ruido": n, mientras tanto hay n programas más trabajando
     (yes > /dev/null), para que se vea lo que les pasa a las medidas en un ordenador ocupado;
  3. el programa escribe una línea por medida, «serie<tab>nanosegundos», y todo se guarda en
     datos/medidas/NOMBRE.json, con el procesador y la versión de Rust.

A diferencia de las trazas, esto NO lo repite el CI: los tiempos cambian de un ordenador a otro, y de
un día a otro. Son las medidas de un día y una máquina, y así se dice en el capítulo.

Uso:  python3 herramientas/medir.py [apoyo/medidas/NOMBRE.json ...]
"""
import datetime
import json
import re
import pathlib
import shutil
import subprocess
import sys
import time

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from trazar import RAIZ, RUTA, ENTORNO   # noqa: E402


def procesador():
    for l in subprocess.run(["lscpu"], capture_output=True, text=True).stdout.splitlines():
        if l.startswith("Model name:"):
            return l.split(":", 1)[1].strip()
    return "?"


def mide(spec):
    spec = pathlib.Path(spec)
    d = json.loads(spec.read_text(encoding="utf-8"))
    if RUTA.exists():
        shutil.rmtree(RUTA)
    RUTA.mkdir(parents=True)
    # archivos que necesita, y órdenes que preparan el terreno (por ejemplo, compilar un módulo de PyO3)
    for destino, origen in d.get("archivos", {}).items():
        shutil.copy(RAIZ / origen, RUTA / destino)
    for orden in d.get("prepara", []):
        r = subprocess.run(["sh", "-c", orden], cwd=RUTA, capture_output=True, text=True, env=ENTORNO)
        if r.returncode:
            sys.exit(f"{spec.name}: «{orden}» dice\n{r.stdout}{r.stderr}")
    # cada pasada puede llevar su propio programa; uno en C se compila con gcc -O2, para comparar,
    # y uno en Python se ejecuta tal cual
    ejecutables = {}
    for prog in {p.get("programa", d["programa"]) for p in d["pasadas"]}:
        fuente = spec.parent / prog
        texto = fuente.read_text(encoding="utf-8")
        for nombre in set(re.findall(r'"([\w.-]+\.txt)"', texto)):     # los textos que lee
            for carpeta in (RAIZ / "apoyo" / "textos", RAIZ / "textos"):
                if (carpeta / nombre).exists():
                    shutil.copy(carpeta / nombre, RUTA)
                    break
        shutil.copy(fuente, RUTA / prog)
        if prog.endswith(".py"):
            ejecutables[prog] = ["python3", prog]
            continue
        salida = fuente.stem + ("-c" if prog.endswith(".c") else "-rs")
        orden = (["gcc", "-O2", prog, "-o", salida] if prog.endswith(".c")
                 else ["rustc", "--edition", "2024", "-O", prog, "-o", salida])
        r = subprocess.run(orden, cwd=RUTA, capture_output=True, text=True, env=ENTORNO)
        if r.returncode or r.stderr:
            sys.exit(f"{spec.name}: {orden[0]} dice\n{r.stderr}")
        ejecutables[prog] = ["./" + salida]
    series = {}
    for p in d["pasadas"]:
        ocupa = [subprocess.Popen(["yes"], stdout=subprocess.DEVNULL) for _ in range(p.get("ruido", 0))]
        time.sleep(0.3 if ocupa else 0)
        try:
            salida = subprocess.run(ejecutables[p.get("programa", d["programa"])], cwd=RUTA, capture_output=True, text=True, check=True).stdout
        finally:
            for o in ocupa:
                o.kill()
        for l in salida.splitlines():
            nombre, ns = l.split("\t")
            series.setdefault(p.get("serie", nombre), []).append(int(ns))
    version = subprocess.run(["rustc", "--version"], capture_output=True, text=True, env=ENTORNO).stdout.strip()
    t = {"procesador": procesador(), "rust": version, "fecha": datetime.date.today().isoformat(),
         "series": [{"nombre": n, "valores": v} for n, v in series.items()]}
    destino = RAIZ / "datos" / "medidas" / (spec.stem + ".json")
    destino.write_text(json.dumps(t, ensure_ascii=False, separators=(",", ":")) + "\n", encoding="utf-8")
    for s in t["series"]:
        v = sorted(s["valores"])
        print(f"{spec.stem} · {s['nombre']}: {len(v)} medidas, mínimo {v[0]}, mediana {v[len(v) // 2]}, media {sum(v) // len(v)}, máximo {v[-1]} ns")


if __name__ == "__main__":
    for s in sys.argv[1:] or sorted(str(p) for p in (RAIZ / "apoyo" / "medidas").glob("*.json")):
        mide(s)
