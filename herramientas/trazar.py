#!/usr/bin/env python3
"""trazar.py · compila cada programa del libro con rustc y lo traza con gdb, paso a paso.

Para cada programas/NN-nombre-k.rs:
  1. lo copia a una carpeta fija (RUTA) y lo compila como lo harías tú (ORDEN). Lo que diga el
     compilador se guarda tal cual y también en piezas (datos JSON de rustc: cada error con sus
     líneas, sus columnas y sus etiquetas). Si no compila, la traza se queda ahí.
  2. lo ejecuta en una pseudoterminal: lo que escribe y cómo termina.
  3. lo compila otra vez para gdb y lo traza con herramientas/rastro_gdb.py. Esta segunda
     compilación lleva la información de depuración (-g), no ahorra copias (-Zmir-opt-level=0: un
     movimiento se ve como lo que es, una copia de bytes) y avisa de cada bloque del montón (vigia.c).
  4. del MIR, la forma intermedia en la que el compilador razona sobre la propiedad, saca el tipo
     de cada variable y en qué línea se mueve cada valor, y adónde.

Las opciones -Z son de la versión nocturna; RUSTC_BOOTSTRAP=1 deja usarlas con la estable.

Uso:  python3 herramientas/trazar.py [programas/NOMBRE.rs ...]
"""
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys

RAIZ = pathlib.Path(__file__).resolve().parent.parent
RUTA = pathlib.Path("/tmp/mirar-y-ver-rust")
VERSION = "1.100.1"
MIRI = "nightly-2026-12-10"      # Miri (capítulo 21) solo viene con la nocturna
ORDEN = ["rustc", "--edition", "2024", "programa.rs"]
ENTORNO = {"PATH": os.environ["PATH"], "HOME": os.environ.get("HOME", "/root"), "RUSTUP_TOOLCHAIN": os.environ.get("RUST", VERSION), "LC_ALL": "C"}
if "RUSTUP_HOME" in os.environ:
    ENTORNO["RUSTUP_HOME"] = os.environ["RUSTUP_HOME"]
if "CARGO_HOME" in os.environ:
    ENTORNO["CARGO_HOME"] = os.environ["CARGO_HOME"]
# si hace falta un proxy para llegar a crates.io (capítulo 20)
ENTORNO.update({k: v for k, v in os.environ.items() if k.lower() in ("https_proxy", "http_proxy", "no_proxy", "cargo_http_cainfo", "ssl_cert_file")})


def rustc(*extra, nocturno=False):
    return subprocess.run(ORDEN + list(extra), cwd=RUTA, capture_output=True, text=True,
                          env=dict(ENTORNO, **({"RUSTC_BOOTSTRAP": "1"} if nocturno else {})))


def compila(fuente):
    """(¿compila?, lo que dice rustc, sus avisos y errores en piezas)"""
    if RUTA.exists():
        shutil.rmtree(RUTA)
    RUTA.mkdir(parents=True)
    shutil.copy(fuente, RUTA / "programa.rs")
    # «mod cocina;»: el programa usa un archivo de apoyo
    for m in re.findall(r"^mod (\w+);", pathlib.Path(fuente).read_text(encoding="utf-8"), re.M):
        shutil.copy(RAIZ / "apoyo" / f"{m}.rs", RUTA)
    # «"mancha.txt"»: un archivo de texto que el programa lee, de apoyo/textos/ o de textos/
    for nombre in set(re.findall(r'"([\w.-]+\.txt)"', pathlib.Path(fuente).read_text(encoding="utf-8"))):
        for carpeta in (RAIZ / "apoyo" / "textos", RAIZ / "textos"):
            if (carpeta / nombre).exists():
                shutil.copy(carpeta / nombre, RUTA)
                break
    r = rustc("--error-format=json")
    return (r.returncode == 0, *diagnosticos(r.stderr))


def diagnosticos(salida):
    """Lo que dice rustc (o Clippy): el texto y sus avisos y errores en piezas."""
    texto, piezas = "", []
    for linea in salida.splitlines():
        d = json.loads(linea)
        if d.get("$message_type") != "diagnostic":
            continue
        texto += d["rendered"]
        marcas = [{"linea": s["line_start"], "col": s["column_start"], "hasta": s["column_end"] if s["line_end"] == s["line_start"] else None,
                   "principal": s["is_primary"], "etiqueta": s["label"]} for s in d["spans"] if s["file_name"] == "programa.rs"]
        if d["level"] in ("error", "warning") and marcas:
            ayudas = [{"nivel": c["level"], "texto": c["message"]} for c in d["children"]]
            piezas.append({"nivel": d["level"], "codigo": (d.get("code") or {}).get("code"), "mensaje": d["message"], "marcas": marcas, "ayudas": ayudas})
    return texto, piezas


def sin_pid(t):
    """El aviso de un pánico lleva el número del hilo, distinto cada vez: «thread 'main' (850) panicked»."""
    return re.sub(r"(thread '[^']*') \(\d+\) (panicked|has overflowed)", r"\1 \2", t)


def ejecuta(entrada, programa="./programa"):
    import pty
    import signal
    maestro, esclavo = pty.openpty()
    with open(entrada or os.devnull, "rb") as e:
        p = subprocess.Popen([programa], cwd=RUTA, stdin=e, stdout=esclavo, stderr=esclavo, env={})
    os.close(esclavo)
    trozos = []
    while True:
        try:
            b = os.read(maestro, 4096)
        except OSError:
            break
        if not b:
            break
        trozos.append(b)
    os.close(maestro)
    rc = p.wait(timeout=20)
    out = {"salida": sin_pid(b"".join(trozos).decode("utf-8", "replace").replace("\r\n", "\n")), "codigo_salida": rc}
    if rc < 0:
        out.update(senal=signal.Signals(-rc).name, codigo_salida=None)
    return out


# ── el MIR: los tipos de las variables y los movimientos ────────────────────────────────────────────
def limpio(t):
    t = re.sub(r"\{closure@[^}]*\}", "closure", t)
    t = re.sub(r"\b(?:[A-Za-z_]\w*::)+(?=[A-Za-z_])", "", t)
    t = re.sub(r"<'\w+, ", "<", t)
    return re.sub(r"<'\w+>", "", re.sub(r"&'\w+ ", "&", t))


def partes(texto):
    """Los argumentos de una función, separados por las comas que no están dentro de nada."""
    out, nivel, trozo = [], 0, ""
    for c in texto:
        nivel += c in "(<[{"
        nivel -= c in ")>]}"
        if c == "," and nivel == 0:
            out.append(trozo)
            trozo = ""
        else:
            trozo += c
    return [p.strip() for p in out + [trozo] if p.strip()]


def del_mir():
    r = rustc("-Zmir-opt-level=0", "-Zunpretty=mir", "-Zmir-include-spans=on", nocturno=True)
    tipos, mueve, revive = {}, [], []
    fuente = (RUTA / "programa.rs").read_text(encoding="utf-8").split("\n")
    for cuerpo in re.split(r"\n(?=(?:fn|const|static|promoted) )", r.stdout):
        cab = re.match(r"fn .*?\((.*)\) -> .* \{", cuerpo)
        # lo que escribe #[derive] no es del programa
        deriva = re.match(r"fn <impl at programa\.rs:(\d+):", cuerpo)
        if not cab or deriva and fuente[int(deriva.group(1)) - 1].lstrip().startswith("#[derive"):
            continue
        local = {}
        for a in partes(cab.group(1)):
            n, _, t = a.partition(": ")
            local[n] = {"tipo": limpio(t)}
        for m in re.finditer(r"let (?:mut )?(_\d+): (.*?);\s*// in scope \d+ at programa\.rs:(\d+):", cuerpo):
            local[m.group(1)] = {"tipo": limpio(m.group(2)), "linea": int(m.group(3))}
        for m in re.finditer(r"debug (\w+) => (_\d+);\s*// in scope \d+ at programa\.rs:(\d+):", cuerpo):
            if m.group(2) in local:
                local[m.group(2)].update(nombre=m.group(1), linea=int(m.group(3)))
                tipos[f"{m.group(1)}:{m.group(3)}"] = local[m.group(2)]["tipo"]
        # «_2 = move _1;»: el valor de una variable con nombre se va a otra, o a un sitio de paso
        # que después recibe una función («consume(move _17)»)
        # «_3 = move (_1.0: String);»: lo mismo, con un campo de un struct, o con lo que lleva
        # dentro un enum: «_7 = move ((_1 as Tarjeta).0: String);»
        for m in re.finditer(r"(_\d+) = move (?:(_\d+)|\((?:\((_\d+) as \w+\)|(_\d+))\.(\d+): [^;\n]*\));\s*// scope \d+ at programa\.rs:(\d+):", cuerpo):
            origen = local.get(m.group(2) or m.group(3) or m.group(4), {})
            if "nombre" not in origen or origen["tipo"].startswith("&"):
                continue
            destino = local.get(m.group(1), {}).get("nombre")
            a = {"variable": destino} if destino else {"devuelve": True} if m.group(1) == "_0" else {}
            if not a:
                sin_unidad = cuerpo.replace("<()>", "<__>")      # «JoinHandle::<()>::join(move _4)»
                u = re.search(rf"= ([^=\n(]+?)\(([^;\n]*)move {m.group(1)}\b", sin_unidad)
                # «_3 = <Iter as Iterator>::map(move _4, …)»: el iterador nuevo lleva dentro el de antes
                # «_5 = Nodo { valor: _6, sig: move _7 }»: se guarda en un campo de otra variable
                campo = re.search(rf"\n\s+(_\d+) = [\w:<>&', ]+ \{{ [^;\n]*\bmove {m.group(1)}\b", cuerpo)
                campo = campo and local.get(campo.group(1), {}).get("nombre")
                cadena = u and re.match(r"<.* as Iterator>::(\w+)", u.group(1))
                nuevo = cadena and local.get(re.search(r"(_\d+) $", sin_unidad[:u.start()]).group(1), {})
                # «Vec::push(move _6, move _7)», con _6 = &mut _1: se guarda dentro de esa variable
                quien = u and re.match(r"(?:copy|move) (_\d+), ", u.group(2))
                quien = quien and re.search(rf"\n\s+{quien.group(1)} = &mut (_\d+);", cuerpo)
                quien = quien and local.get(quien.group(1), {}).get("nombre")
                if quien and re.search(r"::(push|push_back|push_front|insert)$", u.group(1)):
                    a = {"variable": quien, "dentro": True}
                elif cadena and "nombre" in nuevo and "closure" in nuevo["tipo"]:
                    a = {"variable": nuevo["nombre"], "dentro": True}
                elif cadena:
                    a = {"funcion": cadena.group(1)}
                elif u and u.group(1).endswith("IntoIterator>::into_iter"):
                    a = {"bucle": True}
                elif campo:
                    a = {"variable": campo, "dentro": True}
                elif u and re.match(r"(?:std::rc::)?(Box|Rc)::<.*>::new$", u.group(1)):
                    a = {"monton": True}
                elif u:
                    n = u.group(1)
                    if not n.startswith("<") and n.endswith(">"):       # «drop::<Rc<i32>>» → «drop»
                        n = re.sub(r"::<.*>$", "", n)
                    while re.search(r"::<[^<>]*>", n):           # «Pareja::<i32>::gira» → «Pareja::gira»
                        n = re.sub(r"::<[^<>]*>", "", n)
                    n = re.sub(r"^<(.+) as [^<>]+>::", r"\1::", n)      # «<Punto as Add>::add» → «Punto::add»
                    m2 = re.match(r"(.*::)?(\w+)$", n)
                    de_trait = u.group(1).startswith("<")
                    a = {"funcion": (limpio(m2.group(1)[:-2]) + "::" + m2.group(2)) if de_trait and m2 and m2.group(1) else limpio(n)}
            x = {"linea": int(m.group(6)), "nombre": origen["nombre"], "declarada": origen["linea"], "a": a}
            mueve.append(dict(x, campo=int(m.group(5))) if m.group(5) else x)
        # «_3 = {closure@programa.rs:3:18: 3:25} { nombre: move _1 };»: una closure se lleva la variable
        for m in re.finditer(r"(_\d+) = \{closure@[^}]*\} \{ ([^\n]*?) \};\s*// scope \d+ at programa\.rs:(\d+):", cuerpo):
            for n in re.findall(r"move (_\d+)", m.group(2)):
                origen = local.get(n, {})
                if "nombre" in origen and not origen["tipo"].startswith("&"):
                    destino = local.get(m.group(1), {}).get("nombre")
                    mueve.append({"linea": int(m.group(3)), "nombre": origen["nombre"], "declarada": origen["linea"],
                                  "a": {"variable": destino, "dentro": True} if destino else {"closure": True}})
        # «_1 = …;» en otra línea que la de su declaración: la variable recibe otro valor
        for m in re.finditer(r"\n\s+(_\d+) = [^\n]*?// scope \d+ at programa\.rs:(\d+):", cuerpo):
            x = local.get(m.group(1), {})
            if "nombre" in x and int(m.group(2)) > x["linea"]:
                revive.append({"linea": int(m.group(2)), "nombre": x["nombre"], "declarada": x["linea"]})

    def unicos(xs):
        return [x for i, x in enumerate(xs) if x not in xs[:i]]
    # «debug total => (*((*_1).0: &mut i32))»: lo que una closure tiene prestado para cambiarlo
    cambia = sorted(set(re.findall(r"debug (\w+) => \(\*\(+\*?_1\)?\.\d+: &mut ", r.stdout)))
    return {"cambia": cambia, "tipos": tipos, "mueve": unicos(mueve), "revive": unicos(revive)}


def para_gdb():
    azar = ["-DAZAR_FIJO"] if re.search(r"\bHash(Map|Set)\b", (RUTA / "programa.rs").read_text(encoding="utf-8")) else []
    subprocess.run(["cc", "-O1", "-c", *azar, str(RAIZ / "herramientas" / "vigia.c"), "-o", "vigia.o"], cwd=RUTA, check=True)
    envueltas = ",".join("--wrap=" + f for f in ("malloc", "calloc", "realloc", "free"))
    r = rustc("-g", "-C", "codegen-units=1", "-Zmir-opt-level=0", "-C", "link-arg=vigia.o", "-C", "link-arg=-Wl," + envueltas,
              "-o", "programa-gdb", nocturno=True)
    if r.returncode:
        sys.exit("No compila para gdb:\n" + r.stderr)


def con_miri():
    """Ejecuta con Miri, el intérprete que vigila cada acceso a la memoria, lo último que se ha compilado."""
    sitio = subprocess.run(["cargo", f"+{MIRI}", "miri", "setup", "--print-sysroot"], cwd=RUTA, capture_output=True, text=True, env=ENTORNO).stdout.strip()
    if not sitio:
        sys.exit(f"Falta Miri: rustup toolchain install {MIRI} --profile minimal -c miri -c rust-src")
    r = subprocess.run(["rustup", "run", MIRI, "miri", "--sysroot", sitio, "--edition", "2024", "--error-format=json", "programa.rs"],
                       cwd=RUTA, capture_output=True, text=True, env=ENTORNO)
    vistos = {}                    # alloc297 y <521> son números internos: se cuentan desde 1
    cuenta = lambda t: re.sub(r"alloc\d+|<\d+>", lambda m: vistos.setdefault(m.group(0), ("alloc" if m.group(0)[0] == "a" else "<") + str(1 + sum(v[0] == m.group(0)[0] for v in vistos.values())) + (">" if m.group(0)[0] == "<" else "")), t)
    marca = lambda s, etiqueta: {"linea": s["line_start"], "col": s["column_start"], "hasta": s["column_end"] if s["line_end"] == s["line_start"] else None, "etiqueta": re.sub(r" at (offsets |alloc\d+)\[.*?\]", "", etiqueta)}
    d = next((d for d in map(json.loads, filter(lambda l: l.startswith("{"), r.stderr.splitlines())) if d["level"] == "error" and d["spans"]), None)
    t = {"ok": d is None, "salida": r.stdout}
    if d is None and r.returncode:
        sys.exit(f"Miri ha fallado:\n{r.stderr}")
    if d:
        t["mensaje"] = cuenta(d["message"])
        t["texto"] = re.sub(r"\n\s*= help: .*|(?<=\n)\s*= note: stack backtrace:(.|\n)*", "", cuenta(d["rendered"])).rstrip("\n") + "\n"
        t["marcas"] = [marca(s, cuenta(c["message"]).rstrip(":")) for c in d["children"] for s in c["spans"] if s["file_name"] == "programa.rs"] + \
                      [dict(marca(s, cuenta(s["label"] or "")), principal=True) for s in d["spans"] if s["file_name"] == "programa.rs" and s["is_primary"]]
    return t


def con_clippy():
    """Lo que anota Clippy al margen de lo último que se ha compilado."""
    r = subprocess.run(["clippy-driver", "--edition", "2024", "--error-format=json", "programa.rs", "-o", "clippy"], cwd=RUTA, capture_output=True, text=True, env=ENTORNO)
    texto, piezas = diagnosticos(r.stderr)
    # el enlace a la explicación y la nota de qué regla es, fuera: son muy largos
    texto = re.sub(r"\n\s*= (help: for further information visit|note: `#\[(warn|deny)\().*", "", texto)
    texto = re.sub(r"\n\s*\|(?=\n(\n|$))", "", texto)
    texto = texto.rstrip("\n") + "\n"
    piezas.sort(key=lambda p: next((m["linea"], m["col"]) for m in p["marcas"] if m["principal"]))
    return {"mensajes": texto, "piezas": piezas}


def opciones(ruta):
    """Lo que extraer.py deja apuntado junto al programa: si es de ensamblador, o el orden de sus hilos."""
    o = pathlib.Path(ruta).with_suffix(".opciones")
    return json.loads(o.read_text(encoding="utf-8")) if o.exists() else {}


def traza(ruta):
    ruta = pathlib.Path(ruta)
    entrada = ruta.with_suffix(".entrada")
    entrada = entrada if entrada.exists() else None
    hilos = opciones(ruta).get("hilos", {})
    azar = hilos.get("azar") or opciones(ruta).get("azar")
    ok, mensajes, piezas = compila(ruta)
    t = {"codigo": ruta.read_text(encoding="utf-8"),
         "compilacion": {"orden": " ".join(ORDEN), "mensajes": mensajes, "piezas": piezas, "ok": ok}}
    if entrada:
        t["entrada"] = entrada.read_text(encoding="utf-8")
    if ok and opciones(ruta).get("clippy"):
        t["clippy"] = con_clippy()
    elif ok:
        t["ejecucion"] = ejecuta(entrada)
        mir = del_mir()
        para_gdb()
        (RUTA / "tipos.json").write_text(json.dumps(mir), encoding="utf-8")
        env = {"PATH": os.environ["PATH"], "RASTRO_FUENTE": str(RUTA / "programa.rs"), "RASTRO_TIPOS": str(RUTA / "tipos.json"),
               "RASTRO_SALIDA": str(RUTA / "salida.txt"), "RASTRO_JSON": str(RUTA / "traza.json")}
        if entrada:
            env["RASTRO_ENTRADA"] = str(entrada.resolve())
        if hilos.get("orden"):
            env["RASTRO_ORDEN"] = hilos["orden"]
        r = subprocess.run(["gdb", "-q", "-nx", "-batch", "-x", str(RAIZ / "herramientas" / "rastro_gdb.py"), "./programa-gdb"],
                           cwd=RUTA, capture_output=True, text=True, env=env, timeout=600)
        if not (RUTA / "traza.json").exists():
            sys.exit(f"{ruta.name}: gdb no ha escrito la traza\n{r.stdout[-3000:]}\n{r.stderr[-3000:]}")
        texto = (RUTA / "traza.json").read_text(encoding="utf-8")
        # los nombres que el archivo de apoyo pone a los tipos largos: «pub type Receta = …;»
        for m in re.findall(r"^mod (\w+);", t["codigo"], re.M):
            for corto, largo in re.findall(r"^pub type (\w+) = (.*);", (RAIZ / "apoyo" / f"{m}.rs").read_text(encoding="utf-8"), re.M):
                texto = texto.replace(largo, corto)
        dentro = json.loads(texto)
        for p in dentro["pasos"]:
            p["escribe"] = sin_pid(p["escribe"])
        t.update({k: dentro[k] for k in ("pasos", "fin", "cortado")})
        if opciones(ruta).get("miri"):
            t["miri"] = con_miri()
        if azar:                   # cada ejecución sale en un orden: vale la que ha trazado gdb
            t["ejecucion"] = {"salida": sin_pid(dentro["salida"]), "codigo_salida": dentro["codigo_salida"]}
        elif sin_pid(dentro["salida"]) != t["ejecucion"]["salida"] or dentro["codigo_salida"] != t["ejecucion"]["codigo_salida"]:
            sys.exit(f"{ruta.name}: dentro de gdb hace otra cosa:\n{dentro['salida']!r} {dentro['codigo_salida']}\n{t['ejecucion']}\n{r.stdout[-1500:]}\n{r.stderr[-1500:]}")
    destino = RAIZ / "datos" / "trazas" / (ruta.stem + ".json")
    destino.write_text(json.dumps(t, ensure_ascii=False, separators=(",", ":")) + "\n", encoding="utf-8")
    print("Traza:", ruta.stem, "" if ok else "(no compila)")
    return t


if __name__ == "__main__":
    for r in sys.argv[1:] or sorted(str(p) for p in (RAIZ / "programas").glob("*.rs") if not opciones(p).keys() & {"ensamblador", "pruebas"}):
        traza(r)
