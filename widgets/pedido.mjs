// pedido.mjs · ¿qué versión traerá Cargo? (AC Institut · anywidget, capítulo 22)
// Enseña lo que pide Cargo.toml y las versiones que hay en la estantería. El lector señala la que cree
// que traerá Cargo, y el visualizador dice cuáles valían y cuál elige (la más nueva de las que valen).
// Las que valen vienen en la configuración: son las que da el paquete semver, el mismo que usa Cargo
// (comprobaciones/22-modulos-v).
const ESTILOS = `
.pd{ --acento:#7A1F36; --tinta:#111; --fila:#D4D4D4; --banda:#6B6B6B; --si:#2D5A48; --sisuave:#E6EFEA;
  font:400 15px/1.55 "Arimo","Liberation Sans",Arial,sans-serif; color:var(--tinta); background:#fff; display:flex; flex-direction:column; gap:16px;
  padding:16px; border:1px solid var(--fila); border-radius:10px; margin:1.25rem 0; }
.pd *{ box-sizing:border-box; min-width:0; } .pd p{ margin:0; }
.pd-cab{ display:flex; justify-content:space-between; align-items:baseline; gap:10px; flex-wrap:wrap; }
.pd-tit{ font:700 18px/1.2 "Montserrat",Arial,sans-serif; }
.pd-etq{ font:600 10.5px/1 "Montserrat",Arial,sans-serif; letter-spacing:.1em; text-transform:uppercase; color:var(--acento); border:1.5px solid var(--acento); border-radius:6px; padding:5px 8px; }
.pd-idea{ border-left:4px solid var(--acento); padding:2px 0 2px 12px; color:#333; }
.pd-caja{ border:2px solid var(--tinta); }
.pd-barra{ background:var(--acento); color:#fff; padding:6px 12px; font:600 10.5px/1.2 "Montserrat",Arial,sans-serif; letter-spacing:.12em; text-transform:uppercase; }
.pd-barra.negro{ background:var(--tinta); }
.pd-dentro{ padding:14px 12px; display:flex; flex-wrap:wrap; gap:10px; }
.pd button{ font:600 15px/1 "IBM Plex Mono",ui-monospace,Menlo,monospace; min-height:44px; padding:0 14px; border:2px solid var(--tinta); border-radius:8px; background:#fff; color:var(--tinta); cursor:pointer; }
.pd button:focus-visible{ outline:3px solid var(--acento); outline-offset:2px; }
.pd-pide button[aria-pressed=true]{ background:var(--acento); border-color:var(--acento); color:#fff; }
.pd-hay button{ display:flex; flex-direction:column; align-items:center; justify-content:center; gap:5px; min-height:60px; min-width:84px; }
.pd-hay button i{ font:600 10px/1 "Montserrat",Arial,sans-serif; letter-spacing:.06em; text-transform:uppercase; }
.pd-hay button.no{ border-color:var(--fila); color:var(--banda); } .pd-hay button.no span{ text-decoration:line-through; }
.pd-hay button.vale{ border-color:var(--si); background:var(--sisuave); color:var(--si); }
.pd-hay button.esta{ border-color:var(--si); background:var(--si); color:#fff; }
.pd-hay button.tuya{ box-shadow:0 0 0 3px #fff, 0 0 0 5px var(--acento); }
.pd-narr{ background:#F6F0EE; border-left:4px solid var(--acento); padding:12px; min-height:4.6em; }
.pd-narr code{ font:600 13.5px/1.3 "IBM Plex Mono",ui-monospace,monospace; background:#fff; padding:2px 5px; border-radius:4px; color:var(--tinta); }
`;
const esc = s => String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;");

function render({ model, el }) {
  const C = model.get("config");
  let n = 0, mia = null;
  el.innerHTML = "<style>" + ESTILOS + '</style><div class="pd"><div class="pd-cab"><span class="pd-tit">' + esc(C.titulo) + '</span><span class="pd-etq">' + esc(C.etiqueta) + "</span></div>" +
    '<p class="pd-idea">' + esc(C.idea) + '</p><div class="pd-caja"><div class="pd-barra">Lo que pide Cargo.toml</div><div class="pd-dentro pd-pide"></div></div>' +
    '<div class="pd-caja"><div class="pd-barra negro">Lo que hay en la estantería</div><div class="pd-dentro pd-hay"></div></div><p class="pd-narr" aria-live="polite"></p></div>';
  const q = s => el.querySelector(s);
  function pinta() {
    const P = C.pedidos[n], hay = P.hay || C.hay, trae = P.valen[P.valen.length - 1];
    q(".pd-pide").innerHTML = C.pedidos.map((p, i) => '<button data-i="' + i + '" aria-pressed="' + (i === n) + '">"' + esc(p.pide) + '"</button>').join("");
    q(".pd-hay").innerHTML = hay.map(v => {
      const cl = !mia ? "" : v === trae ? "esta" : P.valen.includes(v) ? "vale" : "no";
      return '<button data-v="' + esc(v) + '" class="' + cl + (v === mia ? " tuya" : "") + '"><span>' + esc(v) + "</span>" + (mia ? "<i>" + { esta: "la trae", vale: "valdría", no: "no vale" }[cl] + "</i>" : "") + "</button>";
    }).join("");
    q(".pd-narr").innerHTML = !mia ? "¿Cuál traerá Cargo? Señálala." : (mia === trae ? "<b>Esa es.</b> " : "Trae la <code>" + esc(trae) + "</code>. ") + P.nota;
    q(".pd-pide").querySelectorAll("button").forEach(b => { b.onclick = () => { n = +b.dataset.i; mia = null; pinta(); }; });
    q(".pd-hay").querySelectorAll("button").forEach(b => { b.onclick = () => { mia = b.dataset.v; pinta(); }; });
  }
  pinta();
}
export default { render };
