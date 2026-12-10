"""Los ejemplos del laboratorio y sus traducciones.

  python3 herramientas/ejemplos_lab.py   →  lab/ejemplos.json y lab/traduce.json

Los ejemplos son los programas de los capítulos (sus trazas, en datos/trazas/) que se pueden ejecutar
tal cual en el Rust Playground: un solo archivo, sin leer de la entrada ni de un archivo de texto.
Las traducciones son las de cada capítulo («traduce» en la configuración de sus visualizadores),
juntas: el laboratorio las usa además de las del visualizador."""
import json, pathlib, re

RAIZ = pathlib.Path(__file__).resolve().parent.parent

titulos = {}
for md in sorted((RAIZ / "capitulos").glob("[0-9][0-9]-*.md")):
    t = re.search(r'^title:\s*"?(.*?)"?\s*$', md.read_text(encoding="utf-8"), re.M)
    titulos[md.name[:2]] = re.sub(r"`", "", t.group(1)) if t else md.stem

ejemplos, fuera = [], 0
for f in sorted((RAIZ / "datos" / "trazas").glob("*.json")):
    d = json.loads(f.read_text(encoding="utf-8"))
    codigo = d["codigo"]
    if re.search(r"^mod \w+;|\"[\w.-]+\.txt\"|stdin\(\)|read_line", codigo, re.M):
        fuera += 1
        continue
    opciones = RAIZ / "programas" / (f.stem + ".opciones")
    o = json.loads(opciones.read_text(encoding="utf-8")) if opciones.exists() else {}
    ejemplos.append({"id": f.stem, "capitulo": int(f.stem[:2]), "titulo": titulos.get(f.stem[:2], ""), "n": int(f.stem.rsplit("-", 1)[1]),
                     "compila": d["compilacion"]["ok"], "miri": bool(o.get("miri")), "clippy": bool(o.get("clippy"))})
ejemplos.sort(key=lambda e: (e["capitulo"], e["n"]))
(RAIZ / "lab" / "ejemplos.json").write_text(json.dumps(ejemplos, ensure_ascii=False, indent=0) + "\n", encoding="utf-8")

traduce = {}
for md in sorted((RAIZ / "capitulos").glob("*.md")):
    for bloque in re.findall(r"```\{anywidget\}[^\n]*\n(.*?)\n```", md.read_text(encoding="utf-8"), re.S):
        try:
            c = json.loads(bloque).get("config", {})
        except json.JSONDecodeError:
            continue
        traduce.update(c.get("traduce") or {})
(RAIZ / "lab" / "traduce.json").write_text(json.dumps(traduce, ensure_ascii=False, indent=0, sort_keys=True) + "\n", encoding="utf-8")
print(f"{len(ejemplos)} ejemplos ({fuera} fuera: módulos aparte, archivos o entrada), {len(traduce)} traducciones")
