// medidas.mjs · muchas medidas del mismo programa, en un histograma (AC Institut · anywidget, capítulo 25)
// Cada barra cuenta cuántas medidas han caído en su franja. Encima, si el lector las enciende, tres
// rayas: el mínimo, la mediana y la media. Todo sale de datos/medidas/NOMBRE.json, que escribe
// herramientas/medir.py midiendo de verdad en un ordenador (no lo repite el CI: los tiempos cambian).
const ESTILOS = `
.md{ --acento:#7A1F36; --suave:#F6F0EE; --banda:#6B6B6B; --fila:#D4D4D4; --fondo:#F4F4F4; --tinta:#111; --azul:#1E4A6B; --oro:#B8862B; --verde:#2D5A48;
  --titulo:"Montserrat","Helvetica Neue",Arial,sans-serif; --mono:"IBM Plex Mono",ui-monospace,Menlo,monospace;
  font:400 15px/1.55 "Arimo","Liberation Sans",Arial,sans-serif; color:var(--tinta); background:#fff; display:flex; flex-direction:column; gap:16px;
  padding:16px; border:1px solid var(--fila); border-radius:10px; margin:1.25rem 0; }
.md *{ box-sizing:border-box; min-width:0; } .md p{ margin:0; }
.md-cab{ display:flex; justify-content:space-between; align-items:baseline; gap:10px; flex-wrap:wrap; }
.md-tit{ font:700 18px/1.2 var(--titulo); }
.md-etq{ font:600 10.5px/1 var(--titulo); letter-spacing:.1em; text-transform:uppercase; color:var(--acento); border:1.5px solid var(--acento); border-radius:6px; padding:5px 8px; }
.md-idea{ border-left:4px solid var(--acento); padding:2px 0 2px 12px; color:#333; }
.md button{ cursor:pointer; color:var(--tinta); background:#fff; font:600 14px/1.2 var(--titulo); min-height:44px; padding:6px 14px; border:2px solid var(--tinta); border-radius:8px; }
.md button:focus-visible{ outline:3px solid var(--acento); outline-offset:2px; }
.md-series, .md-rayas{ display:flex; flex-wrap:wrap; gap:10px; }
.md-series button[aria-pressed=true]{ background:var(--acento); border-color:var(--acento); color:#fff; }
.md-rayas button{ min-height:40px; font-size:13px; display:inline-flex; align-items:center; gap:8px; }
.md-rayas button i{ width:4px; height:18px; border-radius:2px; }
.md-rayas button[aria-pressed=false]{ color:var(--banda); border-color:var(--fila); } .md-rayas button[aria-pressed=false] i{ opacity:.3; }
.md-caja{ border:2px solid var(--tinta); }
.md-barra{ background:var(--tinta); color:#fff; padding:6px 12px; font:600 10.5px/1.2 var(--titulo); letter-spacing:.12em; text-transform:uppercase; display:flex; justify-content:space-between; gap:8px; flex-wrap:wrap; }
.md svg{ display:block; width:100%; height:auto; }
.md-datos{ display:grid; grid-template-columns:repeat(auto-fit,minmax(120px,1fr)); border-top:1px solid var(--fila); }
.md-datos p{ padding:8px 12px; border-right:1px solid var(--fila); font:600 15px/1.3 var(--mono); }
.md-datos p span{ display:block; font:600 10px/1.4 var(--titulo); letter-spacing:.08em; text-transform:uppercase; color:var(--banda); }
.md-narr{ min-height:4.4em; padding:10px 12px; background:var(--suave); border-left:4px solid var(--acento); }
.md-pie{ font-size:12.5px; color:var(--banda); }
`;
const esc = s => String(s).replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
const COLOR = { minimo: "#2D5A48", mediana: "#1E4A6B", media: "#B8862B" };
const NOMBRE = { minimo: "mínimo", mediana: "mediana", media: "media" };
// 17336 → «17,3 µs»
function tiempo(ns) {
  const [d, u] = ns >= 1e6 ? [ns / 1e6, "ms"] : ns >= 1e3 ? [ns / 1e3, "µs"] : [ns, "ns"];
  return (d >= 100 ? Math.round(d).toString() : d.toFixed(1).replace(".", ",")) + " " + u;
}

function render({ model, el }) {
  const C = model.get("config") || {}, archivo = model.get("archivo");
  el.innerHTML = '<p style="font:500 13px/1.4 sans-serif;color:#6B6B6B;margin:0;padding:12px 0">Cargando las medidas…</p>';
  return fetch(new URL("../" + archivo, import.meta.url))
    .then(r => { if (!r.ok) throw new Error(r.status); return r.json(); })
    .then(D => { el.innerHTML = ""; dibuja(el, C, D); })
    .catch(() => { el.textContent = "No se han podido cargar las medidas (" + archivo + ")."; });
}

function dibuja(el, C, D) {
  el.innerHTML = "<style>" + ESTILOS + '</style><div class="md"><div class="md-cab"><p class="md-tit">' + esc(C.titulo) + '</p><span class="md-etq">' + esc(C.etiqueta) + '</span></div><p class="md-idea">' + esc(C.idea) +
    '</p><div class="md-series"></div><div class="md-caja"><div class="md-barra"><span class="md-cuantas"></span><span>cuánto ha tardado</span></div><div class="md-dibujo"></div><div class="md-datos"></div></div>' +
    '<div class="md-rayas"></div><p class="md-narr" aria-live="polite"></p><p class="md-pie"></p></div>';
  const q = s => el.querySelector(s);
  const series = D.series.map(s => {
    const v = s.valores.slice().sort((a, b) => a - b), n = v.length;
    return { nombre: s.nombre, v, n, minimo: v[0], mediana: n % 2 ? v[(n - 1) / 2] : (v[n / 2 - 1] + v[n / 2]) / 2, media: v.reduce((a, b) => a + b, 0) / n, maximo: v[n - 1] };
  });
  // la misma escala para todas las series, para poder compararlas: hasta donde cae el 98 % de las medidas de la más lenta
  const tope = Math.max(...series.map(s => s.v[Math.floor(s.n * 0.98)])) * 1.08, suelo = Math.min(...series.map(s => s.minimo)) * 0.92;
  let k = 0;
  const encendidas = new Set(C.rayas || ["mediana"]);
  q(".md-pie").textContent = "Medido en un " + D.procesador + ", con " + D.rust.replace(/ \(.*/, "") + ", el " + D.fecha.split("-").reverse().join("·") + ". En tu ordenador saldrán otros números.";
  function pinta() {
    const S = series[k], W = 640, H = 230, izq = 8, der = 8, arr = 30, abj = 34, cajas = 40;
    const x = ns => izq + (Math.min(ns, tope) - suelo) / (tope - suelo) * (W - izq - der);
    const cuenta = new Array(cajas).fill(0);
    let fuera = 0;
    S.v.forEach(ns => { if (ns > tope) fuera++; else cuenta[Math.min(cajas - 1, Math.floor((ns - suelo) / (tope - suelo) * cajas))]++; });
    const alto = Math.max(...cuenta, fuera, 1), y = c => H - abj - c / alto * (H - abj - arr), ancho = (W - izq - der) / cajas;
    let svg = '<svg viewBox="0 0 ' + W + " " + H + '" role="img" aria-label="Histograma de ' + S.n + ' medidas: ' + esc(S.nombre) + '">';
    cuenta.forEach((c, i) => { if (c) svg += '<rect x="' + (izq + i * ancho + 1) + '" y="' + y(c) + '" width="' + (ancho - 2) + '" height="' + (H - abj - y(c)) + '" fill="#7A1F36" opacity=".8"/>'; });
    svg += '<line x1="' + izq + '" x2="' + (W - der) + '" y1="' + (H - abj) + '" y2="' + (H - abj) + '" stroke="#111"/>';
    [suelo, (suelo + tope) / 2, tope].forEach((t, i) => { svg += '<text x="' + x(t) + '" y="' + (H - abj + 18) + '" font-size="12" font-family="IBM Plex Mono,monospace" fill="#6B6B6B" text-anchor="' + ["start", "middle", "end"][i] + '">' + tiempo(t) + "</text>"; });
    if (fuera) svg += '<text x="' + (W - der) + '" y="' + (arr - 12) + '" font-size="12.5" font-family="Arimo,Arial,sans-serif" fill="#7A1F36" text-anchor="end" font-weight="700">' + fuera + (fuera === 1 ? " más, fuera del dibujo →" : " más, fuera del dibujo →") + "</text>";
    let fila = 0;
    ["minimo", "mediana", "media"].filter(r => encendidas.has(r)).forEach(r => {
      const sale = S[r] > tope, px = sale ? W - der - 2 : x(S[r]);
      svg += '<line x1="' + px + '" x2="' + px + '" y1="' + (arr - 6 + fila * 0) + '" y2="' + (H - abj) + '" stroke="' + COLOR[r] + '" stroke-width="3"' + (sale ? ' stroke-dasharray="5 4"' : "") + "/>";
      svg += '<text x="' + (px > W / 2 ? px - 6 : px + 6) + '" y="' + (arr + 8 + fila * 16) + '" font-size="12.5" font-weight="700" font-family="Arimo,Arial,sans-serif" fill="' + COLOR[r] + '" text-anchor="' + (px > W / 2 ? "end" : "start") + '">' + NOMBRE[r] + (sale ? " (" + tiempo(S[r]) + ", más allá)" : "") + "</text>";
      fila++;
    });
    q(".md-dibujo").innerHTML = svg + "</svg>";
    q(".md-cuantas").textContent = S.n + " medidas";
    q(".md-datos").innerHTML = [["mínimo", S.minimo], ["mediana", S.mediana], ["media", S.media], ["máximo", S.maximo]].map(([n, v]) => "<p><span>" + n + "</span>" + tiempo(v) + "</p>").join("");
    q(".md-series").innerHTML = series.map((s, i) => '<button data-i="' + i + '" aria-pressed="' + (i === k) + '">' + esc(s.nombre) + "</button>").join("");
    q(".md-rayas").innerHTML = ["minimo", "mediana", "media"].map(r => '<button data-r="' + r + '" aria-pressed="' + encendidas.has(r) + '"><i style="background:' + COLOR[r] + '"></i>' + NOMBRE[r] + "</button>").join("");
    q(".md-narr").innerHTML = ((C.notas || {})[S.nombre] || "").replace(/`([^`]+)`/g, "<code>$1</code>");
    q(".md-series").querySelectorAll("button").forEach(b => { b.onclick = () => { k = +b.dataset.i; pinta(); q('.md-series [data-i="' + k + '"]').focus({ preventScroll: true }); }; });
    q(".md-rayas").querySelectorAll("button").forEach(b => { b.onclick = () => { const r = b.dataset.r; encendidas.has(r) ? encendidas.delete(r) : encendidas.add(r); pinta(); q('.md-rayas [data-r="' + r + '"]').focus({ preventScroll: true }); }; });
  }
  pinta();
}

export default { render };
