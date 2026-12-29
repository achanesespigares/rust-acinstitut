"""codigo.py · traduce los programas del libro (los de los capítulos, las comprobaciones y los de apoyo/) con nombres.txt.

Solo cambia los nombres, los textos entre comillas y los comentarios: ni una instrucción ni una línea. Así cada programa inglés
es el español con otros nombres, y se puede comprobar (en/comprobaciones/bloques.py).

    python3 en/codigo.py ARCHIVO [CAPITULO]     escribe la traducción de un .rs (o .c, .py) o de un .ordenes
    from codigo import traduce, ordenes         traduce(c, "07", avisa=lista)
"""
import re
import sys
from pathlib import Path

EN = Path(__file__).resolve().parent
TROZO = re.compile(r"(?P<com>//[^\n]*|/\*.*?\*/)|(?P<cruda>[bc]?r(?P<al>#*)\".*?\"(?P=al))|(?P<cad>[bcf]?\"(?:[^\"\\]|\\.)*\")"
                   r"|(?P<car>b?'(?:[^'\\\n]|\\(?:x[0-9a-fA-F]{2}|u\{[^}]*\}|.))')|(?P<vida>'[^\W\d]\w*)"
                   r"|(?P<num>\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d+)?\w*)|(?P<nom>(?:r#)?[^\W\d]\w*)|(?P<otro>.)", re.S)
# en Python, un comentario empieza por # y las comillas simples también son cadenas
TROZO_PY = re.compile(r"(?P<com>#[^\n]*)|(?P<cad>[bf]?\"\"\".*?\"\"\"|[bf]?\"(?:[^\"\\\n]|\\.)*\"|[bf]?'(?:[^'\\\n]|\\.)*')"
                      r"|(?P<num>\d[\w.]*)|(?P<nom>[^\W\d]\w*)|(?P<otro>.)", re.S)
HUECO = re.compile(r"\{([^\W\d]\w*)?((?::[^{}]*)?)\}")
F = EN / "comprobaciones" / "no-se-traducen.txt"
CONOCIDOS = {x for l in F.read_text(encoding="utf-8").splitlines() for x in ([l] if re.match(r"[bc]?\"|//", l) else l.split())} if F.exists() else set()


def lee():
    comunes, propios = {}, {}
    for n, l in enumerate((EN / "nombres.txt").read_text(encoding="utf-8").splitlines(), 1):
        if not l.strip() or l.startswith("# ") and (n < 9 or "⟹" not in l):      # «# …⟹# …» es un comentario de Python
            continue
        if l.count("⟹") != 1:
            raise SystemExit(f"nombres.txt:{n}: hace falta un «⟹» y solo uno")
        a, b = l.split("⟹")
        m = re.match(r"\[([\w-]+(?:,[\w-]+)*)\] (.*)", a, re.S)
        for c in m.group(1).split(",") if m else [None]:
            d = comunes if c is None else propios.setdefault(c, {})
            k = m.group(2) if m else a
            if k in d:
                raise SystemExit(f"nombres.txt:{n}: «{k}» está dos veces")
            d[k] = b
    return comunes, propios


COMUNES, PROPIOS = lee()


def tabla(capitulo):
    """capitulo: «08», «08-3» (el programa de una traza) o «08e» (una comprobación): lo de su capítulo y, encima, lo suyo."""
    c = capitulo or ""
    return {**COMUNES, **PROPIOS.get(c[:2], {}), **PROPIOS.get(c, {})}


def ambito(ruta):
    """El capítulo de un programa: 08-trozos-3 → 08-3; 08-trozos-e → 08e; cocina → 22."""
    r = Path(ruta)
    if m := re.match(r"(\d\d)-.*-([a-z]\d*)$", r.stem):
        return m.group(1) + m.group(2)
    m = re.match(r"(\d\d)-.*-(\d+)$", r.stem)
    return f"{m.group(1)}-{m.group(2)}" if m else r.stem[:2] if r.stem[:2].isdigit() else None


BLOQUE = re.compile(r"^( *)(`{3,})([^\n]*)\n(.*?)^\1\2 *$", re.S | re.M)


def bloques(texto, capitulo):
    """Todos los bloques de un capítulo, en orden: (match, ámbito). El ámbito es «14-4» si es el programa de la traza 14-traits-4
    (el que va justo antes de su visualizador), y «14» si no."""
    out, previo = [], None
    for m in BLOQUE.finditer(texto):
        out.append([m, capitulo])
        if m.group(3).strip() == "rust":
            previo = out[-1]
        elif "anywidget" in m.group(3) and previo and (a := re.search(r'"archivo":"[^"]*?-(\d+)\.json"', m.group(4))):
            previo[1], previo = f"{capitulo}-{a.group(1)}", None
    return [tuple(x) for x in out]


def huecos(s, tab):
    """Los nombres que van dentro de los huecos de un texto: {precio:.2} → {price:.2}, {:>ancho$} → {:>width$}."""
    def uno(m):
        dentro = re.sub(r"([^\W\d]\w*)(?=\$)", lambda x: tab.get(x.group(), x.group()), m.group(2))
        return "{" + tab.get(m.group(1), m.group(1) or "") + dentro + "}"
    return HUECO.sub(uno, s)


def traduce(t, capitulo=None, avisa=None, py=False):
    tab = tabla(capitulo)

    def cambia(m):
        s, g = m.group(), m.lastgroup
        g = "cad" if g in ("cruda", "al") or m.groupdict().get("cruda") else g
        if g in ("cad", "com", "car", "nom", "vida"):
            if s in tab:
                return tab[s]
            if g == "nom" and s[0] == "_" and s[1:] in tab:                  # _sobra: una variable que no se usa
                return "_" + tab[s[1:]]
            if g == "cad" and py and s.startswith('"""') and "fn " in s:       # un programa de Rust dentro de uno de Python
                return '"""' + traduce(s[3:-3], capitulo, avisa) + '"""'
            if g == "cad":
                nuevo = huecos(s, tab)
                if avisa is not None and s not in CONOCIDOS and re.search(r"[^\W\d_]{2,}|\b[yoe]\b|[^\x00-\x7f]", re.sub(r"^\w*#*\"|\{[^{}]*\}|\\u\{[^}]*\}|\\.", " ", s)):
                    avisa.append((g, s))
                return nuevo
            if avisa is not None and s not in CONOCIDOS and s.removeprefix("_") not in CONOCIDOS and (g != "car" or re.search(r"[^\x00-\x7f]", s)):
                avisa.append((g, s))
        return s
    return alinea(t, ordena(t, (TROZO_PY if py else TROZO).sub(cambia, t)))


USE = re.compile(r"^(\s*(?:pub )?use [\w:]+::\{)([\w, ]+)(\};.*)$")


def ordena(es, en):
    """use cocina::{minutos, pregunta}; está en orden alfabético, como lo deja rustfmt: con otros nombres, el orden es otro."""
    a, b = es.split("\n"), en.split("\n")
    for i, x in enumerate(a if len(a) == len(b) else []):
        if (m := USE.match(x)) and (n := USE.match(b[i])) and (l := m.group(2).split(", ")) == sorted(l):
            b[i] = n.group(1) + ", ".join(sorted(n.group(2).split(", "))) + n.group(3)
    return "\n".join(b)


def alinea(es, en):
    """Con otros nombres, las columnas se mueven: los comentarios que iban en columna vuelven a ir en columna."""
    a, b = es.split("\n"), en.split("\n")
    if len(a) != len(b):
        return en
    col = [m.start(1) if (m := re.match(r"[^\n]*?\S *  ((?://|# )[^\"]*)$", x)) else None for x in a]
    i = 0
    while i < len(a):
        j = i + 1
        while col[i] is not None and j < len(a) and col[j] == col[i]:
            j += 1
        if j - i > 1:
            corte = [max(b[x].rfind("  //"), b[x].rfind("  # ")) + 2 for x in range(i, j)]
            partes = [(b[x][:c].rstrip(), b[x][c:]) for x, c in zip(range(i, j), corte)]
            hueco = min(col[x] - len(a[x][:col[x]].rstrip()) for x in range(i, j))
            fin = max(len(p) for p, _ in partes) + hueco
            for x, (p, c) in zip(range(i, j), partes):
                b[x] = p.ljust(fin) + c
        i = j
    return "\n".join(b)


def ordenes(t, capitulo=None, avisa=None):
    """Las órdenes de la terminal de una comprobación (o un bloque de texto): las frases de la tabla que empiezan por «$» y,
    después, los textos entre comillas y los nombres."""
    tab = tabla(capitulo)
    marcas = []
    frases = {k[1:]: v for k, v in tab.items() if k.startswith("$")}
    for k, v in tab.items():                                        # "mar" y, dentro de otras comillas, \"mar\"
        if k.startswith('"'):
            frases |= {k: v} if "\\" in k else {k: v, k.replace('"', '\\"'): v.replace('"', '\\"')}
        elif k.startswith("//"):
            frases[k] = v
    for k in sorted(frases, key=len, reverse=True):
        if k in t:
            marcas.append(frases[k])
            t = t.replace(k, f"\x00{len(marcas) - 1}\x01")

    def cambia(m):
        s = m.group()
        if s[0] in "\\\x00" or s not in tab:
            if avisa is not None and s[0] not in "\\\x00" and s not in CONOCIDOS:
                avisa.append(("orden", s))
            return s
        return tab[s]
    t = re.sub(r"\\+[ntr\"0]|\x00\d+\x01|[^\W\d]\w*", cambia, t)
    while "\x00" in t:
        t = re.sub(r"\x00(\d+)\x01", lambda m: marcas[int(m.group(1))], t)
    return t


if __name__ == "__main__":
    f, avisos = Path(sys.argv[1]), []
    cap = sys.argv[2] if len(sys.argv) > 2 else ambito(f)
    t = f.read_text(encoding="utf-8")
    sys.stdout.write(ordenes(t, cap, avisos) if f.suffix == ".ordenes" else traduce(t, cap, avisos, f.suffix == ".py"))
    for a in dict.fromkeys(avisos):
        print("·", *a, file=sys.stderr)
