// pruebas.mjs · el visualizador de pruebas (AC Institut · anywidget, capítulo 23)
// Enseña un programa con sus pruebas (#[test]) y unas cuantas versiones de ese programa. El lector
// elige una versión, señala las pruebas que cree que van a fallar y las pasa.
// Todo sale de datos/pruebas/NOMBRE.json, que escribe herramientas/probar.py con rustc --test:
// el visualizador no calcula nada, solo lo cuenta.
const ESTILOS = `
.pb{ --acento:#7A1F36; --suave:#F6F0EE; --oscuro:#5A1628; --banda:#6B6B6B; --filete:#9A9A9A; --fila:#D4D4D4; --fondo:#F4F4F4;
  --sub:#333; --tinta:#111; --si:#2D5A48; --sisuave:#E6EFEA; --no:#A3152E; --nosuave:#F8E4E8;
  --titulo:"Montserrat","Helvetica Neue",Arial,sans-serif; --mono:"IBM Plex Mono",ui-monospace,Menlo,monospace;
  font:400 15px/1.55 "Arimo","Liberation Sans",Arial,sans-serif; color:var(--tinta); background:#fff; display:flex; flex-direction:column; gap:16px;
  padding:16px; border:1px solid var(--fila); border-radius:10px; margin:1.25rem 0; }
.pb *{ box-sizing:border-box; min-width:0; } .pb p{ margin:0; }
.pb-cab{ display:flex; justify-content:space-between; align-items:baseline; gap:10px; flex-wrap:wrap; }
.pb-tit{ font:700 18px/1.2 var(--titulo); }
.pb-etq{ font:600 10.5px/1 var(--titulo); letter-spacing:.1em; text-transform:uppercase; color:var(--acento); border:1.5px solid var(--acento); border-radius:6px; padding:5px 8px; }
.pb-idea{ border-left:4px solid var(--acento); padding:2px 0 2px 12px; color:var(--sub); }
.pb-caja{ border:2px solid var(--tinta); background:#fff; }
.pb-barra{ background:var(--acento); color:#fff; padding:6px 12px; font:600 10.5px/1.2 var(--titulo); letter-spacing:.12em; text-transform:uppercase; display:flex; justify-content:space-between; gap:2px 8px; flex-wrap:wrap; }
.pb-barra.negro{ background:var(--tinta); }
.pb-vs{ padding:14px 12px; display:flex; flex-wrap:wrap; gap:10px; border-bottom:1px solid var(--fila); }
.pb button{ cursor:pointer; color:var(--tinta); background:#fff; }
.pb button:focus-visible{ outline:3px solid var(--acento); outline-offset:2px; }
.pb-vs button{ font:600 14px/1.2 var(--mono); min-height:44px; padding:6px 14px; border:2px solid var(--tinta); border-radius:8px; }
.pb-vs button[aria-pressed=true]{ background:var(--acento); border-color:var(--acento); color:#fff; }
pre.pb-codigo{ margin:0; font:400 14px/1.85 var(--mono); overflow-x:auto; background:var(--fondo); padding:6px 0; border:0; }
.pb .ln{ display:flex; white-space:pre; padding-right:12px; border-left:4px solid transparent; min-width:max-content; }
.pb .ln .no{ width:3.4ch; flex:none; text-align:right; color:var(--filete); margin-right:12px; }
.pb .ln.cambia{ background:#FBF0D5; border-left-color:#B8862B; } .pb .ln.mal{ background:var(--nosuave); border-left-color:var(--no); }
.pb .kw{ color:var(--acento); font-weight:600; } .pb .ty{ color:var(--oscuro); } .pb .str{ color:#4A5A2A; } .pb .num{ color:#1E4A6B; } .pb .com{ color:var(--filete); font-style:italic; } .pb .pp{ color:#7A5A1F; }
.pb-lista{ padding:12px; display:flex; flex-direction:column; gap:8px; }
.pb-lista button{ display:flex; align-items:center; justify-content:space-between; gap:6px 12px; flex-wrap:wrap; width:100%; min-height:46px; padding:8px 12px; border:2px solid var(--fila); border-radius:8px; font:600 14px/1.3 var(--mono); text-align:left; overflow-wrap:anywhere; }
.pb-lista button i{ font:600 11px/1 var(--titulo); letter-spacing:.04em; color:var(--banda); }
.pb-lista button.creo{ border-color:#B8862B; background:#FBF0D5; } .pb-lista button.creo i{ color:#7A5200; }
.pb-lista button.bien{ border-color:var(--si); background:var(--sisuave); } .pb-lista button.bien i{ color:var(--si); }
.pb-lista button.mal{ border-color:var(--no); background:var(--nosuave); } .pb-lista button.mal i{ color:var(--no); }
.pb-lista button:disabled{ cursor:default; color:var(--tinta); }
.pb-lista button span.por{ flex-basis:100%; font:400 14px/1.45 "Arimo","Liberation Sans",Arial,sans-serif; } .pb-lista code{ font:600 13px/1.3 var(--mono); background:#fff; padding:2px 5px; border-radius:4px; color:var(--tinta); }
.pb-pasa{ padding:0 12px 14px; } .pb-pasa button{ font:600 14px/1 var(--titulo); min-height:44px; padding:0 16px; border:2px solid var(--acento); background:var(--acento); color:#fff; border-radius:6px; }
.pb-pasa button.otra{ background:#fff; color:var(--tinta); border-color:var(--tinta); }
.pb-narr{ min-height:4.4em; padding:10px 12px; background:var(--suave); border-left:4px solid var(--acento); }
.pb-narr code{ font:500 13px/1 var(--mono); background:#fff; padding:2px 5px; border-radius:4px; }
pre.pb-term{ margin:0; padding:10px 12px; font:400 13px/1.4 var(--mono); background:#1B1B1B; color:#EDEDED; overflow-x:auto; white-space:pre; }
pre.pb-term .prompt{ color:#9A9A9A; } pre.pb-term .mal{ color:#F2A7B6; } pre.pb-term .bien{ color:#A8D5BA; }
`;

const PALABRAS = new Set(("as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self " +
  "static struct super trait true type unsafe use where while").split(" "));
const TIPOS = new Set("i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize f32 f64 bool char str String Vec Option Result Box Rc RefCell HashMap Arc Mutex MutexGuard JoinHandle Sender Receiver Pin Poll Future Waker Context".split(" "));
const esc = s => String(s).replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
const PANICOS = { "attempt to subtract with overflow": "una resta que no cabe", "attempt to add with overflow": "una suma que no cabe", "attempt to multiply with overflow": "una multiplicación que no cabe", "attempt to divide by zero": "una división entre cero" };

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

function porque(p) {
  const cod = s => "<code>" + esc(s) + "</code>";
  if (p.sinpanico) return "Tenía que entrar en pánico, y no ha entrado.";
  if (p.sale !== undefined) return "Ha salido " + cod(p.sale) + ", y tenía que salir " + cod(p.toca) + ".";
  return "Ha entrado en pánico: " + cod(p.panico) + (PANICOS[p.panico] ? ", " + PANICOS[p.panico] : "") + ".";
}

function render({ model, el }) {
  const C = model.get("config") || {};
  const archivo = model.get("archivo");
  el.innerHTML = '<p style="font:500 13px/1.4 sans-serif;color:#6B6B6B;margin:0;padding:12px 0">Cargando el visualizador…</p>';
  return fetch(new URL("../" + archivo, import.meta.url))
    .then(r => { if (!r.ok) throw new Error(r.status); return r.json(); })
    .then(t => { el.innerHTML = ""; dibuja(el, C, t); })
    .catch(() => { el.textContent = "No se ha podido cargar el visualizador (" + archivo + ")."; });
}

function dibuja(el, C, D) {
  el.innerHTML = "<style>" + ESTILOS + '</style><div class="pb"><div class="pb-cab"><p class="pb-tit">' + esc(C.titulo) + '</p><span class="pb-etq">' + esc(C.etiqueta) + '</span></div><p class="pb-idea">' + esc(C.idea) +
    '</p><div class="pb-caja"><div class="pb-barra"><span>Programa</span><span>elige una versión</span></div><div class="pb-vs"></div><pre class="pb-codigo"></pre></div>' +
    '<div class="pb-caja"><div class="pb-barra negro"><span>Pruebas</span><span class="pb-cuenta"></span></div><div class="pb-lista"></div><div class="pb-pasa"><button></button></div></div>' +
    '<p class="pb-narr" aria-live="polite"></p><div class="pb-caja"><div class="pb-barra negro"><span>Terminal</span><span>cargo test</span></div><pre class="pb-term"></pre></div></div>';
  const q = s => el.querySelector(s);
  const quieto = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  let v = 0, creo = new Set(), vistas = 0, reloj = null;      // vistas: cuántas pruebas han salido ya
  const corto = n => n.split("::").pop();

  function pinta() {
    const V = D.versiones[v], P = V.pruebas, fin = vistas === P.length, empezado = vistas > 0 || reloj;
    q(".pb-vs").innerHTML = C.versiones.map((x, i) => '<button data-i="' + i + '" aria-pressed="' + (i === v) + '">' + esc(x.rotulo) + "</button>").join("");
    const malas = P.slice(0, vistas).filter(p => !p.ok);
    q(".pb-codigo").innerHTML = V.codigo.replace(/\n$/, "").split("\n").map((l, n) => '<span class="ln' + (malas.some(p => (p.en || p.linea) === n + 1) ? " mal" : V.cambiadas.includes(n + 1) ? " cambia" : "") + '"><span class="no">' + (n + 1) + "</span><span>" + (colorea(l) || " ") + "</span></span>").join("");
    q(".pb-lista").innerHTML = P.map((p, i) => {
      const sale = i < vistas, c = creo.has(p.nombre);
      return '<button data-n="' + esc(p.nombre) + '"' + (empezado ? " disabled" : ' aria-pressed="' + c + '"') + ' class="' + (sale ? (p.ok ? "bien" : "mal") : c ? "creo" : "") + '"><span>' + esc(corto(p.nombre)) + "</span><i>" +
        (sale ? (p.ok ? "✓ pasa" : "✗ falla") : c ? "creo que falla" : empezado ? "…" : "creo que pasa") + "</i>" + (sale && !p.ok ? '<span class="por">' + porque(p) + "</span>" : "") + "</button>";
    }).join("");
    const pasan = P.length - malas.length;
    q(".pb-cuenta").textContent = fin ? (malas.length && P.length === 1 ? "en rojo" : malas.length ? (pasan === 1 ? "pasa " : "pasan ") + (pasan || "cero") + " de " + P.length : P.length === 1 ? "en verde" : "todas en verde") : P.length === 1 ? "una prueba" : P.length + " pruebas";
    const b = q(".pb-pasa button");
    b.textContent = fin ? "Volver a empezar" : P.length === 1 ? "Pasar la prueba" : "Pasar las pruebas";
    b.className = fin ? "otra" : "";
    b.disabled = !!reloj;
    let t = P.length === 1 ? "¿Pasará? Si crees que no, señálala. Después, pásala." : "¿Cuáles van a fallar? Señálalas y pasa las pruebas.";
    if (reloj) t = "Pasando las pruebas…";
    if (fin) {
      const acierta = P.every(p => p.ok === !creo.has(p.nombre));
      t = (!creo.size ? "" : acierta ? "<b>¡Has acertado!</b> " : "<b>No era eso.</b> ") + (malas.length ? (P.length === 1 ? "La prueba falla." : malas.length === P.length ? "Fallan todas." : "Falla" + (malas.length > 1 ? "n " + malas.length : " una") + " de " + P.length + ".") : P.length === 1 ? "La prueba pasa." : "Pasan todas.") + " " + (C.versiones[v].nota || "");
    }
    q(".pb-narr").innerHTML = t;
    q(".pb-term").innerHTML = '<span class="prompt">$ </span>cargo test\n' + (fin ? esc(V.salida).split("\n").map(l => /FAILED|panicked|left:|right:|did not panic/.test(l) ? '<span class="mal">' + l + "</span>" : /\bok\b/.test(l) ? '<span class="bien">' + l + "</span>" : l).join("\n") : "");
    q(".pb-vs").querySelectorAll("button").forEach(x => { x.onclick = () => { v = +x.dataset.i; reinicia(); q('.pb-vs [data-i="' + v + '"]').focus({ preventScroll: true }); }; });
    q(".pb-lista").querySelectorAll("button").forEach(x => { x.onclick = () => { const n = x.dataset.n; creo.has(n) ? creo.delete(n) : creo.add(n); pinta(); [...q(".pb-lista").children].find(y => y.dataset.n === n).focus({ preventScroll: true }); }; });
  }
  function reinicia() { clearInterval(reloj); reloj = null; creo = new Set(); vistas = 0; pinta(); }
  q(".pb-pasa button").onclick = () => {
    const P = D.versiones[v].pruebas;
    if (vistas === P.length) return reinicia();
    if (quieto) { vistas = P.length; return pinta(); }
    reloj = setInterval(() => { vistas++; if (vistas >= P.length) { clearInterval(reloj); reloj = null; } pinta(); }, 450);
    pinta();
  };
  pinta();
}

export default { render };
