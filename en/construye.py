"""construye.py · monta el libro en inglés en en/_obra y, con --web, lo construye con MyST en /en.

    python3 en/construye.py                    capítulos, visualizadores, laboratorio y datos (sin web)
    python3 en/construye.py --web              además, la web en en/_obra/_build/html, lista para copiar a /en
    python3 en/construye.py --graba [14 15…]   vuelve a compilar, a ejecutar y a trazar con gdb los programas en inglés (los de los
                                               capítulos y los de comprobaciones/) y guarda lo que dicen: las trazas, el ensamblador y las
                                               pruebas, en en/datos; lo del laboratorio, en en/lab; y las comprobaciones, en en/checks
    python3 en/construye.py --comprobar        lo mismo, sin guardar nada: se para si algo no coincide con lo guardado

Los programas en inglés son los del español con otros nombres (codigo.py). Los graban las mismas herramientas (herramientas/*.py),
con el archivo program.rs en lugar de programa.rs. La carpeta es /tmp/mirar-y-ver-rs-en, una letra más larga, para que la ruta de
program-gdb mida lo mismo y las direcciones de la pila sean las del libro en español. Lo grabado se guarda en el repositorio: al
publicar no hace falta Rust. Para grabar hacen falta Rust 1.100.1 (con Clippy y rustfmt), Miri en nightly-2026-12-10, gdb, gcc, valgrind,
Python 3.13 y red, para que cargo traiga los crates de los capítulos 20 y 22 a 27.

Las medidas de tiempo (datos/medidas) no se repiten: son las del ordenador en el que se escribió el libro, con sus nombres en inglés.
"""
import json, os, re, shutil, subprocess, sys
from pathlib import Path

EN = Path(__file__).resolve().parent
sys.path.insert(0, str(EN))
import codigo  # noqa: E402

RAIZ, OBRA = EN.parent, EN / "_obra"
GRABA = OBRA / "graba"
WIDGETS = [f"widgets/{n}.mjs" for n in ("traza-rust", "ensamblador", "pruebas", "frontera", "medidas", "pedido", "laboratorio", "hilo", "rutas")]
TITULO_A_FONDO = 'content:"A fondo"', 'content:"In depth"'

# lo que cambia en cada herramienta: el nombre del programa, la carpeta y las palabras que quedan grabadas
PROGRAMA = (r"\bprograma\b(?=[.\\\"'-]| -)", "program")
CARPETA = (r"mirar-y-ver-rust(?=\")", "mirar-y-ver-rs-en")
CORPUS = (r"/tmp/corpus-lab", "/tmp/corpus-lab-en")
CAMBIOS = {
    "trazar.py": [PROGRAMA, CARPETA], "extraer.py": [], "coincide.py": [], "vigia.c": [], "ejemplos_lab.py": [], "corpus_lab.py": [CORPUS],
    "rastro_gdb.py": [PROGRAMA, (r'f"async de \{', 'f"async in {'), (r'f"closure de \{', 'f"closure in {'), (r'f"la closure de la línea \{', 'f"the closure on line {'),
                      (r'"emisor"', '"sender"'), (r'"receptor"', '"receiver"'), (r'"ha_pasado"', '"has_passed"')],
    "ensamblar.py": [PROGRAMA, (r'"call pánico"', '"call panic"')],
    "probar.py": [PROGRAMA],
    "comprobar.py": [(r"\./programa\b", "./program"), (r"\(señal", "(signal"), (r"\(código de salida", "(exit code"), (r"\(no compila\)", "(does not compile)")],
}
# comprobaciones/13-colecciones-a.rs → en/checks/13-collections-a.rs: el nombre del capítulo en inglés
CAPITULOS = {p.name[:2]: p.stem for p in (EN / "chapters").glob("[0-9]*.md")}
ARCHIVO = re.compile(r"\b(\d\d)-[a-z]+(?:-[a-z]+)*-([a-z]{1,2})(?=\.(?:py|c|rs|librs|saltos)\b)")
# las series de datos/medidas, en inglés
SERIES = {
    "Ordenador tranquilo": "Quiet computer", "Con cuatro programas más": "With four more programs",
    "Vec, en orden": "Vec, in order", "Lista enlazada": "Linked list", "Vec, a saltos": "Vec, jumping around",
    "En C (gcc -O2)": "In C (gcc -O2)", "Una copia por palabra": "One copy per word", "Sin copias": "No copies", "Sin copias, dos hilos": "No copies, two threads",
    "Python, con Counter": "Python, with Counter", "Rust, desde Python": "Rust, from Python",
    "Devuelve un número": "Returns a number", "Devuelve las diez primeras": "Returns the top ten", "Devuelve el dict entero": "Returns the whole dict",
    "Dos hilos, con el GIL": "Two threads, with the GIL", "Dos hilos, sin el GIL": "Two threads, without the GIL",
}
# archivos de la edición en inglés que no salen de traducir uno del español: el programa del libro de C, tal como está en su edición en inglés
PROPIOS = {"26-palabras-a.c": EN / "support" / "words.c"}


def corre(*a, **k):
    subprocess.run([str(x) for x in a], check=True, **k)


def traduce(archivos):
    corre(sys.executable, EN / "traduce.py", *[x for f in archivos for x in (RAIZ / f, EN / "textos" / f"{Path(f).name}.txt", OBRA / f)])


def en_ingles(nombre):
    """El nombre de un archivo de una comprobación: 13-colecciones-a.rs → 13-collections-a.rs."""
    m = re.match(r"(\d\d)-.*-([a-z]{1,2}\d*\..+)$", nombre)
    return f"{CAPITULOS[m.group(1)]}-{m.group(2)}"


def medidas():
    """datos/medidas con los nombres de las series en inglés: {nombre: texto}."""
    out = {}
    for p in sorted((RAIZ / "datos" / "medidas").glob("*.json")):
        d = json.loads(p.read_text(encoding="utf-8"))
        for s in d["series"]:
            s["nombre"] = SERIES[s["nombre"]]
        out[p.name] = json.dumps(d, ensure_ascii=False, separators=(",", ":")) + "\n"
    return out


def monta():
    """El libro en inglés en en/_obra: capítulos, estilo, visualizadores, laboratorio y datos."""
    shutil.copytree(EN / "chapters", OBRA / "chapters")
    for f in ("index.md", "myst.yml"):
        shutil.copy(EN / f, OBRA / f)
    shutil.copytree(EN / "datos", OBRA / "datos")
    (OBRA / "datos" / "medidas").mkdir()
    for n, t in medidas().items():
        (OBRA / "datos" / "medidas" / n).write_text(t, encoding="utf-8")
    shutil.copytree(EN / "lab", OBRA / "lab")
    shutil.copy(RAIZ / "lab" / "diagnosticos.mjs", OBRA / "lab")            # no lleva textos: lee los de rustc
    shutil.copytree(RAIZ / "estilo", OBRA / "estilo")
    css = OBRA / "estilo" / "ac-institut.css"
    texto = css.read_text(encoding="utf-8")
    if texto.count(TITULO_A_FONDO[0]) != 1:
        raise SystemExit("estilo/ac-institut.css: ya no está la cápsula «A fondo»")
    css.write_text(texto.replace(*TITULO_A_FONDO) + (EN / "estilo-en.css").read_text(encoding="utf-8"), encoding="utf-8")
    (OBRA / "node_modules").symlink_to(RAIZ / "node_modules")
    shutil.copy(RAIZ / "package.json", OBRA)
    traduce(WIDGETS)
    shutil.copy(OBRA / "widgets" / "traza-rust.mjs", OBRA / "lab")


def web():
    corre(RAIZ / "node_modules" / ".bin" / "myst", "build", "--html", cwd=OBRA, env={**os.environ, "BASE_URL": "/en"})
    html = OBRA / "_build" / "html"
    shutil.copytree(OBRA / "datos", html / "datos")
    # el laboratorio: su lector de errores, los ejemplos y el visualizador de los capítulos, en /en/lab/ (como el español, en /lab/)
    shutil.copytree(OBRA / "lab", html / "lab")
    # todo lo que piden los visualizadores y el laboratorio tiene que estar en la web
    pide = {(c.name, a) for c in (EN / "chapters").glob("*.md") for a in re.findall(r'"archivo":"([^"]+)"', c.read_text(encoding="utf-8"))}
    pide |= {("lab.md", f"datos/trazas/{x['id']}.json") for x in json.loads((EN / "lab" / "ejemplos.json").read_text(encoding="utf-8"))}
    # y lo que enlazan los capítulos en el repositorio
    rutas = {(c.name, a) for c in (EN / "chapters").glob("*.md")
             for a in re.findall(r"github\.com/achanesespigares/rust-acinstitut/(?:blob|tree)/main/([^)#]+)", c.read_text(encoding="utf-8"))}
    rotos = [f"{c}: {a}" for c, a in sorted(pide) if not (html / a).exists()] + [f"{c}: {a}" for c, a in sorted(rutas) if not (RAIZ / a).exists()]
    if rotos:
        raise SystemExit("archivos que no están: " + ", ".join(rotos))


def a_ingles(p):
    """Un archivo de comprobaciones/ o de apoyo/, traducido."""
    if p.name in PROPIOS:
        return PROPIOS[p.name].read_text(encoding="utf-8")
    t, cap = p.read_text(encoding="utf-8"), "20" if p.name == "cocina.rs" else codigo.ambito(p)
    t = codigo.ordenes(t, cap) if p.suffix == ".ordenes" else codigo.traduce(t, cap, py=p.suffix == ".py") if p.suffix in (".rs", ".librs", ".saltos", ".py", ".c") else t
    return ARCHIVO.sub(lambda m: f"{CAPITULOS[m.group(1)]}-{m.group(2)}", t)


def monta_graba(solo):
    """La misma estructura que el repositorio, con los programas en inglés, para que las herramientas la lean tal cual."""
    shutil.rmtree(GRABA, ignore_errors=True)
    for d in ("capitulos", "programas", "comprobaciones", "herramientas", "apoyo", "lab", "datos/trazas"):
        (GRABA / d).mkdir(parents=True)
    si = lambda n: not solo or n[:2] in solo  # noqa: E731
    for c in (EN / "chapters").glob("[0-9]*.md"):
        if si(c.name):
            shutil.copy(c, GRABA / "capitulos")
    for h, cambios in CAMBIOS.items():
        t = (RAIZ / "herramientas" / h).read_text(encoding="utf-8")
        for a, b in cambios:
            t, n = re.subn(a, b, t)
            if not n:
                raise SystemExit(f"herramientas/{h}: ya no está {a!r}")
        (GRABA / "herramientas" / h).write_text(t, encoding="utf-8")
    shutil.copy(RAIZ / "lab" / "diagnosticos.mjs", GRABA / "lab")
    (GRABA / "lab" / "prueba.mjs").write_text((RAIZ / "lab" / "prueba.mjs").read_text(encoding="utf-8").replace('"/tmp/corpus-lab"', '"/tmp/corpus-lab-en"'), encoding="utf-8")
    (GRABA / "textos").symlink_to(RAIZ / "textos")
    (GRABA / "apoyo" / "textos").symlink_to(RAIZ / "apoyo" / "textos")
    (GRABA / "apoyo" / "kitchen.rs").write_text(a_ingles(RAIZ / "apoyo" / "cocina.rs"), encoding="utf-8")
    for p in (RAIZ / "comprobaciones").iterdir():
        if si(p.name) and p.suffix != ".txt":
            (GRABA / "comprobaciones" / en_ingles(p.name)).write_text(a_ingles(p), encoding="utf-8")


def graba(solo):
    monta_graba(solo)
    corre(sys.executable, "herramientas/extraer.py", cwd=GRABA)
    pasos = ["trazar", "ensamblar", "probar", "comprobar"] + ([] if solo else ["ejemplos_lab", "corpus_lab"])
    for h in pasos:
        r = subprocess.run([sys.executable, f"herramientas/{h}.py"], cwd=GRABA, capture_output=True, text=True)
        if r.returncode:
            raise SystemExit(f"{h}.py: {r.stdout[-1500:]}\n{r.stderr[-3000:]}")
        print(f"{h}: {len(r.stdout.splitlines())}", flush=True)
    if not solo:
        # el lector de errores del laboratorio tiene que sacar del texto lo mismo que dicen los datos de rustc
        corre("node", "lab/prueba.mjs", cwd=GRABA)
    del_original()


def del_original():
    """Lo que no se puede grabar igual en cualquier ordenador."""


def grabado(solo):
    """Dónde se guarda cada cosa que se acaba de grabar: {archivo de en/: archivo recién hecho}."""
    out = {EN / "datos" / d / p.name: p for d in ("trazas", "ensamblador", "pruebas") for p in sorted((GRABA / "datos" / d).glob("*.json"))}
    out |= {EN / "checks" / p.name: p for p in sorted((GRABA / "comprobaciones").iterdir())}
    out |= {EN / "support" / "kitchen.rs": GRABA / "apoyo" / "kitchen.rs"}
    return out if solo else out | {EN / "lab" / f: GRABA / "lab" / f for f in ("ejemplos.json", "traduce.json", "conformidad.json")}


def coinciden(viejo, nuevo):
    """¿Dicen lo mismo, con las tolerancias de herramientas/coincide.py (tiempos y últimas cifras)?"""
    sys.path.insert(0, str(RAIZ / "herramientas"))
    import coincide as c
    a, b = viejo.read_bytes(), nuevo.read_bytes()
    if a == b:
        return True
    if viejo.suffix == ".json":
        return c.valores(json.loads(a), json.loads(b))
    return viejo.suffix == ".txt" and c.textos(*(c.sin_medidas(x.decode("utf-8")) for x in (a, b)))


if __name__ == "__main__":
    shutil.rmtree(OBRA, ignore_errors=True)
    OBRA.mkdir()
    if "--graba" in sys.argv or "--comprobar" in sys.argv:
        solo = [a for a in sys.argv[1:] if a[0] != "-"]
        graba(solo)
        nuevos = grabado(solo)
        cambian = [d for d, o in nuevos.items() if not d.exists() or not coinciden(d, o)]
        fijos = {EN / "datos" / "coleccion.json", *PROPIOS.values()}             # lo que no se graba
        sobran = [] if solo else [p for d in ("datos", "checks", "support", "lab") for p in (EN / d).rglob("*") if p.is_file() and p not in nuevos and p not in fijos]
        if "--graba" in sys.argv:
            for d in cambian:                                       # lo que no ha cambiado no se toca
                d.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy(nuevos[d], d)
            for p in sobran:
                p.unlink()
            print(f"{len(nuevos)} archivos grabados, {len(cambian)} nuevos o cambiados, {len(sobran)} quitados")
        elif cambian or sobran:
            raise SystemExit("no coincide con lo guardado: " + ", ".join(p.relative_to(EN).as_posix() for p in cambian + sobran))
        else:
            print(f"{len(nuevos)} archivos, iguales que los guardados")
        if solo:
            raise SystemExit
    if "--comprobar" not in sys.argv:
        monta()
    if "--web" in sys.argv:
        web()
