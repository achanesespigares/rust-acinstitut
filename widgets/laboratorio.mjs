// laboratorio.mjs · el laboratorio del libro (AC Institut · anywidget)
// Un editor de Rust que manda el programa al Rust Playground (play.rust-lang.org), el compilador oficial en
// línea: lo compila con el Rust estable de verdad, con Clippy o con Miri, y lo ejecuta. Lo que contesta es
// texto, el de tu terminal; lab/diagnosticos.mjs saca de él las marcas de cada error, y el mismo
// visualizador de los capítulos (traza-rust.mjs) las dibuja sobre el código, una a una.
const ESTILOS = `
.lab{ --acento:#7A1F36; --suave:#F6F0EE; --banda:#6B6B6B; --fila:#D4D4D4; --fondo:#F4F4F4; --sub:#333; --tinta:#111;
  --titulo:"Montserrat","Helvetica Neue",Arial,sans-serif; --texto:"Arimo","Liberation Sans",Arial,sans-serif;
  --mono:"IBM Plex Mono",ui-monospace,Menlo,monospace;
  font:400 15px/1.55 var(--texto); color:var(--tinta); display:flex; flex-direction:column; gap:14px;
  padding:16px; border:1px solid var(--fila); border-radius:10px; margin:1.25rem 0; background:#fff; }
.lab *{ box-sizing:border-box; min-width:0; }
.lab p{ margin:0; }
.lab code{ font:400 .92em/1 var(--mono); background:var(--fondo); padding:1px 4px; border-radius:3px; }
.lab-cab{ display:flex; justify-content:space-between; align-items:baseline; gap:10px; flex-wrap:wrap; }
.lab-tit{ font:700 18px/1.2 var(--titulo); }
.lab-etq{ font:600 10.5px/1 var(--titulo); letter-spacing:.1em; text-transform:uppercase; color:var(--acento);
  border:1.5px solid var(--acento); border-radius:6px; padding:5px 8px; }
.lab label{ font:600 11px/1.2 var(--titulo); letter-spacing:.08em; text-transform:uppercase; color:var(--banda); display:block; margin-bottom:4px; }
.lab select{ width:100%; font:400 15px/1.3 var(--texto); padding:8px; border:1.5px solid var(--fila); border-radius:6px; background:#fff; }
.lab textarea{ width:100%; min-height:16em; font:400 14px/1.6 var(--mono); padding:10px 12px; border:2px solid var(--tinta);
  border-radius:0; background:var(--fondo); color:var(--tinta); resize:vertical; tab-size:4; white-space:pre; overflow:auto; }
.lab-mandos{ display:flex; gap:8px; flex-wrap:wrap; align-items:center; }
.lab button{ font:600 14px/1 var(--titulo); padding:10px 14px; border-radius:6px; border:1.5px solid var(--tinta); background:#fff; color:var(--tinta); cursor:pointer; }
.lab button.pri{ background:var(--acento); border-color:var(--acento); color:#fff; }
.lab button:disabled{ opacity:.5; cursor:default; }
.lab a.fuera{ font:500 14px/1.3 var(--texto); color:var(--acento); }
.lab-estado{ color:var(--sub); font-size:14px; }
.lab-estado:empty{ display:none; }
.lab-conf{ color:var(--sub); font-size:14px; border-left:4px solid var(--acento); padding:2px 0 2px 12px; }
.lab-conf:empty{ display:none; }
.lab-aviso{ border-left:4px solid #B8862B; background:#FBF0D5; padding:8px 12px; font-size:14.5px; }
.lab-aviso.para{ border-left-color:var(--acento); background:var(--suave); }
.lab-salida:empty{ display:none; }
.lab-salida > div > div{ margin:0; }
`;

const PLANTILLA = `
<div class="lab-cab"><p class="lab-tit">Rust en el Playground</p><span class="lab-etq">Laboratorio</span></div>
<div><label for="lab-ej">Empieza por un ejemplo del libro</label><select id="lab-ej" class="lab-ej"><option>Cargando…</option></select></div>
<div><label for="lab-cod">Tu programa</label><textarea id="lab-cod" class="lab-cod" spellcheck="false" autocapitalize="off" autocomplete="off"></textarea></div>
<div class="lab-mandos"><button class="pri lab-ejecuta">Ejecutar ▶</button><button class="lab-clippy">Clippy</button><button class="lab-miri">Miri</button>
  <button class="lab-formato">Formatear</button><button class="lab-restaura">Volver al ejemplo</button></div>
<div class="lab-mandos"><a class="fuera lab-nube" target="_blank" rel="noopener">Ábrelo en el Rust Playground ↗</a></div>
<p class="lab-estado" aria-live="polite"></p>
<div class="lab-salida"></div>
<p class="lab-conf"></p>
`;

const PLAYGROUND = "https://play.rust-lang.org/";
const esc = s => String(s).replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
const cod = s => "<code>" + esc(s) + "</code>";
const base = new URL("../", import.meta.url);

// el enlace que abre el Playground con el programa, en Rust estable, modo debug y edición 2024
// (sin «edition», un enlace con código se abre en la edición 2015)
const enElPlayground = codigo => PLAYGROUND + "?version=stable&mode=debug&edition=2024&code=" + encodeURIComponent(codigo);

let motor = null;   // el lector de errores, el visualizador y las traducciones, que se cargan una vez
async function cargaMotor() {
  if (motor) return motor;
  const [diag, traza, traduce] = await Promise.all([
    import(new URL("lab/diagnosticos.mjs", base).href),
    import(new URL("lab/traza-rust.mjs", base).href),
    fetch(new URL("lab/traduce.json", base)).then(r => r.json()).catch(() => ({})),
  ]);
  // la versión de Rust que tiene hoy el Playground
  const version = await fetch(PLAYGROUND + "meta/versions").then(r => r.json()).then(v => v.stable.rustc.version).catch(() => "estable");
  motor = { ...diag, dibuja: traza.dibuja, TRADUCE: traza.TRADUCE, traduce, version };
  return motor;
}

// una petición al Playground; si tarda más de un minuto, se deja
async function pide(ruta, cuerpo) {
  const parar = new AbortController(), reloj = setTimeout(() => parar.abort(), 60000);
  try {
    const r = await fetch(PLAYGROUND + ruta, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(cuerpo), signal: parar.signal });
    if (!r.ok) throw new Error("el Playground contesta " + r.status);
    return await r.json();
  } finally { clearTimeout(reloj); }
}

// Miri numera sus bloques y sus préstamos por dentro (alloc333, <791>): se cuentan desde 1, como en el libro
function numera(texto) {
  const vistos = new Map(), cuantos = { a: 0, t: 0 };
  return texto.replace(/alloc\d+|<\d+>/g, x => {
    if (!vistos.has(x)) vistos.set(x, x[0] === "a" ? "alloc" + ++cuantos.a : "<" + ++cuantos.t + ">");
    return vistos.get(x);
  });
}

// lo que compila Cargo y lo que escribe el programa van juntos en «stderr»: se separan por la línea «Running»
function partes(stderr) {
  const i = stderr.search(/^\s*Running `[^\n]*\n/m);
  if (i < 0) return { compila: stderr, programa: "" };
  const fin = stderr.indexOf("\n", i) + 1;
  return { compila: stderr.slice(0, i), programa: stderr.slice(fin) };
}

const salidaDe = detalle => {
  const r = /status (\d+)|signal (\d+)/.exec(detalle || "");
  return !r ? "" : r[1] !== undefined ? "(el programa termina con el código " + r[1] + ")" : "(el programa se para con la señal " + r[2] + ")";
};
const textoFinal = (avisos, stdout, programa) => [avisos.replace(/\n+$/, ""), stdout.replace(/\n+$/, ""), programa.replace(/\n+$/, "")].filter(Boolean).join("\n") + "\n";

function render({ model, el }) {
  const C = model.get("config") || {};
  el.innerHTML = "<style>" + ESTILOS + '</style><div class="lab">' + PLANTILLA + "</div>";
  const q = s => el.querySelector(s);
  const sel = q(".lab-ej"), editor = q(".lab-cod"), estado = q(".lab-estado"), salida = q(".lab-salida");
  const botones = [".lab-ejecuta", ".lab-clippy", ".lab-miri", ".lab-formato", ".lab-restaura"].map(q);
  const guarda = () => { try { localStorage.setItem("lab-rust-codigo", editor.value); localStorage.setItem("lab-rust-ejemplo", sel.value); } catch (e) { /* sin almacenamiento */ } };
  const nube = () => { q(".lab-nube").href = enElPlayground(editor.value); };
  let ejemplos = {}, lista = [];

  // el tabulador escribe cuatro espacios en vez de salir del editor
  editor.addEventListener("keydown", e => {
    if (e.key !== "Tab" || e.shiftKey) return;
    e.preventDefault();
    const a = editor.selectionStart, b = editor.selectionEnd;
    editor.value = editor.value.slice(0, a) + "    " + editor.value.slice(b);
    editor.selectionStart = editor.selectionEnd = a + 4;
  });
  editor.addEventListener("input", () => { guarda(); nube(); });

  // mientras llega un ejemplo, no se puede ejecutar (se ejecutaría el anterior); si se pide otro, el viejo no cuenta
  let pedido = 0;
  async function ponEjemplo(id) {
    const este = ++pedido;
    if (!ejemplos[id]) {
      botones.forEach(b => { b.disabled = true; });
      estado.textContent = "Cargando el ejemplo…";
      try {
        const r = await fetch(new URL("datos/trazas/" + id + ".json", base));
        ejemplos[id] = (await r.json()).codigo;
      } finally { if (este === pedido) botones.forEach(b => { b.disabled = false; }); }
    }
    if (este !== pedido) return;
    editor.value = ejemplos[id];
    salida.innerHTML = "";
    estado.textContent = "";
    guarda(); nube();
  }
  sel.addEventListener("change", () => ponEjemplo(sel.value));
  q(".lab-restaura").addEventListener("click", () => ponEjemplo(sel.value));

  // el visualizador de los capítulos, con el programa del editor y lo que ha contestado el Playground
  function dibuja(m, D, etiqueta) {
    salida.innerHTML = "";
    const caja = document.createElement("div");
    salida.appendChild(caja);
    m.dibuja(caja, { titulo: "Tu programa", etiqueta, idea: C.idea || "", traduce: m.traduce }, D);
  }
  const traduce = (m, t) => {
    if (m.traduce[t] !== undefined) return m.traduce[t];
    for (const [re, es] of m.TRADUCE) if (re.test(t)) return t.replace(re, es);
    return "";
  };
  const conCodigo = s => esc(s).replace(/`([^`]+)`/g, "<code>$1</code>");
  // las notas, en el orden de las líneas, como en los capítulos
  const enOrden = ps => ps.slice().sort((a, b) => {
    const [x, y] = [a, b].map(p => p.marcas.find(m => m.principal) || p.marcas[0]);
    return x.linea - y.linea || x.col - y.col;
  });

  // un programa que no compila: el razonamiento del compilador, marca a marca, como en los capítulos
  function noCompila(m, codigo, texto, orden) {
    const piezas = m.lee(texto, codigo);
    if (!piezas.some(p => p.nivel === "error")) return false;
    dibuja(m, { codigo, compilacion: { ok: false, orden, mensajes: m.sinCargo(texto).replace(/^\n+/, ""), piezas } }, "rustc " + m.version);
    return true;
  }

  // ── Ejecutar ──
  async function ejecuta(m, codigo) {
    const r = await pide("execute", { channel: "stable", mode: "debug", edition: "2024", crateType: "bin", tests: false, backtrace: false, code: codigo });
    if (noCompila(m, codigo, r.stderr, "cargo run")) return;
    const { compila, programa } = partes(r.stderr);
    const avisos = enOrden(m.lee(compila, codigo)), textoAvisos = m.sinCargo(compila).replace(/^\n+/, "");
    const panico = m.panico(programa), fin = salidaDe(r.exitDetail);
    const cuantos = avisos.length === 1 ? "un aviso" : avisos.length + " avisos";
    if (panico) {
      const dice = traduce(m, panico.mensaje);
      const pieza = { nivel: "error", codigo: null, mensaje: panico.mensaje, ayudas: [],
        marcas: [{ linea: panico.linea, col: panico.col, hasta: panico.col + 1, principal: true, etiqueta: panico.mensaje }] };
      dibuja(m, { codigo, compilacion: { ok: false, orden: "cargo run", mensajes: textoFinal(textoAvisos, r.stdout, programa), piezas: avisos.concat(pieza) },
        textos: { inicio: "Compila" + (avisos.length ? " (con " + cuantos + ", en las líneas con !)" : "") + " y se ejecuta, pero en la línea " + panico.linea +
          " el programa <b>entra en pánico</b> y se para: " + cod(panico.mensaje) + (dice ? ", o sea: " + conCodigo(dice) : "") + ". Avanza para verlo en el código.",
          donde: "se para", quien: "rustc y el programa", dice: "el programa entra en pánico y dice", unaVez: true, fin } }, "rustc " + m.version);
      return;
    }
    const D = { codigo, compilacion: { ok: false, orden: "cargo run", mensajes: textoFinal(textoAvisos, r.stdout, programa), piezas: avisos },
      textos: { inicio: (r.success ? "Compila y se ejecuta hasta el final" : "Compila y se ejecuta") + (avisos.length ? ". Pero rustc ha dejado " + cuantos + " al margen. Avanza para " + (avisos.length === 1 ? "leerlo." : "leerlos.") : ". Lo que escribe está en el terminal."),
        donde: r.success ? "ha terminado" : "se para", quien: "rustc y el programa", orden: "cargo run", dice: "rustc dice", fin, bien: r.success } };
    if (avisos.length) D.clippy = { mensajes: D.compilacion.mensajes, piezas: avisos };
    dibuja(m, D, "rustc " + m.version);
  }

  // ── Clippy ──
  async function clippy(m, codigo) {
    const r = await pide("clippy", { channel: "stable", crateType: "bin", edition: "2024", code: codigo });
    const piezas = enOrden(m.lee(r.stderr, codigo));
    // si no compila, lo que hay son errores de rustc
    if (piezas.some(p => /^E\d+$/.test(p.codigo || "")) && noCompila(m, codigo, r.stderr, "cargo clippy")) return;
    const texto = m.sinCargo(r.stderr).replace(/^\n+/, "").replace(/\n\s*= (help: for further information visit|note: `#\[(warn|deny)\().*/g, "");
    dibuja(m, { codigo, compilacion: { ok: true, orden: "cargo clippy", mensajes: "", piezas: [] }, clippy: { mensajes: texto, piezas },
      textos: { inicio: piezas.length ? "El programa compila. Pero <b>Clippy</b> lo ha leído y ha dejado " + (piezas.length === 1 ? "<b>una nota</b>" : "<b>" + piezas.length + " notas</b>") +
        " al margen. Avanza para " + (piezas.length === 1 ? "leerla." : "leerlas.") : "El programa compila, y <b>Clippy</b> lo ha leído entero sin dejar ni una nota.",
        orden: "cargo clippy", fin: "", bien: !piezas.some(p => p.nivel === "error") } }, "Clippy");
  }

  // ── Miri ──
  async function miri(m, codigo) {
    const r = await pide("miri", { edition: "2024", tests: false, code: codigo });
    const stderr = numera(r.stderr);
    if (noCompila(m, codigo, partes(stderr).compila, "cargo miri run")) return;
    const { programa } = partes(stderr), fin = salidaDe(r.exit_detail || r.exitDetail);
    const piezas = m.lee(programa, codigo, { hijos: true }).filter(p => p.nivel === "error");
    const texto = textoFinal("", r.stdout, m.sinCargo(programa).replace(/\n\s*= help: .*|\nnote: some details are omitted.*|\nerror: aborting due to.*/g, ""));
    if (!piezas.length) {
      const panico = m.panico(programa);
      dibuja(m, { codigo, compilacion: { ok: false, orden: "cargo miri run", mensajes: texto, piezas: [] },
        textos: { inicio: panico ? "<b>Miri</b> lo ha ejecutado vigilando cada acceso a la memoria, y no ha visto nada raro hasta que el programa ha entrado en pánico en la línea " + panico.linea + ": " + cod(panico.mensaje) + "."
          : r.success ? "<b>Miri</b> lo ha ejecutado entero, vigilando cada acceso a la memoria, y no ha visto nada raro." : "<b>Miri</b> lo ha ejecutado y el programa se para. Lo que ha dicho está en el terminal.",
          donde: "con Miri", quien: "Miri", orden: "cargo miri run", fin, bien: r.success } }, "Miri");
      return;
    }
    // los desplazamientos dentro de un bloque ([0x0..0x4]) no se dicen, como en el capítulo 21
    piezas[0].marcas.forEach(x => { if (x.etiqueta) x.etiqueta = x.etiqueta.replace(/ at (offsets |alloc\d+)\[.*?\]/g, ""); });
    const p = piezas[0], ub = /^Undefined Behavior: /.test(p.mensaje), dice = traduce(m, p.mensaje.replace(/^Undefined Behavior: /, ""));
    dibuja(m, { codigo, compilacion: { ok: false, orden: "cargo miri run", mensajes: texto, piezas: [p] },
      textos: { inicio: "Compila. Pero <b>Miri</b>, que ejecuta el programa vigilando cada acceso a la memoria, se para en seco: " +
        (ub ? cod("Undefined Behavior") + ", comportamiento indefinido" : cod(p.mensaje)) + (dice ? ". O sea: " + conCodigo(dice) : "") + ". Avanza para ver cómo lo razona.",
        donde: "con Miri", quien: "Miri", orden: "cargo miri run", dice: "Miri dice", fin: "(Miri no deja seguir al programa)" } }, "Miri");
  }

  // ── Formatear: rustfmt, en el Playground ──
  async function formatea(m, codigo) {
    const r = await pide("format", { channel: "stable", edition: "2024", code: codigo });
    if (r.success) {
      editor.value = r.code; guarda(); nube();
      salida.innerHTML = '<p class="lab-aviso">' + (r.code === codigo ? "rustfmt no ha cambiado nada: ya estaba bien escrito." : "rustfmt lo ha escrito como lo escribe todo el mundo en Rust: sangría de cuatro espacios, espacios alrededor de los operadores, una cosa en cada línea.") + "</p>";
    } else if (!noCompila(m, codigo, r.stderr, "cargo fmt")) {
      salida.innerHTML = '<p class="lab-aviso para">rustfmt no ha podido leerlo: ' + esc(r.stderr.split("\n")[0]) + "</p>";
    }
  }

  const accion = (selector, fn, que) => q(selector).addEventListener("click", async () => {
    botones.forEach(b => { b.disabled = true; });
    estado.textContent = que;
    try {
      const m = await cargaMotor();
      await fn(m, editor.value);
      estado.textContent = "";
    } catch (e) {
      estado.textContent = "";
      salida.innerHTML = '<p class="lab-aviso para">No se ha podido hablar con el Rust Playground (' + esc(e.name === "AbortError" ? "no ha contestado en un minuto" : e.message) +
        "). Prueba otra vez dentro de un rato, ábrelo en el Playground con el enlace de arriba, o ejecútalo en tu ordenador.</p>";
    } finally {
      botones.forEach(b => { b.disabled = false; });
    }
  });
  accion(".lab-ejecuta", ejecuta, "Compilando y ejecutando en el Playground…");
  accion(".lab-clippy", clippy, "Clippy está leyendo el programa…");
  accion(".lab-miri", miri, "Miri está ejecutando el programa…");
  accion(".lab-formato", formatea, "rustfmt lo está escribiendo…");

  // los ejemplos: los programas de los capítulos que se pueden ejecutar en el Playground tal cual
  return Promise.all([fetch(new URL("lab/ejemplos.json", base)).then(r => r.json()), fetch(new URL("lab/conformidad.json", base)).then(r => r.json()).catch(() => null)])
    .then(async ([es, conf]) => {
      lista = es;
      if (conf) q(".lab-conf").innerHTML = "Las marcas que dibuja el laboratorio salen del texto que devuelve el Playground. Se comprueban con todos los programas del libro: con rustc y con Clippy, salen las mismas que dan los datos de rustc en " +
        conf.coincide.length + " de los " + conf.total + ".";
      sel.innerHTML = lista.map(e => '<option value="' + esc(e.id) + '">' + e.capitulo + " · " + esc(e.titulo) + " · programa " + e.n +
        (!e.compila ? " · no compila" : e.miri ? " · para Miri" : e.clippy ? " · para Clippy" : "") + "</option>").join("");
      let guardado = null, ej = null;
      try { guardado = localStorage.getItem("lab-rust-codigo"); ej = localStorage.getItem("lab-rust-ejemplo"); } catch (e) { /* sin almacenamiento */ }
      const ids = lista.map(e => e.id);
      sel.value = ej && ids.includes(ej) ? ej : ids.includes(C.ejemplo) ? C.ejemplo : ids[0];
      if (guardado) { editor.value = guardado; nube(); } else await ponEjemplo(sel.value);
    })
    .catch(() => { sel.innerHTML = "<option>No se han podido cargar los ejemplos</option>"; });
}

export default { render };
