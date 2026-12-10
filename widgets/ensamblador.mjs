// ensamblador.mjs · lo que de verdad ejecuta el procesador (AC Institut · anywidget)
// Pone al lado dos o tres funciones de Rust, cada una con las instrucciones en las que la convierte
// rustc, para comparar cuánto cuesta escribir lo mismo de varias maneras. Primero solo se ve el Rust
// (es el momento de predecir); al pulsar Compilar aparecen las instrucciones, y se recorren una a una.
// Todo sale de datos/ensamblador/NOMBRE.json, que escribe herramientas/ensamblar.py con rustc: el
// visualizador no calcula nada, solo lo cuenta.
const ESTILOS = `
.as{ --acento:#7A1F36; --suave:#F6F0EE; --oscuro:#5A1628; --banda:#6B6B6B; --filete:#9A9A9A; --fila:#D4D4D4;
  --fondo:#F4F4F4; --sub:#333; --tinta:#111; --si:#2D5A48; --sisuave:#E6EFEA; --oro:#C9982F;
  --titulo:"Montserrat","Helvetica Neue",Arial,sans-serif; --texto:"Arimo","Liberation Sans",Arial,sans-serif;
  --mono:"IBM Plex Mono",ui-monospace,Menlo,monospace;
  font:400 15px/1.55 var(--texto); color:var(--tinta); background:#fff; display:flex; flex-direction:column; gap:16px;
  padding:16px; border:1px solid var(--fila); border-radius:10px; margin:1.25rem 0; }
.as *{ box-sizing:border-box; min-width:0; }
.as p{ margin:0; }
.as-cab{ display:flex; justify-content:space-between; align-items:baseline; gap:10px; flex-wrap:wrap; }
.as-tit{ font:700 18px/1.2 var(--titulo); }
.as-etq{ font:600 10.5px/1 var(--titulo); letter-spacing:.1em; text-transform:uppercase; color:var(--acento);
  border:1.5px solid var(--acento); border-radius:6px; padding:5px 8px; }
.as-idea{ border-left:4px solid var(--acento); padding:2px 0 2px 12px; color:var(--sub); }
.as-fichas{ display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,270px),1fr)); gap:16px; align-items:start; }
.as-caja{ border:2px solid var(--tinta); background:#fff; }
.as-barra{ background:var(--acento); color:#fff; padding:6px 12px; font:600 10.5px/1.4 var(--titulo); letter-spacing:.1em;
  text-transform:uppercase; display:flex; justify-content:space-between; gap:2px 8px; flex-wrap:wrap; }
.as-barra .op{ font:500 11.5px/1.3 var(--mono); letter-spacing:0; text-transform:none; }
pre.as-codigo{ margin:0; font:400 13px/1.7 var(--mono); overflow-x:auto; background:var(--fondo); padding:8px 12px; border:0; white-space:pre; color:var(--tinta); }
.as .kw{ color:var(--acento); font-weight:600; } .as .ty{ color:var(--oscuro); } .as .str{ color:#4A5A2A; }
.as .num{ color:#1E4A6B; } .as .com{ color:var(--filete); font-style:italic; } .as .pp{ color:#7A5A1F; }
.as-sub{ display:flex; justify-content:space-between; gap:8px; flex-wrap:wrap; background:var(--tinta); color:#fff; padding:5px 12px;
  font:600 10.5px/1.4 var(--titulo); letter-spacing:.08em; text-transform:uppercase; }
.as-asm{ padding:8px 0; font:400 13px/1.75 var(--mono); overflow-x:auto; }
.as-asm.tapado{ padding:18px 12px; color:var(--banda); font:400 14px/1.4 var(--texto); text-align:center; }
.as-in{ display:flex; gap:7px; white-space:pre; padding:0 9px 0 4px; border-left:4px solid transparent; min-width:max-content; cursor:pointer; align-items:stretch; }
.as-in .n{ color:var(--filete); width:2.2ch; flex:none; text-align:right; }
.as-in .b{ width:4px; flex:none; }
.as-in.vuelta .b{ background:var(--oro); }
.as-in .i{ flex:none; }
.as-in .v{ color:var(--banda); font:italic 400 12.5px/1.85 var(--texto); margin-left:auto; padding-left:6px; }
.as-in.sel{ background:#F2DDE2; border-left-color:var(--acento); }
.as-ley{ font:400 13px/1.4 var(--texto); color:var(--sub); display:flex; align-items:center; gap:8px; }
.as-ley i{ width:4px; height:16px; background:var(--oro); flex:none; }
.as-ley[hidden]{ display:none; }
.as-pie{ position:sticky; bottom:0; background:#fff; display:flex; flex-direction:column; gap:12px; padding:8px 0; margin-bottom:-8px; z-index:1; }
.as-narr{ background:var(--suave); border-left:4px solid var(--acento); padding:10px 14px; min-height:3.2em; }
.as-narr.iguales{ background:var(--sisuave); border-left-color:var(--si); }
.as-narr code{ font:400 13px/1.4 var(--mono); background:#fff; padding:1px 4px; border-radius:3px; }
.as-mandos{ display:flex; gap:8px; flex-wrap:wrap; align-items:center; }
.as-mandos button{ font:600 14px/1 var(--titulo); min-height:40px; padding:0 14px; border:2px solid var(--tinta); background:#fff; color:var(--tinta); border-radius:6px; cursor:pointer; }
.as-mandos button.pri{ background:var(--acento); border-color:var(--acento); color:#fff; }
.as-mandos button:disabled{ opacity:.4; cursor:default; }
.as-mandos button:focus-visible{ outline:3px solid var(--acento); outline-offset:2px; }
.as-cuenta{ margin-left:auto; font:500 13px/1 var(--mono); color:var(--banda); }
`;

const PLANTILLA = `
<div class="as-cab"><p class="as-tit"></p><span class="as-etq"></span></div>
<p class="as-idea"></p>
<div class="as-fichas"></div>
<p class="as-ley" hidden><i></i><span>Lo que se repite en cada vuelta del bucle.</span></p>
<div class="as-pie"><p class="as-narr" aria-live="polite"></p>
<div class="as-mandos"><button class="atras" aria-label="Paso anterior">◀</button><button class="pri sig">Compilar ▶</button>
  <button class="reinicia">Reiniciar</button><span class="as-cuenta"></span></div></div>
`;

const PALABRAS = new Set(("as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self " +
  "static struct super trait true type unsafe use where while").split(" "));
const TIPOS = new Set("i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize f32 f64 bool char str String Vec Option Result Box Rc RefCell HashMap".split(" "));
const esc = s => String(s).replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
const cod = s => "<code>" + esc(s) + "</code>";
const instr = n => n === 1 ? "1 instrucción" : n + " instrucciones";
const frase = s => s.charAt(0).toUpperCase() + s.slice(1);

function colorea(linea) {
  const re = /(\/\/.*$)|("(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)')|(\b\d[\d_]*(?:\.\d+)?(?:[eE][-+]?\d+)?(?:[iu](?:8|16|32|64|128|size)|f32|f64)?\b)|([A-Za-z_]\w*!?)/g;
  let out = "", ult = 0, m;
  while ((m = re.exec(linea))) {
    out += esc(linea.slice(ult, m.index));
    const t = m[0];
    const c = m[1] ? "com" : m[2] ? "str" : m[3] ? "num" : t.endsWith("!") && linea[m.index + t.length] !== "=" ? "pp" : PALABRAS.has(t) ? "kw" : TIPOS.has(t) ? "ty" : "";
    out += c ? '<span class="' + c + '">' + esc(t) + "</span>" : esc(t);
    ult = m.index + t.length;
  }
  return out + esc(linea.slice(ult));
}

// ── qué hace cada instrucción, en una o dos palabras ────────────────────────────────────────────────
const SI = { je: "son iguales", jne: "no lo son", jb: "es menor", jae: "no es menor", ja: "es mayor", jbe: "no es mayor", js: "es negativo", jns: "no es negativo", jo: "se desborda", jl: "es menor", jg: "es mayor" };
function verbo(i, previa) {
  const [op, ...resto] = i.t.split(" "), args = resto.join(" ").split(", ");
  if (op === "jmp") return i.a ? "salta a la " + i.a : "salta a otra función";
  if ((op === "je" || op === "jne") && previa && /^test/.test(previa.t)) return op === "je" ? "salta si es 0" : "salta si no es 0";
  if (op[0] === "j") return "salta si " + (SI[op] || "se cumple");
  if (op === "xor" && args[0] === args[1]) return "pone un 0";
  if (/^mov/.test(op)) return /\[/.test(args[0]) ? "escribe" : /\[/.test(args[1] || "") ? "lee" : "copia";
  if (/^cmov/.test(op)) return "copia, si toca";
  if (/^set/.test(op)) return "toma nota";
  return { add: "suma", sub: "resta", inc: "suma 1", dec: "resta 1", lea: "calcula", imul: "multiplica", mul: "multiplica", mulsd: "multiplica", addsd: "suma",
    cmp: "compara", test: "mira cómo es", call: "llama", ret: "vuelve", shl: "multiplica", shr: "divide", push: "guarda", pop: "recupera", maxsd: "el mayor" }[op] || "";
}
const texto = i => i.a ? i.t.padEnd(5) + "→ " + i.a : i.t.replace(/^(\S+) /, (m, o) => o.padEnd(5) + " ").trimEnd();

// la función, tal como está escrita en el programa
function fuente(codigo, nombre) {
  const l = codigo.split("\n"), a = l.findIndex(x => new RegExp("^pub fn " + nombre + "\\b").test(x));
  const b = l.findIndex((x, k) => k >= a && x === "}");
  return l.slice(a, b + 1);
}

// las vueltas: de la instrucción a la que se salta hacia atrás hasta el salto
function vueltas(ins) {
  const s = new Set();
  ins.forEach((i, k) => { if (i.a && i.a <= k + 1) for (let j = i.a; j <= k + 1; j++) s.add(j); });
  return s;
}

function render({ model, el }) {
  const C = model.get("config") || {};
  const archivo = model.get("archivo");
  if (!archivo) { el.textContent = "Falta el ensamblador: ejecuta herramientas/ensamblar.py sobre este programa."; return; }
  el.innerHTML = '<p style="font:500 13px/1.4 sans-serif;color:#6B6B6B;margin:0;padding:12px 0">Cargando el visualizador…</p>';
  return fetch(new URL("../" + archivo, import.meta.url))
    .then(r => { if (!r.ok) throw new Error(r.status); return r.json(); })
    .then(t => { el.innerHTML = ""; dibuja(el, C, t); })
    .catch(() => { el.textContent = "No se ha podido cargar el visualizador (" + archivo + ")."; });
}

function dibuja(el, C, D) {
  el.innerHTML = "<style>" + ESTILOS + '</style><div class="as">' + PLANTILLA + "</div>";
  const q = s => el.querySelector(s);
  q(".as-tit").textContent = C.titulo || "";
  q(".as-etq").textContent = C.etiqueta || "";
  q(".as-idea").textContent = C.idea || "";
  if (!C.idea) q(".as-idea").style.display = "none";

  const fichas = C.fichas.map(f => {
    const nivel = f.nivel || "O", d = D.funciones[f.fn + "/" + nivel];
    return { ...f, nivel, ins: d.ins, es: d.es, huella: JSON.stringify(d.ins), vuelta: vueltas(d.ins) };
  });
  const distinta = fichas.map((f, k) => fichas.findIndex(g => g.huella === f.huella) === k);
  const iguales = fichas.length > 1 && fichas.filter(f => f.nivel === "O").length > 1 && distinta.filter((d, k) => d && fichas[k].nivel === "O").length === 1;
  // los pasos: 0, solo el Rust; 1, todo a la vista; después, instrucción a instrucción
  const pasos = [null, null];
  fichas.forEach((f, k) => { if (distinta[k] && !f.calla) f.ins.forEach((_, j) => pasos.push([k, j])); });
  let p = 0;

  q(".as-fichas").innerHTML = fichas.map((f, k) => '<div class="as-caja" data-k="' + k + '"><div class="as-barra"><span>' + esc(f.rotulo) + '</span><span class="op">' +
    (f.nivel === "O" ? "rustc -O" : "rustc") + '</span></div><pre class="as-codigo">' + fuente(D.codigo, f.fn).map(colorea).join("\n") +
    '</pre><div class="as-sub"><span>La hoja</span><span class="as-cu"></span></div><div class="as-asm"></div></div>').join("");

  function pinta() {
    const sel = pasos[p];
    fichas.forEach((f, k) => {
      const caja = q('.as-caja[data-k="' + k + '"]'), asm = caja.querySelector(".as-asm");
      asm.classList.toggle("tapado", p === 0);
      caja.querySelector(".as-cu").textContent = p === 0 ? "¿cuántas?" : instr(f.ins.length) + (f.vuelta.size ? " · " + f.vuelta.size + " por vuelta" : "");
      if (p === 0) { asm.textContent = "Sin compilar todavía"; return; }
      asm.innerHTML = f.ins.map((i, j, todas) => {
        const esta = sel && sel[1] === j && fichas[sel[0]].huella === f.huella;
        return '<div class="as-in' + (f.vuelta.has(j + 1) ? " vuelta" : "") + (esta ? " sel" : "") + '" data-j="' + j + '"><span class="n">' + (j + 1) + '</span><span class="b"></span><span class="i">' +
          esc(texto(i)) + '</span><span class="v">' + esc(verbo(i, todas[j - 1])) + "</span></div>";
      }).join("");
    });
    q(".as-ley").hidden = p === 0 || !fichas.some(f => f.vuelta.size);
    const narr = q(".as-narr");
    narr.classList.toggle("iguales", p === 1 && iguales);
    narr.innerHTML = p === 0 ? (C.antes || "Antes de compilar: ¿cuál tendrá más instrucciones?") : p === 1 ? resumen() : nota(sel);
    q(".sig").textContent = p === 0 ? "Compilar ▶" : "Instrucción ▶";
    q(".atras").disabled = p === 0;
    q(".sig").disabled = p >= pasos.length - 1;
    q(".as-cuenta").textContent = p < 2 ? "" : "instrucción " + (sel[1] + 1) + " de " + fichas[sel[0]].ins.length;
  }
  const resumen = () => (iguales ? (fichas.every(f => f.nivel === "O") ? "<b>Son iguales</b>" : "<b>Las compiladas con " + cod("-O") + " son iguales</b>") + ", instrucción a instrucción. " : "") +
    (C.despues || fichas.map(f => esc(f.rotulo) + ": " + instr(f.ins.length)).join("; ")) + ".";
  function nota([k, j]) {
    const f = fichas[k], i = f.ins[j], n = ((C.notas || [])[k] || [])[j];
    const dice = n || frase(verbo(i, f.ins[j - 1]) || "una instrucción más");
    return cod(i.a ? i.t + " → " + i.a : i.t) + " · " + dice + (dice.endsWith("…") ? "" : ".");
  }
  q(".sig").onclick = () => { p = Math.min(p + 1, pasos.length - 1); pinta(); };
  q(".atras").onclick = () => { p = Math.max(p - 1, 0); pinta(); };
  q(".reinicia").onclick = () => { p = 0; pinta(); };
  q(".as-fichas").onclick = e => {
    const i = e.target.closest(".as-in"), c = e.target.closest(".as-caja");
    if (!i) return;
    const k = fichas.findIndex(f => f.huella === fichas[Number(c.dataset.k)].huella);
    const n = pasos.findIndex(s => s && s[0] === k && s[1] === Number(i.dataset.j));
    if (n >= 0) { p = n; pinta(); }
  };
  pinta();
}

export default { render };
