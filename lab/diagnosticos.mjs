// diagnosticos.mjs · el lector de errores del laboratorio (AC Institut)
// El Rust Playground devuelve lo que escribe rustc (o Clippy, o Miri) como texto, el mismo que verías
// en tu terminal. Los visualizadores del libro dibujan los errores a partir de los datos JSON de rustc:
// cada error con sus marcas (línea, columnas, etiqueta). Este lector saca esas mismas marcas del texto.
// Se comprueba con todos los programas del libro (lab/prueba.mjs, contra --message-format=json).

const CABECERA = /^(error|warning)(?:\[([A-Za-z0-9_:]+)\])?: (.*)$/;
const HIJO = /^(note|help|warning)(?:\[[^\]]*\])?: (.*)$/;
const HIJO_EN_LINEA = /^ *= (note|help|warning)(?:\[[^\]]*\])?: (.*)$/;
const LUGAR = /^ *(-->|:::) (.+?):(\d+):(\d+)$/;
const FRAGMENTO = /^ *(\d*) *\|(?: (.*))?$/;

// Lo que dice el compilador sobre el archivo «archivo»: el texto, sin las líneas de Cargo, y sus piezas
// (el formato de herramientas/trazar.py: nivel, código, mensaje, marcas y ayudas).
// «codigo» es el programa: hace falta para saber dónde empieza el código en cada línea del dibujo.
// Con «hijos» (Miri), las notas y ayudas que señalan el programa («alloc1 was allocated here») también
// son marcas: la nota es su etiqueta.
export function lee(salida, codigo, { archivo = "src/main.rs", hijos = false } = {}) {
  const fuente = codigo.replace(/\t/g, "    ").split("\n");
  const piezas = [];
  let p = null;          // la pieza que se está leyendo
  let principal = false; // ¿estamos en el dibujo del propio error (no en el de una ayuda o una nota)?
  let enArchivo = false; // ¿el dibujo es del programa (o de otro archivo, de la biblioteca)?
  let margen = 0, linea = 0, pendientes = [], abiertas = [], ultimaAyuda = null, enHijo = false, hijo = null;

  const cierra = () => {
    if (p && p.marcas.length) piezas.push(p);
    p = null; principal = false;
  };
  // el margen de las líneas de código: lo que hay delante del código de verdad (lo dibuja rustc
  // cuando una marca abarca varias líneas)
  const margenDe = (n, texto) => {
    const original = (fuente[n - 1] || "").replace(/\s+$/, "");
    if (!original) return margen;
    const i = texto.replace(/\s+$/, "").lastIndexOf(original);
    return i >= 0 && i + original.length === texto.replace(/\s+$/, "").length ? i : margen;
  };
  const marca = (l, col, hasta, pral, etiqueta) => {
    const m = { linea: l, col, hasta, principal: pral, etiqueta: etiqueta === undefined ? null : etiqueta };
    if (m.etiqueta && /^help: /.test(m.etiqueta)) {
      if (!m.principal) p.marcas.splice(p.marcas.indexOf(m), 1);
      // una ayuda que rustc escribe junto a la marca: en los datos es una ayuda, no una etiqueta
      p.ayudas.push({ nivel: "help", texto: m.etiqueta.slice(6).replace(/: `[^`]*`$/, "") });
      m.etiqueta = null;
    }
    p.marcas.push(m);
    return m;
  };
  const etiqueta = (m, t) => {
    if (/^help: /.test(t)) {
      p.ayudas.push({ nivel: "help", texto: t.slice(6).replace(/: `[^`]*`$/, "") });
      // una marca secundaria que solo lleva una ayuda es una sugerencia: no es una marca del error
      if (!m.principal && m.etiqueta === null && p.marcas.includes(m)) p.marcas.splice(p.marcas.indexOf(m), 1);
      return;
    }
    if (m.etiqueta === null) m.etiqueta = t;
    else marca(m.linea, m.col, m.hasta, m.principal, t);     // dos etiquetas sobre el mismo trozo
  };

  for (const crudo of salida.replace(/\r/g, "").split("\n")) {
    let r;
    if ((r = CABECERA.exec(crudo))) {
      cierra();
      hijo = null;
      p = { nivel: r[1], codigo: r[2] && /^E\d+$/.test(r[2]) ? r[2] : r[2] || null, mensaje: r[3], marcas: [], ayudas: [] };
      principal = true; enArchivo = false; margen = 0; linea = 0; pendientes = []; abiertas = []; ultimaAyuda = null; enHijo = false;
      continue;
    }
    if (!p) continue;
    if ((r = HIJO.exec(crudo))) {
      principal = false; enHijo = true;
      hijo = hijos ? r[2].replace(/:$/, "") : null;
      if (hijo) { principal = true; enArchivo = false; linea = 0; pendientes = []; }
      ultimaAyuda = { nivel: r[1], texto: r[2] };
      p.ayudas.push(ultimaAyuda);
      continue;
    }
    if ((r = HIJO_EN_LINEA.exec(crudo))) {
      // «= note: …» debajo de una nota es de la nota, no del error
      if (enHijo) { ultimaAyuda = null; continue; }
      ultimaAyuda = { nivel: r[1], texto: r[2] };
      p.ayudas.push(ultimaAyuda);
      principal = false;
      continue;
    }
    if (/^For more information|^\s*(Compiling|Finished|Running|Checking) /.test(crudo)) { cierra(); continue; }
    if ((r = LUGAR.exec(crudo))) { enArchivo = r[2] === archivo; margen = 0; continue; }
    if ((r = FRAGMENTO.exec(crudo))) {
      ultimaAyuda = null;
      if (!principal || !enArchivo) continue;
      const texto = r[2] || "";
      if (r[1]) {                                      // una línea del programa
        linea = Number(r[1]);
        margen = margenDe(linea, texto);
        pendientes = [];
        continue;
      }
      if (!linea) continue;
      // una línea de marcas, debajo de la línea «linea» del programa
      const enEsta = [];
      let i = 0, letrero = null, desde = -1;
      while (i < texto.length) {
        const c = texto[i];
        if (c === " ") { i++; continue; }
        if (c === "|" && texto[i + 1] === "_") {
          // el final de una marca de varias líneas: |_____^ etiqueta
          const a = abiertas.find(x => x.barra === i);
          let j = i + 1; while (texto[j] === "_") j++;
          if (a && (texto[j] === "^" || texto[j] === "-")) {
            a.m = marca(a.linea, a.col, null, texto[j] === "^");
            abiertas = abiertas.filter(x => x !== a);
            enEsta.push(a.m);
            i = j + 1;
            continue;
          }
          i = j; continue;
        }
        if (c === "_") {
          // el principio de una marca de varias líneas: _____^, _____| (sube a una marca de arriba) o
          // _____etiqueta (llega a una marca de arriba y le pone su etiqueta). Las rayas pueden cruzar las
          // barras de otras marcas: __|__
          let j = i; while (texto[j] === "_" || (texto[j] === "|" && texto[j + 1] === "_")) j++;
          if (texto[j] === "^" || texto[j] === "-") {
            abiertas.push({ barra: i - 1, linea, col: j - margen + 1 });
            i = j + 1; continue;
          }
          const k = pendientes.findIndex(x => x.i === j);
          if (k >= 0) {
            const x = pendientes[k];
            const siguiente = pendientes.find(y => y.i === j + 1 && y.c === "-");
            if (x.ancho === 1 && x.c === "^" && siguiente) {
              // ^------ : la marca de una línea empieza donde empieza la de varias
              siguiente.m.col--; siguiente.i = j;
              pendientes.splice(k, 1);
            } else if (x.ancho === 1) pendientes.splice(k, 1);
            if (x.ancho === 1) {
              p.marcas.splice(p.marcas.indexOf(x.m), 1);
              abiertas.push({ barra: i - 1, linea: x.m.linea, col: x.m.col });
            }
          }
          i = texto[j] === "|" ? j + 1 : j; continue;
        }
        if (c === "^" || c === "-") {
          let j = i; while (texto[j] === c) j++;
          const col = i - margen + 1;
          // una marca de ancho cero (detrás del final de la línea) se dibuja con un solo ^
          const vacia = j - i === 1 && col > (fuente[linea - 1] || "").replace(/\s+$/, "").length;
          const m = marca(linea, col, vacia ? col : j - margen + 1, !hijo && c === "^", hijo || undefined);
          enEsta.push(m);
          pendientes.push({ i, m, ancho: j - i, c });
          i = j; continue;
        }
        if (c === "|") { i++; continue; }
        letrero = texto.slice(i); desde = i;
        break;
      }
      if (letrero !== null && !hijo) {
        if (enEsta.length) etiqueta(enEsta[enEsta.length - 1], letrero);
        else {
          let x = pendientes.find(y => y.i === desde);
          if (!x) x = pendientes.filter(y => y.i <= desde).pop();
          if (x) etiqueta(x.m, letrero);
        }
      }
      continue;
    }
    // la continuación de una nota larga (= note: … y debajo, sangrado)
    if (ultimaAyuda && /^ {2,}\S/.test(crudo)) { ultimaAyuda.texto += "\n" + crudo.trim(); continue; }
  }
  cierra();
  return piezas;
}

// el texto sin las líneas de Cargo (Compiling, Finished, Running): lo que se enseña en el terminal
export function sinCargo(salida) {
  return salida.replace(/\r/g, "").split("\n").filter(l => !/^\s*(Compiling|Finished|Running|Checking|Blocking|Downloaded|Downloading|Updating|Locking|Adding) /.test(l)).join("\n");
}

// si el programa ha entrado en pánico: en qué línea y qué dice
export function panico(salida, archivo = "src/main.rs") {
  const r = new RegExp("thread '([^']*)' (?:\\(\\d+\\) )?panicked at " + archivo.replace(/[.]/g, "\\.") + ":(\\d+):(\\d+):\\n([^\\n]*)").exec(salida.replace(/\r/g, ""));
  return r ? { hilo: r[1], linea: Number(r[2]), col: Number(r[3]), mensaje: r[4] } : null;
}
