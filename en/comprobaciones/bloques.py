"""bloques.py · los programas y los visualizadores de los capítulos ingleses, contra los del español.

    python3 en/comprobaciones/bloques.py [NN…]

  · cada bloque de Rust inglés tiene que ser el español pasado por en/codigo.py: los mismos programas, con otros nombres;
  · cada visualizador tiene que llevar el mismo archivo y la misma configuración, salvo los textos;
  · en el texto, en las tablas y en las notas no puede quedar entre comillas de código un nombre del programa en español.
"""
import json
import re
import sys
from pathlib import Path

EN = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(EN))
import codigo  # noqa: E402

TEXTOS = {"etiqueta", "idea", "titulo", "notas", "nombre", "antes", "despues", "rotulo", "nota", "narr", "idaTxt", "vueltaTxt", "pyrotulo", "rsrotulo"}
# palabras de la tabla que también son inglesas, o que el libro deja como están
IGUALES = {"total", "x", "a", "b", "c", "p", "q", "h", "g", "sin", "no", "real", "me", "note", "once", "suite", "carta", "base", "Pin", "main", "textos"}
# en los capítulos 26 y 27 se habla de palabras del Quijote: van en español, con su significado al lado
ESPANOL = {"26-words.md": {"que", "de", "y", "la", "a", "en", "el", "no", "los", "se", "con", "por", "lo", "las", "le", "su", "don", "del", "me", "como", "mis",
                           "obligado", "caber", "año", "él", "Él", "señor", "quijote", "sancho", "dulcinea", "rocinante"}, "27-module.md": {"quijote"}}


def visualizadores(t):
    return [json.loads(m[1]) for m in re.finditer(r"```\{anywidget\} \.\./widgets/(?!rutas)[\w-]+\.mjs\n(.*?)\n\s*```", t, re.S)]


def textos(a, b, ruta, n, amb):
    """Las diferencias entre las dos configuraciones que no están en un campo de texto ni son un nombre traducido."""
    if isinstance(a, dict) and isinstance(b, dict):
        if ".cambia" in ruta or ruta.endswith(".notas"):                 # el código que cambia cada versión, y las notas de cada serie
            return [] if len(a) == len(b) and (ruta.endswith(".notas") or all((codigo.traduce(k, amb), codigo.traduce(v, amb)) in b.items() for k, v in a.items())) else [f"{ruta}: {a!r} · {b!r}"]
        if a.keys() != b.keys():
            return [f"{ruta}: claves {sorted(a.keys() ^ b.keys())}"]
        return [d for k in a for d in ([] if k in TEXTOS and isinstance(a[k], str) else textos(a[k], b[k], f"{ruta}.{k}", n, amb))]
    if isinstance(a, list) and isinstance(b, list) and len(a) == len(b):
        return [d for i, (x, y) in enumerate(zip(a, b)) for d in textos(x, y, f"{ruta}[{i}]", n, amb)]
    if a == b or ".notas" in ruta or isinstance(a, str) and b in (codigo.traduce(a, amb), codigo.traduce(a, n), codigo.traduce(a, n, py=True)):
        return []
    if re.search(r"\.(sale|entiende|boton)$", ruta) or ".rust[" in ruta or ".python[" in ruta:      # lo que se enseña de cada llamada (lo mira consola.py)
        return []
    return [f"{ruta}: {a!r} · {b!r}"]


def main(solo):
    fallos = n_c = n_v = 0
    for en in sorted((EN / "chapters").glob("[0-9]*.md")):
        n = en.name[:2]
        if solo and n not in solo:
            continue
        es = next((EN.parent / "capitulos").glob(f"{n}-*.md"))
        te, ti, mal = es.read_text(encoding="utf-8"), en.read_text(encoding="utf-8"), []
        be, bi = ([b for b in codigo.bloques(t, n) if b[0][3].strip() == "rust"] for t in (te, ti))
        if len(be) != len(bi):
            mal.append(f"{len(be)} bloques de Rust en español y {len(bi)} en inglés")
        for (m, amb), (k, _) in zip(be, bi):
            if codigo.traduce(m[4], amb) != k[4]:
                mal.append(f"el bloque que empieza por «{k[4].strip().splitlines()[0]}» no es el español traducido")
        ve, vi = visualizadores(te), visualizadores(ti)
        if len(ve) != len(vi):
            mal.append(f"{len(ve)} visualizadores en español y {len(vi)} en inglés")
        for a, b in zip(ve, vi):
            amb = f"{n}-" + re.search(r"-(\d+)\.json", a.get("archivo", "-0.json"))[1]
            if "traduce" in a.get("config", {}):                     # los mensajes de rustc, con los nombres traducidos, y su explicación
                x, y = a["config"].pop("traduce"), b["config"].pop("traduce", {})
                x = {re.sub(r"`[^`]*`", lambda m: codigo.traduce(m[0], amb), k) for k in x}
                mal += [f"{a['archivo']}: traduce: {k!r}" for k in x ^ set(y)]
            for h, k in zip(a.get("hilos", []), b.get("hilos", [])):  # las rutas de los libros que ya están en inglés
                h["ruta"], h["texto"] = k["ruta"], k["texto"]
            mal += [f"{a.get('archivo', 'sin archivo')}: {d}" for d in textos(a, b, "", n, amb)]
        # el código del texto: dentro de `…` y de <code>…</code>, sin los bloques
        tab = codigo.tabla(n)
        prosa = codigo.BLOQUE.sub(lambda m: m[4] if "anywidget" in m[3] else "", ti)
        dejadas = IGUALES | ESPANOL.get(en.name, set())
        ingles = {w for v in tab.values() for w in re.findall(r"\w+", v)}
        for c in re.findall(r"(?<!`)`([^`\n]+)`(?!`)", prosa) + re.findall(r"<code>(.*?)</code>", prosa):
            for w in re.findall(r"[^\W\d]\w*", re.sub(r'"[^"]*"', "", c)):
                if w in tab and tab[w] != w and w not in ingles and w not in dejadas:
                    mal.append(f"queda «{w}» ({tab[w]}) en `{c[:80]}`")
        n_c, n_v = n_c + len(bi), n_v + len(vi)
        for d in dict.fromkeys(mal):
            print(f"✗ {en.name}: {d}")
        fallos += len(mal)
    print(f"{n_c} bloques de Rust y {n_v} visualizadores, {fallos} problemas")
    return fallos


if __name__ == "__main__":
    sys.exit(1 if main(sys.argv[1:]) else 0)
