// prueba.mjs · comprueba el lector de errores del laboratorio con todos los programas del libro
//   python3 herramientas/corpus_lab.py && node lab/prueba.mjs [--ver NOMBRE]
// Para cada programa, lo que saca lab/diagnosticos.mjs del texto de Cargo (rustc y Clippy) tiene que ser
// lo mismo que dicen los datos JSON: los mismos errores y avisos, con las mismas marcas y etiquetas.
// Escribe lab/conformidad.json.
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { lee } from "./diagnosticos.mjs";

const RAIZ = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const CORPUS = "/tmp/corpus-lab";
const ver = process.argv.indexOf("--ver") > 0 ? process.argv[process.argv.indexOf("--ver") + 1] : null;

const marcaTxt = m => [m.linea, m.col, m.hasta, m.principal ? 1 : 0, m.etiqueta].join("·");
const piezaTxt = q => [q.nivel, /^E\d+$/.test(q.codigo || "") ? q.codigo : "", q.mensaje, q.marcas.map(marcaTxt).sort().join(" | ")].join(" ¦ ");
// de cada ayuda, su primera línea (las listas largas que siguen cambian de sangría)
const ayudasTxt = q => q.ayudas.map(a => a.nivel + ": " + a.texto.split("\n")[0]).sort().join(" | ");

const nombres = [...new Set(fs.readdirSync(CORPUS).filter(f => f.endsWith(".txt")).map(f => f.split(".")[0]))].sort();
const resultado = { total: 0, coincide: [], distintos: [], ayudasDistintas: [], piezas: 0 };
for (const nombre of nombres) {
  const codigo = fs.readFileSync(path.join(RAIZ, "programas", nombre + ".rs"), "utf8");
  let bien = true, ayudas = true;
  for (const herramienta of ["rustc", "clippy"]) {
    const texto = fs.readFileSync(path.join(CORPUS, `${nombre}.${herramienta}.txt`), "utf8");
    const esperado = JSON.parse(fs.readFileSync(path.join(CORPUS, `${nombre}.${herramienta}.json`), "utf8"));
    const leido = lee(texto, codigo);
    resultado.piezas += esperado.length;
    const a = esperado.map(piezaTxt).sort(), b = leido.map(piezaTxt).sort();
    if (a.join("\n") !== b.join("\n")) {
      bien = false;
      if (!ver || ver === nombre) {
        console.log("✗ " + nombre + " (" + herramienta + ")");
        a.filter(x => !b.includes(x)).forEach(x => console.log("   JSON:  " + x));
        b.filter(x => !a.includes(x)).forEach(x => console.log("   texto: " + x));
      }
    }
    const c = esperado.map(ayudasTxt).sort(), d = leido.map(ayudasTxt).sort();
    if (c.join("\n") !== d.join("\n")) {
      ayudas = false;
      if (ver === nombre) { console.log("  ayudas JSON:  " + c.join(" // ")); console.log("  ayudas texto: " + d.join(" // ")); }
    }
  }
  resultado.total++;
  (bien ? resultado.coincide : resultado.distintos).push(nombre);
  if (!ayudas) resultado.ayudasDistintas.push(nombre);
}
console.log(`Marcas iguales en ${resultado.coincide.length} de ${resultado.total} programas (${resultado.piezas} errores y avisos); ayudas distintas en ${resultado.ayudasDistintas.length}: ${resultado.ayudasDistintas.join(", ")}`);
fs.writeFileSync(path.join(RAIZ, "lab", "conformidad.json"), JSON.stringify({ total: resultado.total, piezas: resultado.piezas, coincide: resultado.coincide, distintos: resultado.distintos }, null, 1) + "\n");
process.exit(resultado.distintos.length ? 1 : 0);
