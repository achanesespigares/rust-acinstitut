"""Corpus del laboratorio: cada programa del libro, compilado como lo compila el Rust Playground
(un proyecto de Cargo que se llama «playground», edición 2024, modo debug), con la salida de texto que
devuelve el Playground y, aparte, los mismos diagnósticos en JSON. lab/prueba.mjs comprueba que el
lector de errores del laboratorio (lab/diagnosticos.mjs) saca del texto lo mismo que dice el JSON.

  python3 herramientas/corpus_lab.py [filtro]   →  /tmp/corpus-lab/NOMBRE.{rustc,clippy}.{txt,json}
"""
import json, os, pathlib, re, shutil, subprocess, sys

RAIZ = pathlib.Path(__file__).resolve().parent.parent
SALE = pathlib.Path("/tmp/corpus-lab")
PROY = pathlib.Path("/tmp/corpus-lab-proyecto/playground")
ENTORNO = dict(os.environ, RUSTUP_TOOLCHAIN="1.100.1", CARGO_TERM_COLOR="never")


def cargo(*orden):
    return subprocess.run(["cargo", *orden], cwd=PROY, capture_output=True, text=True, env=ENTORNO)


def piezas_json(salida):
    out = []
    for linea in salida.splitlines():
        d = json.loads(linea)
        if d.get("reason") != "compiler-message":
            continue
        m = d["message"]
        marcas = [{"linea": s["line_start"], "col": s["column_start"], "hasta": s["column_end"] if s["line_end"] == s["line_start"] else None,
                   "principal": s["is_primary"], "etiqueta": s["label"]} for s in m["spans"] if s["file_name"] == "src/main.rs"]
        if m["level"] in ("error", "warning") and marcas:
            out.append({"nivel": m["level"], "codigo": (m.get("code") or {}).get("code"), "mensaje": m["message"], "marcas": marcas,
                        "ayudas": [{"nivel": c["level"], "texto": c["message"]} for c in m["children"]]})
    return out


def main():
    filtro = sys.argv[1] if len(sys.argv) > 1 else ""
    shutil.rmtree(SALE, ignore_errors=True); SALE.mkdir(parents=True)
    if not PROY.exists():
        PROY.parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(["cargo", "new", "-q", "--vcs", "none", "playground"], cwd=PROY.parent, env=ENTORNO, check=True)
    for rs in sorted((RAIZ / "programas").glob("*.rs")):
        if filtro not in rs.stem:
            continue
        codigo = rs.read_text(encoding="utf-8")
        if not re.search(r"^\s*(async )?fn main\b", codigo, re.M):
            continue
        for viejo in (PROY / "src").glob("*.rs"):
            viejo.unlink()
        (PROY / "src" / "main.rs").write_text(codigo, encoding="utf-8")
        for m in re.findall(r"^mod (\w+);", codigo, re.M):
            shutil.copy(RAIZ / "apoyo" / f"{m}.rs", PROY / "src")
        for herramienta, orden in (("rustc", "build"), ("clippy", "clippy")):
            # una sola compilación: el JSON de cada mensaje lleva también su texto («rendered»),
            # el mismo que Cargo escribe en la terminal y que devuelve el Playground
            salida = cargo(orden, "--message-format=json").stdout
            texto = "".join(d["message"]["rendered"] for d in map(json.loads, salida.splitlines()) if d.get("reason") == "compiler-message")
            (SALE / f"{rs.stem}.{herramienta}.txt").write_text(texto, encoding="utf-8")
            (SALE / f"{rs.stem}.{herramienta}.json").write_text(json.dumps(piezas_json(salida), ensure_ascii=False), encoding="utf-8")
        print(rs.stem, flush=True)


if __name__ == "__main__":
    main()
