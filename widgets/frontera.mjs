// frontera.mjs · lo que cruza entre Python y Rust (AC Institut · anywidget, capítulo 24)
// Enseña una llamada de Python a una función de Rust, paso a paso: qué bytes salen de Python, qué
// entiende Rust y qué vuelve. Los pasos vienen en la configuración; lo que dicen lo comprueba
// comprobaciones/24-frontera-a (Python con ctypes, de verdad, contra una biblioteca hecha con rustc).
// «pyrotulo» y «rsrotulo» cambian lo que dicen las barras (capítulo 27: «con import», «el módulo»).
const ESTILOS = `
.fr{ --acento:#7A1F36; --suave:#F6F0EE; --oscuro:#5A1628; --banda:#6B6B6B; --filete:#9A9A9A; --fila:#D4D4D4; --fondo:#F4F4F4;
  --tinta:#111; --si:#2D5A48; --sisuave:#E6EFEA; --no:#A3152E; --nosuave:#F8E4E8; --azul:#1E4A6B; --azulsuave:#E8EFF5;
  --titulo:"Montserrat","Helvetica Neue",Arial,sans-serif; --mono:"IBM Plex Mono",ui-monospace,Menlo,monospace;
  font:400 15px/1.55 "Arimo","Liberation Sans",Arial,sans-serif; color:var(--tinta); background:#fff; display:flex; flex-direction:column; gap:16px;
  padding:16px; border:1px solid var(--fila); border-radius:10px; margin:1.25rem 0; }
.fr *{ box-sizing:border-box; min-width:0; } .fr p{ margin:0; }
.fr-cab{ display:flex; justify-content:space-between; align-items:baseline; gap:10px; flex-wrap:wrap; }
.fr-tit{ font:700 18px/1.2 var(--titulo); }
.fr-etq{ font:600 10.5px/1 var(--titulo); letter-spacing:.1em; text-transform:uppercase; color:var(--acento); border:1.5px solid var(--acento); border-radius:6px; padding:5px 8px; }
.fr-idea{ border-left:4px solid var(--acento); padding:2px 0 2px 12px; color:#333; }
.fr button{ cursor:pointer; color:var(--tinta); background:#fff; }
.fr button:focus-visible{ outline:3px solid var(--acento); outline-offset:2px; }
.fr-ll{ display:flex; flex-wrap:wrap; gap:10px; }
.fr-ll button{ font:600 14px/1.2 var(--mono); min-height:44px; padding:6px 14px; border:2px solid var(--tinta); border-radius:8px; }
.fr-ll button[aria-pressed=true]{ background:var(--acento); border-color:var(--acento); color:#fff; }
.fr-caja{ border:2px solid var(--tinta); background:#fff; }
.fr-barra{ padding:6px 12px; font:600 10.5px/1.2 var(--titulo); letter-spacing:.12em; text-transform:uppercase; color:#fff; display:flex; justify-content:space-between; gap:8px; flex-wrap:wrap; }
.fr-py .fr-barra{ background:var(--azul); } .fr-py{ border-color:var(--azul); }
.fr-rs .fr-barra{ background:var(--acento); } .fr-rs{ border-color:var(--acento); }
pre.fr-codigo{ margin:0; font:400 14px/1.8 var(--mono); overflow-x:auto; background:var(--fondo); padding:8px 12px; border:0; white-space:pre; }
.fr .kw{ color:var(--acento); font-weight:600; } .fr .ty{ color:var(--oscuro); } .fr .str{ color:#4A5A2A; } .fr .num{ color:#1E4A6B; } .fr .com{ color:var(--filete); font-style:italic; } .fr .pp{ color:#7A5A1F; }
.fr-dice{ padding:8px 12px; font:600 14px/1.4 var(--mono); border-top:1px solid var(--fila); min-height:2.4em; }
.fr-dice:empty{ display:none; }
.fr-dice.mal{ background:var(--nosuave); color:var(--no); } .fr-dice.bien{ background:var(--sisuave); color:var(--si); }
.fr-paso{ border:2px dashed var(--filete); border-radius:8px; padding:10px 12px; display:flex; flex-direction:column; gap:8px; }
.fr-paso b{ font:700 11px/1 var(--titulo); letter-spacing:.1em; text-transform:uppercase; color:var(--banda); }
.fr-fila{ display:flex; flex-wrap:wrap; align-items:center; gap:6px 10px; min-height:30px; font-size:14px; }
.fr-fila .fl{ font:700 13px/1 var(--mono); color:var(--banda); width:6.5ch; flex:none; white-space:nowrap; }
.fr-bytes{ display:inline-flex; flex-wrap:wrap; gap:3px; }
.fr-bytes span{ font:600 13px/1 var(--mono); border:1px solid var(--tinta); border-radius:3px; padding:4px 4px; background:#fff; }
.fr-fila i{ font-style:normal; color:#333; }
.fr-fila.nada i{ color:var(--banda); font-style:italic; }
.fr-narr{ min-height:4.4em; padding:10px 12px; background:var(--suave); border-left:4px solid var(--acento); }
.fr-narr.mal{ background:var(--nosuave); }
.fr-narr code{ font:500 13px/1 var(--mono); background:#fff; padding:2px 5px; border-radius:4px; }
.fr-mandos{ display:flex; gap:8px; align-items:center; flex-wrap:wrap; }
.fr-mandos button{ font:600 14px/1 var(--titulo); min-height:44px; padding:0 14px; border:2px solid var(--tinta); border-radius:6px; }
.fr-mandos button.pri{ background:var(--acento); border-color:var(--acento); color:#fff; }
.fr-mandos button:disabled{ opacity:.4; cursor:default; }
.fr-cuenta{ font:500 12.5px/1 var(--mono); color:var(--banda); margin-left:auto; }
`;

const PALABRAS = new Set(("as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self " +
  "static struct super trait true type unsafe use where while").split(" "));
const TIPOS = new Set("i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize f32 f64 bool char str String Vec Option Result Box Rc RefCell HashMap Arc Mutex MutexGuard JoinHandle Sender Receiver Pin Poll Future Waker Context".split(" "));
const esc = s => String(s).replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
const conCodigo = s => esc(s).replace(/`([^`]+)`/g, "<code>$1</code>").replace(/\*\*([^*]+)\*\*/g, "<b>$1</b>");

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

function render({ model, el }) {
  const C = model.get("config") || {};
  el.innerHTML = "<style>" + ESTILOS + '</style><div class="fr"><div class="fr-cab"><p class="fr-tit">' + esc(C.titulo) + '</p><span class="fr-etq">' + esc(C.etiqueta) + '</span></div><p class="fr-idea">' + esc(C.idea) + '</p>' +
    '<div class="fr-ll"></div><div class="fr-caja fr-py"><div class="fr-barra"><span>Python</span><span>' + esc(C.pyrotulo || "con ctypes") + '</span></div><pre class="fr-codigo fr-pyc"></pre><p class="fr-dice fr-sale" aria-live="polite"></p></div>' +
    '<div class="fr-paso"><b>La frontera</b><p class="fr-fila fr-ida"></p><p class="fr-fila fr-vuelta"></p></div>' +
    '<div class="fr-caja fr-rs"><div class="fr-barra"><span>Rust</span><span>' + esc(C.rsrotulo || "la biblioteca") + '</span></div><pre class="fr-codigo fr-rsc"></pre><p class="fr-dice fr-entiende"></p></div>' +
    '<p class="fr-narr" aria-live="polite"></p><div class="fr-mandos"><button class="atras" aria-label="Paso atrás">◀</button><button class="pri paso">Paso ▶</button><button class="reini">Reiniciar</button><span class="fr-cuenta"></span></div></div>';
  const q = s => el.querySelector(s);
  let n = 0, k = 0;
  const bytes = b => '<span class="fr-bytes">' + b.map(x => "<span>" + esc(x) + "</span>").join("") + "</span>";
  function pinta() {
    const L = C.llamadas[n], P = L.pasos, hasta = P.slice(0, k + 1), de = c => { let v; hasta.forEach(p => { if (p[c] !== undefined) v = p[c]; }); return v; };
    q(".fr-ll").innerHTML = C.llamadas.map((l, i) => '<button data-i="' + i + '" aria-pressed="' + (i === n) + '">' + esc(l.boton) + "</button>").join("");
    q(".fr-pyc").innerHTML = L.python.map(l => colorea(l) || " ").join("\n");
    q(".fr-rsc").innerHTML = (L.rust || C.rust).map(l => colorea(l) || " ").join("\n");
    const ida = de("ida"), vuelta = de("vuelta"), entiende = de("entiende"), sale = de("sale"), mal = hasta.some(p => p.mal);
    q(".fr-ida").innerHTML = '<span class="fl">ida</span>' + (ida === undefined ? "<i>…</i>" : ida.length ? ida.map(g => bytes(g)).join("<i>y</i>") + (de("idaTxt") ? " <i>" + conCodigo(de("idaTxt")) + "</i>" : "") : "<i>no cruza nada</i>");
    q(".fr-ida").classList.toggle("nada", ida !== undefined && !ida.length);
    q(".fr-vuelta").innerHTML = '<span class="fl">vuelta</span>' + (vuelta === undefined ? "<i>…</i>" : vuelta.length ? bytes(vuelta) + (de("vueltaTxt") ? " <i>" + conCodigo(de("vueltaTxt")) + "</i>" : "") : "<i>no vuelve nada</i>");
    q(".fr-vuelta").classList.toggle("nada", vuelta !== undefined && !vuelta.length);
    q(".fr-entiende").textContent = entiende || "";
    const s = q(".fr-sale");
    s.textContent = sale === undefined ? "" : (/^[A-Z]/.test(sale) ? "" : "Python escribe: ") + sale;
    s.className = "fr-dice fr-sale" + (sale === undefined ? "" : mal ? " mal" : " bien");
    q(".fr-narr").innerHTML = conCodigo(P[k].narr);
    q(".fr-narr").classList.toggle("mal", !!P[k].mal);
    q(".fr-cuenta").textContent = "paso " + (k + 1) + " de " + P.length;
    q(".atras").disabled = k === 0;
    q(".paso").disabled = k === P.length - 1;
    q(".fr-ll").querySelectorAll("button").forEach(b => { b.onclick = () => { n = +b.dataset.i; k = 0; pinta(); q('.fr-ll [data-i="' + n + '"]').focus({ preventScroll: true }); }; });
  }
  q(".paso").onclick = () => { if (k < C.llamadas[n].pasos.length - 1) { k++; pinta(); } };
  q(".atras").onclick = () => { if (k > 0) { k--; pinta(); } };
  q(".reini").onclick = () => { k = 0; pinta(); };
  pinta();
}

export default { render };
