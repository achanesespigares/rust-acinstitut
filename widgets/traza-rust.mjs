// traza-rust.mjs · el visualizador de Rust (AC Institut · anywidget)
// Enseña un programa de Rust línea a línea, con la memoria a la vista (la pila y el montón) y, sobre
// todo, de quién es cada dato: qué variable es su dueña, cuál lo ha perdido y cuál lo tiene prestado.
// Si el programa no compila, recorre el razonamiento del compilador, marca a marca, sobre el código.
// Todo sale de datos/trazas/NOMBRE.json, que escribe herramientas/trazar.py con rustc y gdb:
// el visualizador no calcula nada, solo lo cuenta.
const ESTILOS = `
.tc{ --acento:#7A1F36; --suave:#F6F0EE; --oscuro:#5A1628; --banda:#6B6B6B; --filete:#9A9A9A; --fila:#D4D4D4;
  --fondo:#F4F4F4; --sub:#333; --tinta:#111; --si:#2D5A48; --sisuave:#E6EFEA; --monton:#1E4A6B; --montonsuave:#E8EFF5;
  --titulo:"Montserrat","Helvetica Neue",Arial,sans-serif; --texto:"Arimo","Liberation Sans",Arial,sans-serif;
  --mono:"IBM Plex Mono",ui-monospace,Menlo,monospace;
  font:400 15px/1.55 var(--texto); color:var(--tinta); background:#fff; display:flex; flex-direction:column; gap:16px;
  padding:16px; border:1px solid var(--fila); border-radius:10px; margin:1.25rem 0; }
.tc *{ box-sizing:border-box; min-width:0; }
.tc p{ margin:0; }
.tc-cab{ display:flex; justify-content:space-between; align-items:baseline; gap:10px; flex-wrap:wrap; }
.tc-tit{ font:700 18px/1.2 var(--titulo); }
.tc-etq{ font:600 10.5px/1 var(--titulo); letter-spacing:.1em; text-transform:uppercase; color:var(--acento);
  border:1.5px solid var(--acento); border-radius:6px; padding:5px 8px; }
.tc-idea{ border-left:4px solid var(--acento); padding:2px 0 2px 12px; color:var(--sub); }
.tc-caja{ border:2px solid var(--tinta); background:#fff; }
.tc-barra{ background:var(--acento); color:#fff; padding:6px 12px; font:600 10.5px/1.2 var(--titulo); letter-spacing:.12em;
  text-transform:uppercase; display:flex; justify-content:space-between; gap:2px 8px; flex-wrap:wrap; }
.tc-barra.negro{ background:var(--tinta); }
.tc-barra.azul{ background:var(--monton); }
pre.tc-codigo{ margin:0; font:400 14px/1.85 var(--mono); overflow-x:auto; background:var(--fondo); padding:6px 0; border:0; }
.tc .ln{ display:flex; align-items:center; white-space:pre; padding-right:12px; border-left:4px solid transparent; min-width:max-content; }
.tc .ln .fl{ width:20px; flex:none; text-align:center; font-size:11px; color:transparent; }
.tc .ln .no{ width:2.4ch; flex:none; text-align:right; color:var(--filete); margin-right:12px; }
.tc .ln .vd{ flex:none; display:flex; align-self:stretch; margin-right:10px; }
.tc .ln .vd i{ width:8px; margin-right:6px; }
.tc .vd i.dato, .tc-vidas i.dato{ background:var(--monton); } .tc .vd i.pres, .tc-vidas i.pres{ background:#C9982F; }
.tc .vd i.mal, .tc-vidas i.mal{ background:repeating-linear-gradient(45deg, #A3152E 0 4px, #F3C9D1 4px 8px); }
.tc .vd i.ini{ border-radius:4px 4px 0 0; margin-top:6px; } .tc .vd i.ult{ border-radius:0 0 4px 4px; margin-bottom:6px; } .tc .vd i.ini.ult{ border-radius:4px; }
.tc-vidas{ display:flex; flex-wrap:wrap; gap:4px 18px; padding:8px 12px; border-bottom:1px solid var(--fila); font-size:13.5px; color:var(--sub); }
.tc-vidas[hidden]{ display:none; }
.tc-vidas span{ display:inline-flex; align-items:center; gap:7px; } .tc-vidas i{ width:8px; height:16px; border-radius:4px; flex:none; }
.tc-vidas code{ font:600 13px/1.3 var(--mono); color:var(--tinta); background:none; padding:0; }
.tc .ln.activa{ border-left-color:var(--acento); background:#F2DDE2; }
.tc .ln.activa .fl{ color:var(--acento); }
.tc .ln.error{ background:#F3E3E6; border-left-color:var(--acento); }
.tc .ln.aviso{ background:#FBF0D5; border-left-color:#B8862B; }
.tc .kw{ color:var(--acento); font-weight:600; } .tc .ty{ color:var(--oscuro); } .tc .str{ color:#4A5A2A; }
.tc .num{ color:#1E4A6B; } .tc .com{ color:var(--filete); font-style:italic; } .tc .pp{ color:#7A5A1F; }
pre.tc-term{ margin:0; padding:10px 12px; font:400 13px/1.4 var(--mono); background:#1B1B1B; color:#EDEDED; overflow-x:auto; min-height:3em; white-space:pre; }
pre.tc-term .prompt{ color:#9A9A9A; } pre.tc-term .err{ color:#F2A7B6; } pre.tc-term .avi{ color:#F2D38A; }
pre.tc-term .fin{ color:#9A9A9A; font-style:italic; } pre.tc-term .nuevo{ background:#3A4A40; }
pre.tc-term .lee{ color:#F2D38A; }
.tc-mem{ display:flex; flex-direction:column; gap:12px; padding:12px; }
.tc-sec{ font:700 11px/1 var(--titulo); letter-spacing:.1em; text-transform:uppercase; color:var(--banda); }
.tc-marco{ border:2px solid var(--acento); border-radius:6px; overflow:hidden; }
.tc-marco.viejo{ border-color:var(--fila); }
.tc-marco-cab{ background:var(--acento); color:#fff; font:600 12.5px/1.2 var(--mono); padding:5px 10px; display:flex; justify-content:space-between; gap:8px; flex-wrap:wrap; }
.tc-marco.viejo .tc-marco-cab{ background:var(--fondo); color:var(--banda); }
.tc-hilos{ display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,250px),1fr)); gap:12px; align-items:start; }
.tc-hilo{ border:2px solid var(--fila); border-radius:8px; padding:10px; display:flex; flex-direction:column; gap:8px; }
.tc-hilo.corre{ border-color:var(--acento); background:var(--suave); }
.tc-hilo-cab{ display:flex; justify-content:space-between; align-items:center; gap:4px 8px; flex-wrap:wrap; font:700 12.5px/1.2 var(--titulo); color:var(--tinta); }
.tc-hilo-cab i{ font:600 10px/1 var(--titulo); letter-spacing:.05em; text-transform:uppercase; padding:4px 6px; border-radius:4px; background:var(--fondo); color:var(--banda); }
.tc-hilo.corre .tc-hilo-cab i{ background:var(--acento); color:#fff; } .tc-hilo.espera .tc-hilo-cab i{ background:#FBF0D5; color:#7A5200; }
.tc .ln .fl.otro{ color:#8A5A00; font:600 10.5px/1 var(--titulo); }
.tc.multi .ln .fl{ width:30px; white-space:nowrap; } .tc.multi .ln.activa .fl{ font-size:10.5px; font-weight:700; }
.tc-canal{ border:2px solid #C9982F; border-radius:6px; overflow:hidden; } .tc-canal b{ display:flex; justify-content:space-between; gap:8px; flex-wrap:wrap; background:#C9982F; color:#1B1200; font:600 12.5px/1.2 var(--mono); padding:5px 10px; }
.tc-canal p{ display:flex; flex-wrap:wrap; gap:6px; padding:8px 10px; } .tc-canal p span{ border:1px solid var(--fila); border-radius:4px; background:#fff; padding:2px 8px; font:600 13px/1.5 var(--mono); }
.tc-var{ padding:7px 10px; border-top:1px solid var(--fila); display:flex; flex-direction:column; gap:2px; }
.tc-var:first-of-type{ border-top:0; }
.tc-var .l1{ display:flex; flex-wrap:wrap; gap:2px 10px; align-items:baseline; font:500 14px/1.35 var(--mono); }
.tc-var .ty{ color:var(--banda); font-weight:400; }
.tc-var .nm{ font-weight:700; }
.tc-var .vl{ font-weight:700; color:var(--tinta); }
.tc-var .l2{ font:400 12px/1.4 var(--mono); color:var(--banda); display:flex; flex-wrap:wrap; gap:2px 10px; }
.tc-var .exacto{ flex-basis:100%; color:var(--oscuro); }
.tc-var .bytes span{ display:inline-block; padding:0 2px; border:1px solid var(--fila); border-radius:2px; margin-right:2px; background:#fff; }
.tc-var .bytes span.tz{ background:#F0D9DD; border-color:var(--acento); }
.tc .bytes span.nada{ border-style:dashed !important; color:var(--filete); }
.tc-el.tz{ background:#F7ECEE; }
.tc-elems{ display:flex; flex-direction:column; gap:1px; margin-top:4px; border-left:2px solid var(--fila); padding-left:8px; }
.tc-el{ display:flex; flex-wrap:wrap; gap:0 10px; align-items:baseline; font:400 12.5px/1.5 var(--mono); }
.tc-el .ix{ color:var(--banda); min-width:3ch; }
.tc-el .vl{ font-weight:700; min-width:3ch; }
.tc-el .dir{ color:var(--banda); font-size:11.5px; }
.tc-el .off{ color:var(--banda); font-size:11.5px; min-width:3.5ch; }
.tc-campos .tc-el .ix{ min-width:7ch; }
.tc-el.relleno{ color:var(--banda); font-style:italic; }
.tc-el.relleno .vl{ font-weight:400; }
.tc-el.relleno .bytes span{ border-style:dashed; color:var(--filete); }
.tc-el.cambia{ background:var(--sisuave); }
.tc-el.cambia .vl{ color:var(--si); }
.tc-var.cambia{ background:var(--sisuave); }
.tc-var.cambia .vl{ color:var(--si); }
.tc-var.nueva{ background:var(--sisuave); }
.tc-var.sinvalor .vl{ color:var(--banda); font-weight:400; }
.tc-var.antes{ opacity:.45; }
.tc-var .nota{ font:600 10px/1 var(--titulo); letter-spacing:.06em; text-transform:uppercase; color:var(--banda); border:1px dashed var(--filete); border-radius:3px; padding:2px 4px; }
.tc .ptr{ color:var(--acento); font-weight:700; }
.tc .ptr.mon{ color:var(--monton); }
.tc .ptr.mal{ color:#8A5A00; }
.tc-bloque{ border:2px solid var(--monton); border-radius:6px; overflow:hidden; }
.tc-bloque.libre{ border-style:dashed; border-color:var(--filete); }
.tc-bloque-cab{ background:var(--monton); color:#fff; font:600 12.5px/1.2 var(--mono); padding:5px 10px; display:flex; justify-content:space-between; gap:8px; flex-wrap:wrap; }
.tc-bloque.libre .tc-bloque-cab{ background:var(--fondo); color:var(--banda); text-decoration:line-through; }
.tc-bloque.nuevo{ box-shadow:0 0 0 3px var(--montonsuave); }
.tc-bloque.perdido{ border-color:#B8862B; }
.tc-bloque.perdido .tc-bloque-cab{ background:#8A5A00; }
.tc-vacio{ font-size:14px; color:var(--banda); font-style:italic; }
.tc-narr{ min-height:4.4em; padding:10px 12px; background:var(--suave); border-left:4px solid var(--acento); }
.tc-narr code{ font:500 13px/1 var(--mono); background:#fff; padding:2px 5px; border-radius:4px; }
.tc-narr.error{ background:#F3E3E6; }
.tc-mandos{ display:flex; gap:8px; flex-wrap:wrap; align-items:center; }
.tc-mandos button{ font:600 14px/1 var(--titulo); min-height:40px; padding:0 14px; border:2px solid var(--tinta); background:#fff; color:var(--tinta); border-radius:6px; cursor:pointer; }
.tc-mandos button.pri{ background:var(--acento); border-color:var(--acento); color:#fff; }
.tc-mandos button:disabled{ opacity:.4; cursor:default; }
.tc-mandos button:focus-visible{ outline:3px solid var(--acento); outline-offset:2px; }
.tc-cuenta{ font:500 12.5px/1 var(--mono); color:var(--banda); margin-left:auto; }
.tc .ln.marca{ color:var(--banda); line-height:1.45; } .tc .ln.marca.pral{ color:var(--acento); font-weight:600; }
.tc .ln.marca .etq{ font-style:italic; } .tc .ln.marca.ahora{ background:#F9EEF0; }
.tc-var.movida .nm, .tc-var.movida .ty{ text-decoration:line-through; color:var(--filete); }
.tc-var.movida{ background:#FAFAFA; } .tc-var.movida .l2{ color:var(--filete); }
.tc-var.movida .nota{ color:#8A5A00; border-color:#B8862B; }
.tc-elems .ix{ min-width:8.5ch !important; } .tc-mapa .ix{ min-width:10ch !important; } .tc-mapa .tc-vacio{ font-size:12.5px; font-weight:400; } .tc-elems .ptr{ font-weight:700; } .tc-futuro .ix{ min-width:13ch !important; } .tc-el .nota{ font:600 10px/1 var(--titulo); letter-spacing:.06em; text-transform:uppercase; color:var(--banda); border:1px dashed var(--filete); border-radius:3px; padding:2px 4px; }
`;

const PLANTILLA = `
<div class="tc-cab"><p class="tc-tit"></p><span class="tc-etq"></span></div>
<p class="tc-idea"></p>
<div class="tc-caja"><div class="tc-barra"><span>Programa</span><span class="tc-donde"></span></div><div class="tc-vidas" hidden></div><pre class="tc-codigo"></pre></div>
<div class="tc-caja tc-caja-mem"><div class="tc-barra negro"><span>Memoria</span><span class="tc-mem-tam"></span></div><div class="tc-mem"></div></div>
<p class="tc-narr" aria-live="polite"></p>
<div class="tc-caja"><div class="tc-barra negro"><span>Terminal</span><span class="tc-quien">rustc y el programa</span></div><pre class="tc-term"></pre></div>
<div class="tc-mandos"><button class="atras" aria-label="Paso atrás">◀</button><button class="pri paso">Paso ▶</button>
  <button class="repro">Reproducir</button><button class="reini">Reiniciar</button><span class="tc-cuenta"></span></div>
`;

const PALABRAS = new Set(("as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self " +
  "static struct super trait true type unsafe use where while").split(" "));
const TIPOS = new Set("i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize f32 f64 bool char str String Vec Option Result Box Rc RefCell HashMap Arc Mutex MutexGuard JoinHandle Sender Receiver Pin Poll Future Waker Context".split(" "));
const SENALES = {
  SIGSEGV: " (violación de segmento): ha intentado usar una dirección de memoria que no es suya.",
  SIGABRT: " (abortar): el propio programa ha pedido pararse.",
};
const esc = s => String(s).replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
const hex = n => "0x" + Number(n).toString(16);

// los mensajes de rustc salen en inglés, como en el ordenador del lector; al lado de cada marca
// del código va su traducción. Lo que no está aquí se traduce en cada capítulo (config.traduce)
const TRADUCE = [
  [/^alloc\d+ was allocated here$/, "aquí se pidió el trastero"],
  [/^alloc\d+ was deallocated here$/, "aquí se devolvió"],
  [/^Undefined Behavior occurred here$/, "y aquí se usa, cuando ya no es nuestro"],
  [/^memory access failed: alloc\d+ has been freed, so this pointer is dangling$/, "la dirección es de un trastero que ya se ha devuelto"],
  [/^value moved here$/, "aquí se mueve el valor"],
  [/^value moved here, in previous iteration of loop$/, "aquí se mueve el valor, en la vuelta anterior del bucle"],
  [/^inside of this loop$/, "dentro de este bucle"],
  [/^value borrowed here after move$/, "aquí se quiere leer, cuando ya se ha movido"],
  [/^value used here after move$/, "aquí se usa, cuando ya se ha movido"],
  [/^move occurs because (`.*`) has type (`.*`), which does not implement the `Copy` trait$/, "$1 es de tipo $2, que no se copia: se mueve"],
  [/^mutable borrow occurs here$/, "aquí se pide prestado para cambiarlo"],
  [/^immutable borrow occurs here$/, "aquí se presta para leerlo"],
  [/^first mutable borrow occurs here$/, "aquí se presta para cambiarlo"],
  [/^second mutable borrow occurs here$/, "aquí se pide prestado otra vez para cambiarlo"],
  [/^(?:immutable borrow|mutable borrow|first borrow|borrow) later used here$/, "y aquí todavía se usa lo prestado"],
  [/^borrowed value does not live long enough$/, "lo prestado no vive lo suficiente"],
  [/^(`.*`) dropped here while still borrowed$/, "aquí desaparece $1, y todavía está prestado"],
  [/^(`.*`) does not live long enough$/, "$1 no vive lo suficiente"],
  [/^(`.*`) is a `&` reference, so it cannot be borrowed as mutable$/, "$1 es un préstamo para mirar, y no sirve para cambiar"],
  [/^cannot borrow (`.*`) as mutable because it is also borrowed as immutable$/, "no se puede prestar $1 para cambiarlo, porque ya está prestado para mirarlo"],
  [/^cannot borrow (`.*`) as immutable because it is also borrowed as mutable$/, "no se puede prestar $1 para mirarlo, porque ya está prestado para cambiarlo"],
  [/^cannot borrow (`.*`) as mutable more than once at a time$/, "no se puede prestar $1 dos veces a la vez para cambiarlo"],
  [/^cannot borrow `.*` as mutable, as it is behind a `&` reference$/, "no se puede cambiar lo que se ha prestado solo para mirar"],
  [/^cannot borrow (`.*`) as mutable, as it is not declared as mutable$/, "no se puede prestar $1 para cambiarlo: es una placa, le falta `mut`"],
  [/^cannot borrow as mutable$/, "no se puede prestar para cambiarlo"],
  [/^borrow of (`.*`) occurs here$/, "aquí se presta $1"],
  [/^move out of (`.*`) occurs here$/, "aquí se mueve $1"],
  [/^cannot move out of (`.*`) because it is borrowed$/, "no se puede mover $1 mientras está prestado"],
  [/^missing lifetime specifier$/, "falta decir el tiempo de vida"],
  [/^expected named lifetime parameter$/, "aquí falta el nombre de un tiempo de vida"],
  [/^lifetime (`.*`) required$/, "aquí hace falta el tiempo de vida $1"],
  [/^explicit lifetime required in the type of (`.*`)$/, "falta decir el tiempo de vida de $1"],
  [/^returns a reference to data owned by the current function$/, "devuelve un préstamo de algo que es de esta función"],
  [/^cannot return reference to local variable (`.*`)$/, "no se puede devolver un préstamo de $1, que desaparece al terminar la función"],
  [/^binding (`.*`) declared here$/, "aquí se declara $1"],
  [/^no implementation for (`.*`)$/, "no se sabe hacer $1"],
  [/^cannot find (?:macro|function|value) .*$/, ""],
  [/^borrow of moved value: (`.*`)$/, "se quiere leer $1, que ya se ha movido"],
  [/^use of moved value$/, "se quiere usar un valor que ya se ha movido"],
  [/^use of moved value: (`.*`)$/, "se quiere usar $1, que ya se ha movido"],
  [/^(`.*`) is borrowed here$/, "aquí se presta $1"],
  [/^(`.*`) is assigned to here but it was already borrowed$/, "aquí se quiere dar otro valor a $1, que está prestado"],
  [/^cannot assign to (`.*`) because it is borrowed$/, "no se puede cambiar $1 mientras está prestado"],
  [/^borrow occurs due to use in closure$/, "la closure lo necesita: por eso lo pide prestado"],
  [/^(?:first|second) borrow occurs due to use of (`.*`) in closure$/, "la closure necesita $1: por eso lo pide prestado"],
  [/^borrow occurs due to use of (`.*`) in closure$/, "la closure necesita $1: por eso lo pide prestado"],
  [/^variable moved due to use in closure$/, "la closure se lleva esta variable"],
  [/^value moved into closure here$/, "aquí se mueve el valor: se lo lleva la closure"],
  [/^first assignment to (`.*`)$/, "aquí recibe $1 su primer valor"],
  [/^cannot assign twice to immutable variable(?: `.*`)?$/, "no se le puede dar otro valor: esta variable no puede cambiar"],
  [/^literal out of range for (`.*`)$/, "ese número no cabe en un $1"],
  [/^expected because of this$/, "por esto se sabe qué tipo toca"],
  [/^expected `&str`, found integer$/, "se esperaba un texto, y hay un entero"],
  [/^`if` and `else` have incompatible types$/, "las dos ramas no dan el mismo tipo"],
  [/^implicitly returns `\(\)` as its body has no tail or `return` expression$/, "no devuelve nada, porque no acaba en una expresión sin punto y coma ni tiene un `return`"],
  [/^arguments to this function are incorrect$/, "lo que se le da a esta función no es lo que pide"],
  [/^expected `i32`, found floating-point number$/, "se esperaba un `i32`, y hay un número con decimales"],
  [/^expected `(.*)`, found `\(\)`$/, "se esperaba un `$1`, y no hay nada"],
  [/^expected (`.*`), found (`.*`)$/, "se esperaba $1, y hay $2"],
  [/^expected due to this value$/, "por este valor se sabe qué tipo toca"],
  [/^expected due to this$/, "por esto se sabe qué tipo toca"],
  [/^expected integer, found floating-point number$/, "se esperaba un entero, y hay un número con decimales"],
  [/^mismatched types$/, "los tipos no coinciden"],
  [/^the `\?` operator can only be used in a function that returns `Result` or `Option`.*$/, "el `?` solo sirve en una función que devuelva un `Result` o un `Option`"],
  [/^cannot use the `\?` operator in a function that returns (`.*`)$/, "esta función devuelve un $1: no tiene cómo devolver el fallo"],
  [/^this function should return `Result` or `Option` to accept `\?`$/, "esta función tendría que devolver un `Result` o un `Option`"],
  [/^this for loop borrows (`.*`) immutably, preventing mutation within its body$/, "este `for` tiene prestado $1 para mirarlo, y mientras dure no se puede cambiar"],
  [/^cannot move out of index of (`.*`)$/, "no se puede sacar nada de un $1 con los corchetes"],
  [/^move occurs because value has type (`.*`), which does not implement the `Copy` trait$/, "lo que hay ahí es de tipo $1, que no se copia: habría que moverlo"],
  [/^unsatisfied trait bound$/, "a esto le falta un trait"],
  [/^the trait bound `(.*): (.*)` is not satisfied$/, "`$1` no tiene el trait `$2`"],
  [/^the trait (`.*`) is not implemented for `\{float\}`$/, "los números con decimales no tienen el trait $1"],
  [/^the trait (`.*`) is not implemented for (`.*`)$/, "a $2 le falta el trait $1"],
  [/^required by a bound introduced by this call$/, "lo pide la función a la que se llama aquí"],
  [/^non-exhaustive patterns: (`.*`) not covered$/, "el `match` no está completo: nadie se ocupa de $1"],
  [/^patterns? (`.*`) not covered$/, "falta el caso $1"],
  [/^unknown field$/, "aquí no hay ningún campo con ese nombre"],
  [/^no field (`.*`) on type (`.*`)$/, "un $2 no tiene ningún campo $1"],
  [/^recursive without indirection$/, "se contiene a sí mismo, sin nada de por medio"],
  [/^recursive type (`.*`) has infinite size$/, "$1 ocuparía un sitio infinito"],
  [/^value partially moved here$/, "aquí se mueve lo que lleva dentro"],
  [/^value (?:borrowed|used) here after partial move$/, "aquí se quiere usar, cuando lo de dentro ya se ha movido"],
  [/^(?:borrow|use) of partially moved value: (`.*`)$/, "se quiere usar $1, y lo que llevaba dentro ya se ha movido"],
  [/^may outlive borrowed value (`.*`)$/, "podría seguir viva cuando $1 ya no exista"],
  [/^closure may outlive the current function, but it borrows (`.*`), which is owned by the current function$/, "la closure podría vivir más que esta función, y lo que tiene prestado, $1, es de la función"],
  [/^not found in this scope$/, "nadie ha definido este nombre"],
];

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

// ── los valores, en palabras y en bytes ─────────────────────────────────────────────────────────────
// un salto de línea dentro de un texto se escribe como lo escribe Rust: \n (si no, no se ve)
const sinSaltos = s => String(s).replace(/\n/g, "\\n").replace(/\r/g, "\\r").replace(/\t/g, "\\t");
function texto(v) {
  if (!v) return "?";
  switch (v.clase) {
    case "string": return '"' + sinSaltos(v.texto) + '"';
    case "trozo": return v.texto !== undefined ? '"' + sinSaltos(v.texto) + '"' : "[" + v.elementos.map(texto).join(", ") + "]";
    case "vec": case "array": return "[" + v.elementos.map(texto).join(", ") + "]";
    case "dyn": return v.de.replace(/^la /, "");
    case "mapa": return "{" + v.pares.map(p => texto(p.clave) + ": " + texto(p.valor)).join(", ") + "}";
    case "tupla": return "(" + v.campos.map(texto).join(", ") + ")";
    case "struct": return v.tipo + " { " + v.campos.map(c => c.nombre + ": " + texto(c)).join(", ") + " }";
    case "rc": case "refcell": case "mutex": return v.dentro ? texto(v.dentro) : "…";
    case "closure": return "closure";
    case "recibo": return "recibo";
    case "futuro": return v.funcion + (v.estado === "nuevo" ? ", sin empezar" : v.estado === "hecho" ? ", terminada" : v.linea ? ", por la línea " + v.linea : v.campos.length ? "(" + v.campos.map(texto).join(", ") + ")" : "");
    case "canal": return v.extremo;
    case "iter": return v.quedan ? "[" + v.quedan.map(texto).join(", ") + "]" : "iterador";
    case "enum": return v.variante + (!v.campos.length ? "" : /^\d/.test(v.campos[0].nombre) ? "(" + v.campos.map(c => c.clase === "ref" ? "&…" : texto(c)).join(", ") + ")" : " { " + v.campos.map(c => c.nombre + ": " + texto(c)).join(", ") + " }");
    case "ref": if (v.vale) return "&" + texto(v.vale); // falls through
    case "caja": return v.dentro && !v.crudo ? texto(v.dentro) : hex(v.ptr);
    case "char": return "'" + v.valor + "'";
    case "movida": return "…";
    default: return String(v.valor);
  }
}
const pares = b => (b || "").match(/../g) || [];
function bytesHtml(b, max = 16, en = null) {
  const p = pares(b);
  return p.slice(0, max).map((x, i) => "<span" + (en && en(i) ? ' class="tz"' : x === "··" ? ' class="nada"' : "") + ">" + x + "</span>").join("") + (p.length > max ? "…" : "");
}

function render({ model, el }) {
  const C = model.get("config") || {};
  const archivo = model.get("archivo");
  if (!archivo) { el.textContent = "Falta la traza: ejecuta herramientas/trazar.py sobre este programa."; return; }
  el.innerHTML = '<p style="font:500 13px/1.4 sans-serif;color:#6B6B6B;margin:0;padding:12px 0">Cargando el visualizador…</p>';
  return fetch(new URL("../" + archivo, import.meta.url))
    .then(r => { if (!r.ok) throw new Error(r.status); return r.json(); })
    .then(t => { el.innerHTML = ""; dibuja(el, C, t); })
    .catch(() => { el.textContent = "No se ha podido cargar el visualizador (" + archivo + ")."; });
}

function dibuja(el, C, D) {
  el.innerHTML = "<style>" + ESTILOS + '</style><div class="tc">' + PLANTILLA + "</div>";
  const q = s => el.querySelector(s);
  const lineas = D.codigo.replace(/\n$/, "").split("\n");
  q(".tc-tit").textContent = C.titulo || "";
  q(".tc-etq").textContent = C.etiqueta || "";
  q(".tc-idea").textContent = C.idea || "";
  if (!C.idea) q(".tc-idea").style.display = "none";
  const notas = C.notas || {};
  const cod = s => "<code>" + esc(s) + "</code>";
  const lista = xs => xs.length <= 1 ? xs.join("") : xs.slice(0, -1).join(", ") + (/^(<[^>]*>)*h?i/i.test(xs[xs.length - 1]) ? " e " : " y ") + xs[xs.length - 1];
  const conCodigo = s => esc(s).replace(/`([^`]+)`/g, "<code>$1</code>");

  // Clippy: el programa compila y va bien, pero al margen hay anotaciones; se recorren como los errores
  const lapiz = D.clippy ? D.clippy.piezas : null;
  // el laboratorio cambia algunos textos (D.textos): inicio, donde, quien, orden, fin, y «bien» (sin rojo)
  const T = D.textos || {};
  const compila = D.compilacion.ok && !lapiz;
  const pasos = compila ? D.pasos : [];
  // «todas»: los marcos de todos los hilos, que pueden señalarse unos a otros
  const multi = pasos.some(p => p.hilos);
  pasos.forEach(p => { p.todas = (p.hilos || []).reduce((t, h) => t.concat(h.pila), p.pila); });
  if (multi) q(".tc").classList.add("multi");
  if (!compila) q(".tc-caja-mem").style.display = "none";

  // ── un programa que no compila: el razonamiento del compilador, marca a marca ──
  // primero lo que ha ido viendo, en el orden de las líneas, y al final la marca principal: el error
  const traduce = t => {
    if (!t) return "";
    if (C.traduce && C.traduce[t] !== undefined) return C.traduce[t];
    for (const [re, es] of TRADUCE) if (re.test(t)) return t.replace(re, es);
    return "";
  };
  const errores = lapiz || D.compilacion.piezas.filter(p => p.nivel === "error");
  const marcas = [];
  errores.forEach((p, n) => p.marcas.slice().sort((a, b) => a.principal - b.principal || a.linea - b.linea || a.col - b.col)
    .filter(m => m.principal || m.etiqueta || p.marcas.length === 1)
    .forEach(m => marcas.push(Object.assign({ pieza: p, n }, m))));
  // Miri: cuando el programa termina, se ejecuta otra vez con él, y sus marcas se enseñan como las del compilador
  const miri = compila && C.miri && D.miri ? D.miri : null, deMiri = pasos.length + 1, marcasMiri = (miri && miri.marcas) || [];
  const total = !compila ? marcas.length + 1 : pasos.length + 1 + (miri ? 1 + marcasMiri.length : 0);
  const inicio = miri && C.miri === "solo" ? deMiri : 0;      // «solo»: se entra directamente por Miri
  const enMiri = () => !!miri && k >= deMiri;
  let k = inicio, timer = null;

  // ── quién es quién en la memoria ──
  const partes = v => [].concat(v.elementos || [], v.campos || [], v.dentro ? [v.dentro] : []);
  // las variables de una función async pueden estar en el montón, dentro de su futuro
  const enMonton = (v, paso) => (paso.monton || []).findIndex(b => v.dir >= b.dir && v.dir < b.dir + b.tam);
  // el futuro de una función async que está en la pila: si hay varios, el que guarda alguna de sus variables
  function suFuturo(m, paso) {
    const out = [];
    const mira = (v, b) => { if (v.clase === "futuro" && v.funcion === m.funcion) out.push([v, b]); [].concat(partes(v), v.espera ? [v.espera] : []).forEach(x => mira(x, b)); };
    (paso.monton || []).forEach(b => b.vivo && (b.elementos || []).forEach(e => { if (e.clase !== "dyn" && e.clase !== "caja") mira(e, b); }));
    const suyo = out.length > 1 && out.find(([, b]) => m.variables.some(v => v.dir >= b.dir && v.dir < b.dir + b.tam));
    return out.length === 1 ? out[0][0] : suyo ? suyo[0] : null;
  }
  const enMarcha = (f, paso) => paso.todas.some(m => m.async && suFuturo(m, paso) === f);
  const marcapaginas = f => f.estado === "nuevo" ? "al principio" : f.estado === "hecho" ? "terminada" : f.estado === "roto" ? "rota" : f.linea ? "línea " + f.linea : "a medias";
  function destino(dir, paso, uno, tipo) {
    // un préstamo de un campo: se nombra el campo («ana.nota») si es de su tipo, y no del struct entero
    for (const m of paso.todas) for (const v of m.variables) {
      const c = tipo && v.clase === "struct" && v.campos.find(c => c.dir === dir && c.clase !== "movida" && tipo.replace(/^&(mut )?|^\*(mut|const) /, "") === c.tipo);
      if (c) return { nombre: v.nombre + "." + c.nombre };
    }
    for (const m of paso.todas) for (const v of m.variables)
      if (v.clase !== "movida" && !(m.async && enMonton(v, paso) >= 0) && dir >= v.dir && dir < v.dir + Math.max(v.tam, 1)) return { nombre: v.nombre + (uno && v.clase === "array" && v.elementos.length ? "[" + Math.floor((dir - v.dir) / v.elementos[0].tam) + "]" : "") };
    const n = (paso.monton || []).findIndex(b => dir >= b.dir && dir < b.dir + Math.max(b.tam, 1));
    if (n >= 0) {
      const b = paso.monton[n], e = uno && b.vivo && !b.uno && b.fuertes === undefined && b.elementos && b.elementos.length && b.elementos[0].tam ? "[" + Math.floor((dir - b.dir) / b.elementos[0].tam) + "]" : "";
      const p = b.vivo && (b.pares || []).find(p => dir >= p.valor.dir && dir < p.valor.dir + p.valor.tam);
      const d = p || e ? duenos(b, paso) : [];
      return { nombre: (d.length === 1 ? d[0] : "bloque " + (n + 1)) + (p ? "[" + texto(p.clave) + "]" : e), monton: true, libre: !b.vivo };
    }
    for (const m of paso.todas) for (const v of m.variables)
      if (dir >= v.dir && dir < v.dir + Math.max(v.tam, 1)) return { nombre: v.nombre };
    return null;
  }
  // una variable que un hilo ha capturado y que sigue siendo de otro marco: solo la tiene prestada
  const deOtro = (v, paso) => v.capturada && paso.todas.some(m => m.variables.some(x => !x.capturada && x.dir === v.dir && x.clase !== "movida"));
  // el cucharón de un Mutex
  const cucharon = v => v.cerrojo ? "cogido" + (v.cerrojo > 1 ? " (hay cola)" : "") : "libre";
  // en qué está lo que guarda un RefCell, según su conserje
  const estado = v => v.prestado < 0 ? "en obras" : v.prestado ? v.prestado + (v.prestado === 1 ? " visita" : " visitas") : "libre";
  // el dueño de un bloque: la variable (o el campo) que lo libera cuando desaparece
  function duenos(b, paso) {
    const out = [];
    const mira = (v, nombre) => {
      if ((["string", "vec", "caja", "mapa", "rc"].includes(v.clase) || v.caja) && v.ptr === b.dir && !out.includes(nombre)) out.push(nombre);
      (v.pares || []).forEach(p => { mira(p.clave, nombre + "[" + texto(p.clave) + "]"); mira(p.valor, nombre + "[" + texto(p.clave) + "]"); });
      (v.campos || []).forEach(c => mira(c, v.clase === "enum" ? nombre : nombre + "." + c.nombre));
      (v.elementos || []).forEach((e, i) => mira(e, nombre + "[" + i + "]"));
      // lo que hay en otro bloque del montón (una caja, un Rc) es de ese bloque
      const n = v.clase === "refcell" ? -1 : (paso.monton || []).findIndex(x => x.dir === v.ptr);
      if (v.dentro) mira(v.dentro, n >= 0 ? "bloque " + (n + 1) : nombre);
    };
    // lo que ha capturado una closure no es suyo: ya está contado donde vive. Salvo en un hilo, que se lo ha llevado
    paso.todas.forEach(m => m.variables.forEach(v => { if (!v.capturada || multi && !deOtro(v, paso)) mira(v, v.nombre); }));
    (paso.canales || []).forEach(c => c.elementos.forEach(v => mira(v, "el canal")));
    return out;
  }
  function flecha(v, paso) {
    if (v.ptr === undefined) return "";
    const d = destino(v.ptr, paso, v.clase === "ref" && !/^&(mut )?\[/.test(v.tipo), v.tipo);
    if (!d) return v.clase === "trozo" && v.texto !== undefined ? '<span class="ptr">→ texto del programa (solo lectura)</span>' : "";
    return '<span class="ptr' + (d.monton ? " mon" : "") + (d.libre ? " mal" : "") + '">→ ' + esc(d.nombre) + (d.libre ? " (liberado)" : "") + "</span>";
  }

  // los trozos (&str, &[T]) que hay en la pila, y si alguno cubre esa dirección sin cubrirlo todo
  function enTrozo(paso, dir, tam) {
    const ts = paso.todas.flatMap(m => m.variables).filter(v => v.clase === "trozo" && v.len).map(v => ({ ini: v.ptr, fin: v.ptr + (v.texto !== undefined ? v.len : v.len * Math.max(1, v.elementos[0].tam)) }))
      .filter(t => t.ini >= dir && t.fin <= dir + tam && t.fin - t.ini < tam);
    return x => ts.some(t => x >= t.ini && x < t.fin);
  }
  function desde(v, paso) {
    const n = (paso.monton || []).findIndex(b => v.ptr > b.dir && v.ptr < b.dir + b.tam);
    if (n >= 0) return ", desde el byte " + (v.ptr - paso.monton[n].dir);
    for (const m of paso.todas) for (const a of m.variables)
      if (a.clase === "array" && v.ptr > a.dir && v.ptr < a.dir + a.tam) return ", desde el elemento " + (v.ptr - a.dir) / a.elementos[0].tam;
    return "";
  }

  // las vidas: una barra por cada dato o préstamo, desde que nace hasta que muere
  const vidas = C.vidas || [];
  const limite = v => v.presta ? Math.min(...[].concat(v.presta).map(n => (vidas.find(x => x.nombre === n) || { a: 1e9 }).a)) : 1e9;
  if (vidas.length) {
    const z = q(".tc-vidas");
    z.hidden = false;
    z.innerHTML = vidas.map(v => "<span><i class='" + (v.presta ? "pres" : "dato") + "'></i><span><code>" + esc(v.nombre) + "</code> " +
      (v.presta ? "préstamo, " : "") + (v.de === v.a ? "línea " + v.de : "líneas " + v.de + " a " + v.a) + "</span></span>").join("") +
      (vidas.some(v => v.a > limite(v)) ? "<span><i class='mal'></i>fuera de plazo</span>" : "");
  }
  // «tras»: es una fila de aviso, debajo de la línea n
  const barras = (n, tras) => !vidas.length ? "" : '<span class="vd" aria-hidden="true">' + vidas.map(v => {
    if (n < v.de || n > v.a || (tras && n === v.a)) return "<i></i>";
    return "<i class='" + (n > limite(v) ? "mal" : v.presta ? "pres" : "dato") + (n === v.de && !tras ? " ini" : "") + (n === v.a ? " ult" : "") + "'></i>";
  }).join("") + "</span>";

  let enHilos = null, quienVa = "";       // los demás hilos, y el número del que va a correr
  function pintaCodigo(linea, clase) {
    const vistas = enMiri() ? marcasMiri.slice(0, k - deMiri) : compila ? [] : marcas.slice(0, k), hasta = vistas.length;
    q(".tc-codigo").innerHTML = lineas.map((l, n) => {
      const act = n + 1 === linea;
      const otros = (act || !multi || !enHilos ? [] : enHilos.filter(h => h.pila.length && h.pila[0].linea === n + 1).map(h => h.hilo)).join(",");
      const aviso = (lapiz || D.compilacion.piezas).some(p => p.marcas.some(m => m.principal && m.linea === n + 1));
      const suyas = vistas.map((m, i) => ({ m, i })).filter(x => x.m.linea === n + 1);
      const error = !compila && !lapiz && errores.some(p => p.marcas.some(m => m.principal && m.linea === n + 1)) || enMiri() && marcasMiri.some(m => m.principal && m.linea === n + 1);
      const cl = act ? " " + (clase || "activa") : error ? " error" : aviso ? " aviso" : "";
      let h = '<span class="ln' + cl + '"><span class="fl' + (otros ? " otro" : "") + '">' + (act ? "▶" + (quienVa || "") : otros ? otros : error || aviso ? "!" : "") + '</span><span class="no">' + (n + 1) + "</span>" + barras(n + 1) + "<span>" + (colorea(l) || " ") + "</span></span>";
      suyas.forEach(({ m, i }) => {
        const ancho = Math.max(1, (m.hasta || m.col + 1) - m.col);
        h += '<span class="ln marca' + (m.principal ? " pral" : "") + (i === hasta - 1 ? " ahora" : "") + '"><span class="fl"></span><span class="no"></span>' + barras(n + 1, true) + '<span>' + " ".repeat(m.col - 1) + "^".repeat(ancho) +
          (m.etiqueta ? ' <span class="etq">' + esc(m.etiqueta) + "</span>" : "") + "</span></span>";
      });
      return h;
    }).join("");
  }

  const leeEn = {};
  if (D.entrada && compila) {
    const ls = D.entrada.match(/[^\n]*\n|[^\n]+$/g) || [];
    for (let i = 1, j = 0; i < pasos.length && j < ls.length; i++)
      if (/read_line\s*\(|\.lines\(\)/.test(lineas[pasos[i - 1].linea - 1] || "")) leeEn[i] = ls[j++];
  }

  function pintaTerminal(hasta, fin) {
    q(".tc-quien").textContent = T.quien || (enMiri() ? "Miri" : lapiz ? "Clippy" : "rustc y el programa");
    if (enMiri()) {
      q(".tc-term").innerHTML = '<span class="prompt">$ </span>cargo +nightly miri run\n' + esc(miri.salida) + (miri.texto || "").split("\n").map(m => /^error/.test(m) || /\^/.test(m) ? '<span class="err">' + esc(m) + "</span>" : esc(m)).join("\n") +
        (miri.ok ? '<span class="fin">(Miri no ha visto nada raro)</span>' : '<span class="fin">(Miri no deja seguir al programa)</span>');
      return;
    }
    let h = '<span class="prompt">$ </span>' + (T.orden ? esc(T.orden) : lapiz ? "cargo clippy" : esc(D.compilacion.orden)) + "\n", clase = "";
    ((lapiz ? D.clippy : D.compilacion).mensajes || "").split("\n").forEach((m, i, xs) => {
      if (!m && i === xs.length - 1) return;
      if (/^error/.test(m)) clase = "err"; else if (/^warning/.test(m)) clase = "avi"; else if (!m) clase = "";
      const c = /^(error|warning)/.test(m) || /\^/.test(m) ? clase : "";
      h += (c ? '<span class="' + c + '">' + esc(m) + "</span>" : esc(m)) + "\n";
    });
    if (!compila) { q(".tc-term").innerHTML = T.fin !== undefined ? h + (T.fin ? '<span class="fin">' + esc(T.fin) + "</span>" : "") : lapiz ? h : h + '<span class="fin">(no se ha creado el programa)</span>'; return; }
    h += '<span class="prompt">$ </span>./programa\n';
    let escrito = "";
    for (let i = 0; i < hasta; i++) {
      if (leeEn[i]) h += '<span class="lee">' + esc(leeEn[i]) + "</span>";
      const e = pasos[i].escribe || "";
      escrito += e;
      h += i === hasta - 1 && e && !fin ? '<span class="nuevo">' + esc(e) + "</span>" : esc(e);
    }
    if (fin) {
      h += esc(D.ejecucion.salida.slice(escrito.length));
      if (!h.endsWith("\n")) h += "\n";
      h += '<span class="fin">' + (D.ejecucion.senal ? "(el programa se para: " + esc(D.ejecucion.senal) + ")" : "(el programa termina con el código " + D.ejecucion.codigo_salida + ")") + "</span>";
    }
    q(".tc-term").innerHTML = h;
  }

  // ── la memoria ──
  const fila = (ix, vl, extra, cl) => '<div class="tc-el' + (cl ? " " + cl : "") + '"><span class="ix">' + ix + '</span><span class="vl">' + vl + "</span>" + (extra || "") + "</div>";
  const simple = v => ["entero", "real", "bool", "char", "otro"].includes(v.clase) || (v.clase === "enum" && !v.campos.length && v.tam <= 8);

  // un dato que lleva dentro la dirección de otro bloque (un Box, un Rc) se enseña con su flecha
  const lleva = v => v.clase === "caja" || v.clase === "rc" || (v.clase === "refcell" && lleva(v.dentro)) || (v.campos || []).some(lleva);
  const conFlechas = (v, paso) => v.clase === "caja" || v.clase === "rc" ? flecha(v, paso) : v.clase === "refcell" ? conFlechas(v.dentro, paso)
    : v.clase === "enum" && lleva(v) ? esc(v.variante) + "(" + v.campos.map(c => conFlechas(c, paso)).join(", ") + ")" : esc(texto(v)) + (v.ptr !== undefined ? " " + flecha(v, paso) : "");
  // y un bloque con un solo dato, campo a campo
  function unDato(d, antes, paso) {
    if (d.clase === "futuro") {
      const w = antes && antes.clase === "futuro" ? antes : null, va = enMarcha(d, paso);
      return fila("receta", esc(d.funcion)) + fila("marcapáginas", marcapaginas(d), va ? '<span class="nota">en marcha</span>' : "", w && (w.estado !== d.estado || w.linea !== d.linea) ? "cambia" : "") +
        d.campos.map(c => fila(esc(c.nombre), esc(texto(c)) + (c.ptr !== undefined ? " " + flecha(c, paso) : ""), "", w && !w.campos.some(x => x.nombre === c.nombre && texto(x) === texto(c)) ? "cambia" : "")).join("") +
        (d.espera && !va ? fila("espera a", esc(texto(d.espera))) : "");
    }
    if (!lleva(d) && d.clase !== "struct") return fila("dato", conFlechas(d, paso), d.bytes && d.clase !== "refcell" && d.clase !== "mutex" ? '<span class="bytes">' + bytesHtml(d.bytes, 8) + "</span>" : "", antes && texto(antes) !== texto(d) ? "cambia" : "");
    if (d.clase === "refcell" || d.clase === "mutex") return unDato(d.dentro, antes && antes.dentro, paso);
    const nombres = d.campos.map((c, i) => /^\d/.test(c.nombre) ? d.campos.length === 1 ? "dato" : "dato " + (i + 1) : "." + c.nombre);
    return (d.clase === "enum" ? fila("etiqueta", esc(d.variante)) : "") + d.campos.map((c, i) => fila(esc(nombres[i]), c.clase === "movida" ? '<span class="nota">' + esc(aDonde(c.movida)) + "</span>" : conFlechas(c, paso), "",
      antes && antes.campos && antes.campos[i] && antes.campos[i].bytes !== c.bytes ? "cambia" : "")).join("");
  }

  // lo que va debajo del nombre y el valor: las piezas de un String o un Vec, los elementos, los campos
  function dentro(v, ant, paso) {
    if (v.clase === "string" || v.clase === "vec")
      return '<div class="tc-elems">' + fila("puntero", flecha(v, paso) || "todavía a nada", "", ant && ant.ptr !== v.ptr ? "cambia" : "") +
        fila("longitud", v.len, "", ant && ant.len !== v.len ? "cambia" : "") + fila("capacidad", v.cap, "", ant && ant.cap !== v.cap ? "cambia" : "") + "</div>";
    if (v.clase === "mutex")
      return '<div class="tc-elems">' + fila("dato", esc(texto(v.dentro)), "", ant && ant.dentro && ant.dentro.bytes !== v.dentro.bytes ? "cambia" : "") +
        fila("cucharón", esc(cucharon(v)), "", ant && ant.cerrojo !== v.cerrojo ? "cambia" : "") + "</div>";
    if (v.clase === "refcell")
      return '<div class="tc-elems">' + fila("dato", esc(texto(v.dentro)) + (v.dentro.ptr !== undefined ? " " + flecha(v.dentro, paso) : ""), "", ant && ant.dentro && ant.dentro.bytes !== v.dentro.bytes ? "cambia" : "") +
        fila("conserje", esc(estado(v)), "", ant && ant.prestado !== v.prestado ? "cambia" : "") + "</div>";
    if (v.clase === "dyn")
      return '<div class="tc-elems">' + fila("dato", flecha(v, paso)) + fila("métodos", '<span class="ptr">→ los de ' + esc(v.de) + "</span>") + "</div>";
    if (v.clase === "mapa")
      return '<div class="tc-elems">' + fila("puntero", v.casillas ? flecha(v, paso) : "todavía a nada", "", ant && ant.ptr !== v.ptr ? "cambia" : "") +
        fila("parejas", v.len, "", ant && ant.len !== v.len ? "cambia" : "") + fila("capacidad", v.cap, "", ant && ant.cap !== v.cap ? "cambia" : "") + "</div>";
    if (v.clase === "trozo")
      return '<div class="tc-elems">' + fila("puntero", flecha(v, paso).replace("</span>", desde(v, paso) + "</span>")) + fila("longitud", v.len) + "</div>";
    if (v.clase === "array" && v.elementos.length) {
      const en = enTrozo(paso, v.dir, v.tam);
      return '<div class="tc-elems">' + v.elementos.map((e, j) => fila("[" + j + "]", esc(texto(e)) + (simple(e) ? "" : " " + flecha(e, paso)),
        '<span class="bytes">' + bytesHtml(e.bytes, 8) + "</span>", ant && ant.elementos && ant.elementos[j] && ant.elementos[j].bytes !== e.bytes ? "cambia" : en(v.dir + j * e.tam) ? "tz" : "")).join("") + "</div>";
    }
    if (v.clase === "enum") {
      if (simple(v)) return "";
      // la etiqueta dice cuál de las opciones es; detrás va lo que lleva esa opción
      const suelto = /^\d/.test((v.campos[0] || {}).nombre || "");
      const filas = [v.etiqueta ? fila("etiqueta", esc(v.variante), '<span class="off">+' + v.etiqueta.desp + '</span><span class="bytes">' + bytesHtml(v.etiqueta.bytes, 8) + "</span>") : fila("etiqueta", esc(v.variante), '<span class="off">metida entre los datos</span>')];
      v.campos.forEach((c, j) => {
        const nm = !suelto ? esc(c.nombre) : v.campos.length === 1 ? "dato" : "dato " + (j + 1);
        filas.push(c.clase === "movida" ? fila("<s>" + nm + "</s>", '<span class="nota">' + esc(aDonde(c.movida)) + "</span>", '<span class="off">+' + c.desp + "</span>", "relleno")
          : fila(nm, lleva(c) ? conFlechas(c, paso) : esc(texto(c)) + (c.ptr !== undefined ? " " + flecha(c, paso) : ""), '<span class="off">+' + c.desp + '</span><span class="bytes">' + bytesHtml(c.bytes, 8) + "</span>"));
      });
      return '<div class="tc-elems tc-campos">' + filas.join("") + "</div>";
    }
    if (v.clase === "closure")
      return v.campos.length ? '<div class="tc-elems tc-campos">' + v.campos.map((c, j) => fila(esc(c.nombre), c.clase === "ref" ? flecha(c, paso) : esc(texto(c)) + (c.ptr !== undefined ? " " + flecha(c, paso) : ""),
        c.clase === "ref" ? '<span class="nota">' + (/^&mut /.test(c.tipo) ? "prestado, para cambiarlo" : "prestado") + "</span>" : '<span class="nota">suyo</span>', ant && ant.campos && ant.campos[j] && ant.campos[j].bytes !== c.bytes ? "cambia" : "")).join("") + "</div>" : "";
    if (v.campos)
      return '<div class="tc-elems tc-campos">' + v.campos.map((c, j) => c.clase === "movida" ? fila("<s>." + esc(c.nombre) + "</s>", '<span class="nota">' + esc(aDonde(c.movida)) + "</span>", '<span class="off">+' + c.desp + "</span>", "relleno") : fila("." + esc(c.nombre), lleva(c) ? conFlechas(c, paso) : esc(texto(c)) + (c.ptr !== undefined ? " " + flecha(c, paso) : ""),
        '<span class="off">+' + c.desp + '</span><span class="bytes">' + bytesHtml(c.bytes, 8) + "</span>", ant && ant.campos && ant.campos[j] && ant.campos[j].bytes !== c.bytes ? "cambia" : "")).join("") + "</div>";
    return "";
  }
  // «Tarjeta(visa)» parece una llamada, pero construye una opción de un enum (o un struct sin nombres)
  const construye = a => a.funcion && /^[A-Z]\w*$/.test(a.funcion);
  const aDonde = a => a.variable ? (a.dentro ? "guardada en " : "movida a ") + a.variable : a.monton ? "guardada en el montón" : a.bucle ? "movida al for" : a.closure ? "se la lleva la closure" : construye(a) ? "guardada en " + a.funcion : a.funcion ? "movida a " + a.funcion + "()" : a.devuelve ? "devuelta" : "movida";
  const clave = v => v.nombre + ":" + v.linea;

  function pintaMemoria(paso, antes) {
    const previa = {};
    if (antes) antes.todas.forEach(m => m.variables.forEach(v => { previa[m.marco + m.funcion + clave(v)] = v; }));
    const unaPila = (pila, quieto) => { let h = ""; pila.forEach((m, i) => {
      h += '<div class="tc-marco' + (i || quieto ? " viejo" : "") + '"><div class="tc-marco-cab"><span>' + esc(m.funcion) + "</span><span>" + ((i || quieto === "espera" ? "esperando en la línea " : "línea ") + m.linea) + "</span></div>";
      if (!m.variables.length) h += '<div class="tc-var"><span class="tc-vacio">sin variables</span></div>';
      m.variables.forEach(v => {
        const ant = previa[m.marco + m.funcion + clave(v)];
        const movida = v.clase === "movida";
        const cl = movida ? " movida" : antes && !ant ? " nueva" : ant && ant.bytes !== v.bytes && (!v.campos || v.clase === "enum") && v.clase !== "array" ? " cambia" : "";
        const val = movida ? "" : v.clase === "ref" ? flecha(v, paso) || (v.vale ? "= " + esc(texto(v)) : "") : v.clase === "funcion" ? '<span class="ptr">→ la función ' + esc(v.valor) + "</span>" : v.clase === "iter" ? (v.quedan ? (v.quedan.length ? "quedan " + esc(v.quedan.map(texto).join(", ")) : "no queda nada") : "") : v.clase === "dyn" ? "" : v.clase === "caja" || v.clase === "rc" ? "= " + esc(texto(v)) + " " + flecha(v, paso) : v.clase === "refcell" || v.clase === "mutex" || (v.campos && v.clase !== "enum") || v.clase === "array" ? "" : "= " + esc(texto(v));
        const nota = movida ? aDonde(v.movida) : v.tapada ? "tapada" : v.capturada ? (multi ? (deOtro(v, paso) ? "prestada" : "se la ha llevado") : "capturada") : /^MutexGuard</.test(v.tipo) ? "el cucharón" : m.async && enMonton(v, paso) >= 0 ? "guardada en el bloque " + (enMonton(v, paso) + 1) : /^RefMut</.test(v.tipo) ? "obra" : /^Ref</.test(v.tipo) ? "visita" : v.clase === "closure" && !v.campos.length ? "no lleva nada" : /^\*(mut|const) /.test(v.tipo) ? "solo una dirección" : /^&mut /.test(v.tipo) ? "prestado, para cambiarlo" : /^&/.test(v.tipo) && (v.clase === "ref" || v.clase === "dyn" || v.clase === "trozo" && destino(v.ptr, paso)) ? "prestado" : "";
        h += '<div class="tc-var' + cl + '"><div class="l1"><span class="nm">' + esc(v.nombre) + '</span><span class="ty">' + esc(v.tipo) + '</span><span class="vl">' + val + "</span>" +
          (nota ? '<span class="nota">' + esc(nota) + "</span>" : "") + '</div><div class="l2"><span>' + hex(v.dir) + " · " + v.tam + (v.tam === 1 ? " byte" : " bytes") + "</span>" +
          (simple(v) || v.clase === "ref" || v.clase === "caja" || v.clase === "rc" || movida ? '<span class="bytes">' + bytesHtml(v.bytes, movida ? 8 : 16) + "</span>" : "") +
          (movida ? "<span>sus bytes siguen ahí, pero el compilador ya no deja usarlos</span>" : "") + "</div>" + dentro(v, ant, paso) + "</div>";
      });
      h += "</div>";
    }); return h; };
    let h = "";
    if (!multi || !paso.hilos) h = '<p class="tc-sec">Pila</p>' + unaPila(paso.pila);
    else {
      const todos = paso.hilos.concat([{ hilo: paso.hilo, pila: paso.pila, estado: "corre" }]).sort((x, y) => x.hilo - y.hilo);
      h = '<p class="tc-sec">Hilos: cada uno, con su pila</p><div class="tc-hilos">' + todos.map(x => '<div class="tc-hilo ' + x.estado + '"><div class="tc-hilo-cab"><span>Hilo ' + x.hilo + (x.hilo === 1 ? " · main" : "") +
        "</span><i>" + { corre: "le toca", espera: "espera", nuevo: "sin empezar", listo: "puede seguir" }[x.estado] + "</i></div>" + (x.pila.length ? unaPila(x.pila, x.estado === "corre" ? "" : x.estado) : '<span class="tc-vacio">su pila está vacía</span>') + "</div>").join("") + "</div>";
    }
    (paso.canales || []).forEach(c => {
      h += '<p class="tc-sec">Canal</p><div class="tc-canal"><b><span>la ventanilla</span><span>' + (c.elementos.length || "nada") + " esperando</span></b><p>" + (c.elementos.length ? c.elementos.map(v => "<span>" + esc(texto(v)) + "</span>").join("") : '<i class="tc-vacio">vacía</i>') + "</p></div>";
    });
    const bs = paso.monton || [];
    if (bs.length) {
      h += '<p class="tc-sec">Montón</p>';
      bs.forEach((b, i) => {
        const ba = antes && (antes.monton || []).find(x => x.dir === b.dir && x.vivo);
        const de = b.vivo ? duenos(b, paso) : [];
        h += '<div class="tc-bloque' + (b.vivo ? "" : " libre") + (antes && !ba && b.vivo ? " nuevo" : "") + '"><div class="tc-bloque-cab"><span>bloque ' + (i + 1) + " · " + hex(b.dir) + "</span><span>" +
          b.tam + (b.tam === 1 ? " byte" : " bytes") + (b.vivo ? "" : " · liberado") + (de.length ? (de.length === 1 ? " · dueño: " : " · dueños: ") + esc(de.join(", ")) : "") + "</span></div>";
        if (b.vivo) {
          const cambia = ba && ba.bytes !== b.bytes ? " cambia" : "";
          if (b.texto !== undefined) h += '<div class="tc-var' + cambia + '"><div class="l1"><span class="vl">"' + esc(sinSaltos(b.texto)) + '"</span></div><div class="l2"><span class="bytes">' + bytesHtml(b.bytes, 24, b.vivo ? (en => i => en(b.dir + i))(enTrozo(paso, b.dir, b.tam)) : null) + "</span></div></div>";
          else if (b.fuertes !== undefined) {
            const d = (b.elementos || [])[0], x = ba && ba.elementos && ba.elementos[0];
            h += '<div class="tc-var"><div class="tc-elems">' + fila("contador", b.fuertes, "", ba && ba.fuertes !== b.fuertes ? "cambia" : "") +
              (d ? unDato(d, x, paso) : "") +
              (d && d.clase === "mutex" ? fila("cucharón", esc(cucharon(d)), "", x && x.cerrojo !== d.cerrojo ? "cambia" : "") : "") +
              (d && d.clase === "refcell" ? fila("conserje", esc(estado(d)), "", x && x.prestado !== d.prestado ? "cambia" : "") : "") + "</div></div>";
          }
          else if (b.uno) h += '<div class="tc-var"><div class="tc-elems' + (b.elementos[0].clase === "futuro" ? " tc-futuro" : "") + '">' + unDato(b.elementos[0], ba && ba.elementos && ba.elementos[0], paso) + "</div></div>";
          else if (b.elementos && b.elementos.length) h += '<div class="tc-var"><div class="tc-elems">' + b.elementos.map((e, j) => fila("[" + j + "]", esc(texto(e)) + (simple(e) ? "" : " " + flecha(e, paso)),
            '<span class="bytes">' + bytesHtml(e.bytes, 8) + "</span>", ba && ba.elementos && (!ba.elementos[j] || ba.elementos[j].bytes !== e.bytes) ? "cambia" : "")).join("") +
            (b.elementos[0].tam && b.tam > b.len * b.elementos[0].tam ? fila("", '<span class="tc-vacio">sitio libre para ' + (b.tam / b.elementos[0].tam - b.len) + " más</span>") : "") + "</div></div>";
          else if (b.pares) {
            const antes_ = Object.fromEntries(((ba && ba.pares) || []).map(p => [texto(p.clave), texto(p.valor)]));
            h += '<div class="tc-var"><div class="tc-elems tc-mapa">' + Array.from({ length: b.casillas }, (_, i) => b.pares.find(p => p.casilla === i) || null).map((p, i) =>
              p ? fila("casilla " + i, esc(texto(p.clave)) + " → " + esc(texto(p.valor)), "", ba && antes_[texto(p.clave)] !== texto(p.valor) ? "cambia" : "")
                : fila("casilla " + i, '<span class="tc-vacio">vacía</span>')).join("") + "</div></div>";
          }
          else h += '<div class="tc-var"><div class="l2"><span class="bytes">' + bytesHtml(b.bytes, 24, b.vivo ? (en => i => en(b.dir + i))(enTrozo(paso, b.dir, b.tam)) : null) + "</span></div></div>";
        }
        h += "</div>";
      });
    }
    q(".tc-mem").innerHTML = h;
    const nv = bs.filter(b => b.vivo).length;
    q(".tc-mem-tam").textContent = (multi && paso.hilos ? paso.hilos.length + 1 + " hilos" : paso.pila.length + (paso.pila.length === 1 ? " marco" : " marcos")) + (nv ? " · " + nv + " en el montón" : "");
  }

  // ── la narración ──
  function control(desde, hasta, paso) {
    const t = (lineas[desde - 1] || "").trim(), sigue = hasta === desde + 1, va = "la línea " + hasta;
    let m;
    if (/^(pub )?async fn /.test(t)) { const f = paso.pila[0].async && suFuturo(paso.pila[0], paso); return (f ? f.estado === "nuevo" : sigue) ? "es la primera vez que se le pregunta, y empieza por el principio" : "el marcapáginas la lleva derecha a " + va; }
    if (/\.await\b/.test(t) && hasta > desde) return "lo que esperaba ya está, y puede seguir";
    if ((m = t.match(/^(?:let .*= |\} else )?if (.*) \{$/)) && !/^let /.test(m[1]))
      return "la condición " + cod(m[1]) + (sigue ? " se cumple, y entra en su bloque" : " no se cumple: la flecha salta a " + va);
    if ((m = t.match(/^(?:\} else )?(if|while) let (.*?) = (.*) \{$/)))
      return cod(m[3].replace(/^&(mut )?/, "")) + (sigue ? " encaja con " + cod(m[2]) + ", y entra en su bloque" : " no encaja con " + cod(m[2]) + (m[1] === "if" ? ": la flecha salta a " + va : ": el bucle termina"));
    if ((m = t.match(/^while (.*) \{$/)) && !/^let /.test(m[1])) return "la condición " + cod(m[1]) + (sigue ? " se cumple: una vuelta más" : " no se cumple: el bucle termina");
    if ((m = t.match(/^for (.*) in (.*) \{$/))) return sigue ? "el bucle toma el siguiente valor de " + cod(m[2]) : cod(m[2]) + " ya no da más valores: el bucle termina";
    if (/^(?:let .*= )?(?:'\w+: )?loop \{$/.test(t)) return cod("loop") + " da otra vuelta";
    // el «?»: o abre lo que hay dentro, o la función termina aquí mismo
    if (/\?(;|\)|\.|,|$)/.test(t.replace(/"(?:[^"\\]|\\.)*"/g, '""')) && !/^\/\//.test(t)) {
      let f = desde - 1;
      while (f > 0 && !/^\s*(pub )?fn /.test(lineas[f])) f--;
      const opcion = /-> Option</.test(lineas[f]), nombre = (lineas[f].match(/fn (\w+)/) || [])[1];
      if (/^\}/.test(lineas[hasta - 1] || "") && !/^\}/.test(lineas[desde] || "")) return "el " + cod("?") + " encuentra un " + cod(opcion ? "None" : "Err") + ", y " + cod(nombre) + " termina aquí mismo: lo devuelve tal cual";
      if (hasta > desde) return "el " + cod("?") + " encuentra un " + cod(opcion ? "Some" : "Ok") + " y saca lo que lleva dentro";
    }
    if (/^break\b/.test(t)) return cod("break") + " sale del bucle";
    if (/^continue\b/.test(t)) return cod("continue") + " se salta el resto de la vuelta";
    if ((m = t.match(/^(.+?) => /)) && / => /.test(lineas[hasta - 1] || "")) return "el caso " + cod(m[1]) + " no encaja: se prueba el de " + va;
    if ((m = t.match(/^(?:let .*= )?match (.*) \{$/))) return cod("match") + " mira " + cod(m[1]) + " y elige el caso de " + va;
    return "";
  }
  const bloqueDe = (dir, paso) => { const n = (paso.monton || []).findIndex(b => b.dir === dir); return n < 0 ? "bloque" : "bloque " + (n + 1); };
  function dice(v, paso) {
    if (v.clase === "closure") return v.campos.length ? "una closure (una función sin nombre), que lleva dentro " + lista(v.campos.map(c => c.clase === "ref" ? "un préstamo de " + cod((destino(c.ptr, paso) || {}).nombre || c.nombre) + (/^&mut /.test(c.tipo) ? ", para cambiarlo" : "") : cod(c.nombre + " = " + texto(c)))) : "una closure (una función sin nombre), que no lleva nada dentro";
    if (v.clase === "iter") return v.quedan ? "un iterador en el que " + (v.quedan.length === 1 ? "queda " + cod(texto(v.quedan[0])) : v.quedan.length ? "quedan " + lista(v.quedan.map(x => cod(texto(x)))) : "no queda nada") : "un iterador";
    if (v.clase === "funcion") return "el sitio donde está la función " + cod(v.valor);
    if (v.clase === "string" || v.clase === "vec") return cod(texto(v)) + (v.ptr && destino(v.ptr, paso) ? ". En la pila ocupa " + v.tam + " bytes; lo que guarda está en el " + cod(bloqueDe(v.ptr, paso)) + " del montón, y " + cod(v.nombre) + " es su dueña" : "");
    if (v.clase === "rc") return cod(texto(v)) + ". " + (v.fuertes === 1 ? "Está en el " + cod(bloqueDe(v.ptr, paso)) + " del montón, y " + cod(v.nombre) + " es su única dueña" : cod(v.nombre) + " es otra dueña del " + cod(bloqueDe(v.ptr, paso)) + ": ya son " + v.fuertes);
    if (v.clase === "recibo") return "el recibo del hilo nuevo";
    if (v.clase === "canal") return "el " + v.extremo + " del canal" + (v.extremo === "emisor" ? ", por donde se mete" : ", por donde se saca");
    if (v.clase === "mutex") return cod(texto(v)) + " y un cucharón, que de momento está libre";
    if (/^MutexGuard</.test(v.tipo)) return "el cucharón. Mientras exista, nadie más puede tocar " + cod((destino(v.ptr, paso) || {}).nombre || "el dato");
    if (v.clase === "refcell") return cod(texto(v)) + " y un conserje, que de momento no tiene a nadie apuntado";
    if (/^Ref(Mut)?</.test(v.tipo)) { const d = destino(v.ptr, paso); return (/^RefMut/.test(v.tipo) ? "una obra en " : "una visita a ") + (d ? cod(d.nombre) : "lo prestado") + ", apuntada por el conserje"; }
    if (v.clase === "dyn") { const d = destino(v.ptr, paso); return "un préstamo" + (d ? " de " + cod(d.nombre) : "") + " con 16 bytes: dónde está el dato y dónde están los métodos de " + cod(v.de); }
    if (v.clase === "mapa") return cod(texto(v)) + (v.casillas ? ". En la pila ocupa " + v.tam + " bytes; sus parejas están en el " + cod(bloqueDe(v.ptr, paso)) + " del montón" : ". Todavía está vacío: no ha pedido sitio en el montón");
    if (v.clase === "caja") return cod(texto(v)) + ", guardado en el " + cod(bloqueDe(v.ptr, paso)) + " del montón; " + cod(v.nombre) + " es su dueña";
    if (v.clase === "ref" && /^\*(mut|const) /.test(v.tipo)) { const d = destino(v.ptr, paso, true, v.tipo); return "una dirección apuntada en un papel" + (d ? ": la " + (/^bloque/.test(d.nombre) ? "del " : "de ") + cod(d.nombre) + (d.libre ? ", que ya se ha liberado" : "") : ""); }
    if (v.clase === "ref") { const d = destino(v.ptr, paso, !/^&(mut )?\[/.test(v.tipo), v.tipo); return "un préstamo" + (d ? (/^bloque/.test(d.nombre) ? " del " : " de ") + cod(d.nombre) : "") + (/^&mut /.test(v.tipo) ? ", para cambiarlo" : ", para mirarlo"); }
    if (v.clase === "trozo") { const d = destino(v.ptr, paso), u = v.texto !== undefined ? " byte" : " elemento"; return "un préstamo de " + v.len + u + (v.len === 1 ? "" : "s") + " " + (d ? (d.monton ? "del " + cod(d.nombre) + " del montón" : "de " + cod(d.nombre)) : "del texto del propio programa") + ": " + cod(texto(v)); }
    if (simple(v) && v.bytes && v.tam <= 8 && !v.bytes.includes("·")) return cod(texto(v)) + (v.tam === 1 ? ": su byte es " : ": sus " + v.tam + " bytes son ") + cod(pares(v.bytes).join(" "));
    if (v.clase === "struct") return cod(texto(v)) + ". En la pila ocupa " + v.tam + " bytes, los de todos sus campos";
    if (v.clase === "enum" && v.campos.length) {
      const d = v.campos.find(x => x.ptr && ["string", "vec", "caja"].includes(x.clase) && destino(x.ptr, paso));
      return cod(texto(v)) + (v.tam > 1 ? ". En la pila ocupa " + v.tam + " bytes, sea la opción que sea" : "") + (d ? "; lo que lleva dentro está en el " + cod(bloqueDe(d.ptr, paso)) + " del montón" : "");
    }
    return cod(texto(v));
  }

  function narraError(i) {
    if (i === 0 && T.inicio) return T.inicio;
    if (lapiz) {
      if (i === 0) return "El programa compila y se ejecuta. Pero Clippy lo ha leído y ha dejado " + (lapiz.length === 1 ? "<b>una nota</b>" : "<b>" + lapiz.length + " notas</b>") + " al margen. Avanza para " + (lapiz.length === 1 ? "leerla." : "leerlas.");
      const m = marcas[i - 1], ayuda = m.pieza.ayudas.map(a => traduce(a.texto)).find(Boolean), dice = traduce(m.pieza.mensaje);
      return "Línea " + m.linea + (lapiz.length > 1 ? ", nota " + (m.n + 1) + " de " + lapiz.length : "") + ": " + (T.dice || "Clippy dice") + " " + cod(m.pieza.mensaje) + (dice ? ", o sea: " + conCodigo(dice) : "") + "." + (ayuda ? " " + conCodigo(ayuda) + "." : "");
    }
    if (i === 0) return "El compilador ha leído el programa entero y no lo acepta: " + (errores.length === 1 ? "hay un error" : "hay " + errores.length + " errores") +
      (/^E\d+$/.test(errores[0].codigo || "") ? ", el " + cod(errores[0].codigo) : "") + ". No hay programa que ejecutar. Avanza para ver cómo lo razona.";
    const m = marcas[i - 1], es = traduce(m.etiqueta) || (!m.etiqueta ? traduce(m.pieza.mensaje) : "");
    let t = "Línea " + m.linea + ": " + (m.etiqueta ? (T.dice || "el compilador dice") + " " + cod(m.etiqueta) : "aquí está el error: " + cod(m.pieza.mensaje)) + (es ? ", o sea: " + conCodigo(es) : "") + ".";
    // si el mensaje del error dice lo mismo que la marca, no se repite
    const igual = m.etiqueta && traduce(m.pieza.mensaje) && traduce(m.pieza.mensaje) === es;
    if (m.principal && !T.unaVez) t = (m.etiqueta ? igual ? t + " Este es el error." : t + " Este es el error: " + cod(m.pieza.mensaje) + (traduce(m.pieza.mensaje) ? " (" + conCodigo(traduce(m.pieza.mensaje)) + ")" : "") + "." : t);
    return t;
  }

  function narraMiri(i) {
    if (miri.ok) return "Y ahora lo ejecuta <b>Miri</b>, vigilando cada acceso a la memoria. Llega hasta el final, y no ha visto nada raro.";
    const es = traduce(miri.mensaje.replace(/^Undefined Behavior: /, ""));
    if (!i) return "Ha compilado, y ha terminado sin una queja. Pero ahora lo ejecuta <b>Miri</b>, que vigila cada acceso a la memoria, y se para en seco: " + cod("Undefined Behavior") + ", comportamiento indefinido" + (es ? ". O sea: " + conCodigo(es) : "") + ". Avanza para ver cómo lo razona.";
    const m = marcasMiri[i - 1], t = traduce(m.etiqueta);
    return "Línea " + m.linea + ": Miri dice " + cod(m.etiqueta) + (t ? ", o sea: " + conCodigo(t) : "") + ".";
  }

  function narra(i) {
    if (!compila) return narraError(i);
    if (enMiri()) return narraMiri(i - deMiri);
    if (i === pasos.length) {
      const F = D.fin, libera = (F.eventos || []).filter(e => e.tipo === "libera").length;
      if (F.panico) return "El programa entra en <b>pánico</b> en la línea " + F.panico + ": no puede seguir. Escribe el motivo en la terminal, libera lo que tenía y termina con el código " + cod(D.ejecucion.codigo_salida) + ".";
      if (D.ejecucion.senal) return "El programa se para: el sistema le manda la señal " + cod(D.ejecucion.senal) + (SENALES[D.ejecucion.senal] || ".");
      if (/\bexit\(/.test(lineas[F.linea - 1] || "")) return "La línea " + F.linea + " termina el programa en el acto, con el código de salida " + cod(D.ejecucion.codigo_salida) + ".";
      const ult = pasos[pasos.length - 1].monton || [], perdidos = ult.filter(b => b.vivo && !(F.eventos || []).some(e => e.tipo === "libera" && e.dir === b.dir)).length;
      const conVariables = pasos[pasos.length - 1].pila.some(m => m.variables.length);
      return "main ha terminado: su marco desaparece de la pila" + (conVariables ? ", y con él todas sus variables" : "") +
        (libera ? ". Rust libera " + (libera === 1 ? "el bloque del montón que tenía dueña" : "los " + libera + " bloques del montón que tenían dueña") + ", sin que nadie se lo pida" : "") + (perdidos ? ". En el montón " + (perdidos === 1 ? "se queda un bloque" : "se quedan " + perdidos + " bloques") + " <b>sin liberar</b>" : "") +
        ". El programa acaba con el código de salida " + cod(D.ejecucion.codigo_salida) + ".";
    }
    const p = pasos[i], out = [];
    let a = i ? pasos[i - 1] : null;
    const antesDe = a;
    if (!a) return "El programa empieza por " + cod("main") + ". Su <b>marco</b> ya está en la pila, todavía sin variables.";
    let vu = p.vuelve || null;
    if (multi) {
      const nace = (p.hilos || []).filter(h => h.hilo !== a.hilo && !(a.hilos || []).some(x => x.hilo === h.hilo) && h.estado === "nuevo").map(h => h.hilo);
      if (nace.length) out.push("Nace el <b>hilo " + nace[0] + "</b>: tiene su propia pila, y todavía no ha empezado.");
      if (vu && vu.hilo) {
        out.push("El <b>hilo " + vu.hilo + "</b> termina" + (vu.valor && vu.valor.clase !== "otro" ? ", y deja " + cod(texto(vu.valor)) + " para quien tenga su recibo" : "") + ". Su pila desaparece.");
        vu = null;
      }
      if (p.hilo !== a.hilo) {
        if (vu) out.push("La closure termina: su marco desaparece de la pila.");
        vu = null;
        const x = (p.hilos || []).find(h => h.hilo === a.hilo);
        if (x && x.estado === "espera") {
          const t = (lineas[x.pila[0].linea - 1] || "").trim();
          out.push("El hilo " + x.hilo + " se queda <b>esperando</b> en la línea " + x.pila[0].linea + (/\.join\(\)/.test(t) ? ", hasta que el otro termine" : /\.lock\(\)/.test(t) ? ": el cucharón lo tiene otro" : /recv\(\)|^for .* in &?rx\b/.test(t) ? ": por el canal no ha llegado nada" : /^\}\);?$|scope\(/.test(t) ? ", hasta que terminen los demás" : "") + ".");
        }
        const y = (a.hilos || []).find(h => h.hilo === p.hilo);
        if (!y || !y.pila.length) {
          out.push("Empieza el <b>hilo " + p.hilo + "</b>, por la línea " + p.linea + ".");
          const suyas = p.pila[0].variables.filter(v => v.capturada);
          if (suyas.length) out.push(lista(suyas.map(v => cod(v.nombre))) + (suyas.every(v => deOtro(v, p)) ? (suyas.length === 1 ? " se la han prestado." : " se las han prestado.") : (suyas.length === 1 ? " se la ha llevado: ahora es suya." : " se las ha llevado: ahora son suyas.")));
          if (p.escribe) out.push("En la terminal sale " + cod(p.escribe.replace(/\n/g, "↵")) + ".");
          return out.join(" ");
        }
        out.push((y.estado === "espera" || antesDe.hilos && x && x.estado === "espera" || !x ? "Sigue" : "Cambio de turno: le toca") + (y.estado !== "espera" && !(x && x.estado === "espera") && x ? " al" : " el") + " <b>hilo " + p.hilo + "</b>.");
        // desde aquí, se compara con cómo estaba este hilo
        a = Object.assign({}, a, { pila: y.pila, linea: y.pila[0].linea });
      }
    }
    if (vu && vu.pausa) {
      const f = suFuturo({ funcion: vu.funcion, variables: [] }, p), g = f && suFuturo({ funcion: vu.funcion, variables: [] }, antesDe);
      const guarda = f && f.campos.length && (!g || g.estado === "nuevo") ? f.campos.filter(c => !g || !g.campos.some(x => x.nombre === c.nombre)).map(c => cod(c.nombre + " = " + texto(c))) : [];
      out.push(cod(vu.funcion) + " no puede seguir: deja el marcapáginas en la línea " + vu.pausa + ", suelta el turno y contesta " + cod("Pending") + ". Su marco desaparece de la pila" + (guarda.length ? ", pero " + lista(guarda) + (guarda.length === 1 ? " se queda guardada" : " se quedan guardadas") + " en el montón" : "") + ".");
      // las que la estaban esperando a ella
      a.pila.filter(m => m.async && m.funcion !== vu.funcion && !p.pila.some(x => x.marco === m.marco && x.funcion === m.funcion)).forEach(m =>
        out.push("Y " + cod(m.funcion) + ", que la estaba esperando, tampoco puede seguir: deja el suyo en la línea " + m.linea + ", y su marco se va también."));
    }
    else if (vu) out.push((vu.funcion.startsWith("closure de ") ? "La closure" : cod(vu.funcion)) + " termina" + (vu.valor && vu.valor.clase !== "otro" ? " y devuelve " + (vu.valor.clase === "closure" ? "una closure" : cod(texto(vu.valor))) : "") + ": su marco desaparece de la pila.");
    const nuevos = Math.max(0, p.pila.length - (a.pila.length - (vu ? 1 : 0)));
    const closureDe = m => m.funcion.startsWith("closure de ");
    for (let n = nuevos - 1; n >= 0; n--) {
      const m = p.pila[n], abajo = p.pila[n + 1], args = m.variables.filter(v => v.argumento).map(v => cod(v.nombre + " = " + (v.clase === "ref" && v.vale && !destino(v.ptr, p) ? texto(v) : v.clase === "ref" || v.clase === "dyn" ? ((nombre, crudo) => (crudo ? (/^bloque /.test(nombre) ? "la dirección del " : "la dirección de ") : /^&mut /.test(v.tipo) ? "&mut " : "&") + nombre)(((destino(v.ptr, p, v.clase === "ref" && !/^&(mut )?\[/.test(v.tipo), v.tipo) || {}).nombre || v.tipo.replace(/^&(mut )?/, "")), /^\*/.test(v.tipo)) : texto(v))));
      out.push((m.async ? "Se le pregunta a " + cod(m.funcion) : closureDe(m) ? "Se llama a la closure de la línea " + m.linea : "Se llama a " + cod(m.funcion)) + (args.length ? " con " + lista(args) : "") + (abajo ? ": encima del marco de " + (closureDe(abajo) ? "la closure" : cod(abajo.funcion)) + " aparece el suyo." : "."));
    }
    const quien = vu ? (a.pila.find(f => f.marco === p.pila[0].marco) || a.pila[0]).linea : a.linea;
    const hechos = [];
    const mueven = [];
    p.pila.forEach((m, n) => {
      if (n < nuevos) return;
      const ma = a.pila.find(f => f.marco === m.marco && f.funcion === m.funcion);
      if (!ma) return;
      const viejas = Object.fromEntries(ma.variables.map(v => [clave(v), v])), ahora = new Set(m.variables.map(clave));
      m.variables.forEach(v => {
        const w = viejas[clave(v)];
        // una función async que vuelve por donde iba
        if (!w && m.async && n === 0 && /^\s*(pub )?async fn /.test(lineas[ma.linea - 1]) && m.linea > ma.linea + 1) { hechos.push("recupera " + cod(v.nombre + " = " + texto(v))); return; }
        if (!w) { if (v.clase !== "movida" && !m.variables.some(x => viejas[clave(x)] && (x.clase === "movida" && x.movida.variable === v.nombre && viejas[clave(x)].clase !== "movida" || (x.campos || []).some((c, j) => c.clase === "movida" && c.movida.variable === v.nombre && viejas[clave(x)].campos && viejas[clave(x)].campos[j] && viejas[clave(x)].campos[j].clase !== "movida")))) { const tapa = m.variables.some(x => x !== v && x.nombre === v.nombre && x.tapada);
          hechos.push((tapa ? "aparece otra variable llamada " : "aparece ") + cod(v.nombre) + (["closure", "iter", "recibo", "canal"].includes(v.clase) || /^(Ref(Mut)?|MutexGuard)</.test(v.tipo) ? ", " : ", de tipo " + cod(v.tipo) + ", con ") + (["ref", "trozo", "dyn", "closure", "iter", "funcion", "recibo", "canal"].includes(v.clase) ? "" : v.clase === "ref" ? "" : "el valor ") + dice(v, p) + (tapa ? ". La de antes sigue en su sitio, pero queda <b>tapada</b>" : ""));
          } return; }
        if (v.clase === "movida") { if (w.clase !== "movida") mueven.push(v); return; }
        if (w.clase === "movida") { hechos.push(cod(v.nombre) + " recibe otro valor, " + dice(v, p) + ". Ya se puede usar otra vez"); return; }
        if (v.campos && w.campos) v.campos.forEach((c, j) => { if (c.clase === "movida" && w.campos[j] && w.campos[j].clase !== "movida") mueven.push(Object.assign({}, c, v.clase === "enum" ? { de: v.nombre } : { nombre: v.nombre + "." + c.nombre })); });
        // lo que se cambia dentro de un Vec o de un HashMap, sin que cambien sus piezas de la pila
        if (v.clase === "vec" && w.clase === "vec" && v.ptr === w.ptr && v.len === w.len) { v.elementos.forEach((e, j) => { if (texto(e) !== texto(w.elementos[j])) hechos.push(cod(v.nombre + "[" + j + "]") + " pasa a valer " + cod(texto(e))); }); return; }
        if (v.clase === "mapa" && w.clase === "mapa" && v.ptr === w.ptr && v.len === w.len) { v.pares.forEach((p, j) => { if (texto(p.valor) !== texto(w.pares[j].valor)) hechos.push(cod(v.nombre + "[" + texto(p.clave) + "]") + " pasa a valer " + cod(texto(p.valor))); }); return; }
        if (v.clase === "rc" && w.clase === "rc" && v.ptr === w.ptr) {
          const di = t => { if (!hechos.includes(t)) hechos.push(t); };
          if (v.fuertes !== w.fuertes) di("el contador del " + cod(bloqueDe(v.ptr, p)) + " pasa a " + cod(v.fuertes));
          if (v.dentro && w.dentro && v.dentro.clase === "mutex" && v.dentro.cerrojo !== w.dentro.cerrojo) di("el cucharón del " + cod(bloqueDe(v.ptr, p)) + (v.dentro.cerrojo > 1 ? ": hay quien lo espera" : v.dentro.cerrojo ? " ya lo tiene alguien" : " queda libre"));
          if (v.dentro && w.dentro && texto(v) !== texto(w)) di("lo que hay en el " + cod(bloqueDe(v.ptr, p)) + " pasa a valer " + cod(texto(v)));
          return;
        }
        if (v.clase === "mutex" && w.clase === "mutex") {
          if (texto(v) !== texto(w)) hechos.push(cod(v.nombre) + " pasa a valer " + cod(texto(v)));
          if (v.cerrojo !== w.cerrojo) hechos.push("el cucharón de " + cod(v.nombre) + (v.cerrojo > 1 ? ": hay quien lo espera" : v.cerrojo ? " ya lo tiene alguien" : " queda libre"));
          return;
        }
        if (v.clase === "refcell" && w.clase === "refcell") {
          if (texto(v) !== texto(w)) hechos.push(cod(v.nombre) + " pasa a valer " + cod(texto(v)));
          if (v.prestado !== w.prestado) hechos.push("el conserje de " + cod(v.nombre) + " apunta: " + estado(v));
          return;
        }
        if (w.bytes === v.bytes) return;
        if (v.clase === "iter") { if (v.quedan && w.quedan) { const van = w.quedan.length - v.quedan.length; if (van > 0) hechos.push("de " + cod(v.nombre) + (van === 1 ? " sale " : " salen ") + lista(w.quedan.slice(0, van).map(x => cod(texto(x))))); } return; }
        if (v.clase === "closure") return;
        if (v.elementos && w.elementos && v.clase === "array") v.elementos.forEach((e, j) => { if (w.elementos[j] && w.elementos[j].bytes !== e.bytes) hechos.push(cod(v.nombre + "[" + j + "]") + " pasa a valer " + cod(texto(e))); });
        else if (v.campos && w.campos && (v.clase !== "enum" || (v.variante === w.variante && v.campos.length))) v.campos.forEach((c, j) => { if (w.campos[j] && w.campos[j].bytes !== c.bytes && c.clase !== "movida") hechos.push(cod(v.nombre + "." + c.nombre) + " pasa a valer " + cod(texto(c))); });
        else hechos.push(cod(v.nombre) + " pasa a valer " + (["string", "vec", "mapa"].includes(v.clase) ? cod(texto(v)) : dice(v, p)));
      });
      if (n === 0) {
        const van = ma.variables.filter(v => !ahora.has(clave(v))).map(v => cod(v.nombre));
        if (van.length) hechos.push(lista(van) + (van.length === 1 ? " desaparece" : " desaparecen") + ": aquí se cierran las { } en las que " + (van.length === 1 ? "vivía" : "vivían") +
          (ma.variables.some(v => !ahora.has(clave(v)) && m.variables.some(x => x.nombre === v.nombre)) ? ". Vuelve a verse la que estaba tapada" : ""));
      }
    });
    mueven.filter(v => v.movida.funcion === "drop").forEach(v => hechos.unshift(cod(v.nombre) + " se entrega a " + cod("drop") + ", que la hace desaparecer. Desde aquí, el compilador no deja usar " + cod(v.nombre)));
    mueven.filter(v => v.movida.funcion !== "drop").forEach(v => hechos.push(v.movida.closure ? "la closure se lleva " + cod(v.nombre) + ", y desde aquí el compilador no deja usarla" : v.movida.monton ? cod(v.nombre) + " se <b>mueve</b> al montón. Desde aquí, el compilador no deja usar " + cod(v.nombre) : v.movida.devuelve ? cod(v.nombre) + " se mueve: se va con el resultado de la función" : v.movida.bucle
      ? "el " + cod("for") + " se queda con " + cod(v.nombre) + ", y va entregando lo que tiene dentro. Desde aquí, el compilador no deja usar " + cod(v.nombre) : v.movida.dentro
      ? cod(v.nombre) + " se <b>mueve</b> dentro de " + cod(v.movida.variable) + ", que pasa a ser su dueña. Desde aquí, el compilador no deja usar " + cod(v.nombre) : construye(v.movida)
      ? cod(v.nombre) + " se <b>mueve</b>: ahora está dentro de " + cod(v.movida.funcion + "(…)") + ". Desde aquí, el compilador no deja usar " + cod(v.nombre) : v.movida.funcion
      ? cod(v.nombre) + " se entrega a " + cod(v.movida.funcion) + ", que pasa a ser su dueña. Desde aquí, el compilador no deja usar " + cod(v.nombre)
      : (v.de ? "lo que " + cod(v.de) + " lleva dentro se <b>mueve</b>" : cod(v.nombre) + " se <b>mueve</b>") + (v.movida.variable ? " a " + cod(v.movida.variable) : "") + ". Se " + (v.tam === 1 ? "copia su byte" : "copian sus " + v.tam + " bytes") + (["String", "Vec"].some(x => (v.tipo || "").startsWith(x)) ? "; en el montón no se toca nada, pero la dueña " : ", y la dueña ") + (v.movida.variable ? "es ahora " + cod(v.movida.variable) : "cambia") + ". Desde aquí, el compilador no deja usar " + cod(v.de || v.nombre)));
    // un bloque que no es de nadie (se pide y se devuelve a mano, con punteros crudos)
    (p.monton || []).forEach(b => {
      const w = (antesDe.monton || []).find(x => x.dir === b.dir && x.vivo);
      if (w && b.vivo && b.uno && w.uno && b.elementos && w.elementos && !duenos(b, p).length && texto(b.elementos[0]) !== texto(w.elementos[0])) hechos.push("lo que hay en el " + cod(bloqueDe(b.dir, p)) + " pasa a valer " + cod(texto(b.elementos[0])));
    });
    (p.eventos || []).forEach(e => {
      // un HashMap que se llena se muda a un bloque con más casillas
      const mudado = e.tipo === "libera" && p.pila[0].variables.find(v => v.clase === "mapa" && v.ptr !== e.dir && a.pila.some(m => m.variables.some(w => clave(w) === clave(v) && w.clase === "mapa" && w.ptr === e.dir)));
      if (mudado) hechos.push(cod(mudado.nombre) + " no tenía más sitio: se muda a otro bloque, con " + mudado.casillas + " casillas, y se <b>libera</b> el " + cod(bloqueDe(e.dir, p)));
      else if (e.tipo === "libera") hechos.push("se <b>libera</b> el " + cod(bloqueDe(e.dir, p)) + " del montón" + (duenos(antesDe.monton.find(b => b.dir === e.dir) || {}, antesDe).length ? ": su dueña desaparece" : ""));
      if (e.tipo === "crece") hechos.push("el bloque crece hasta " + e.tam + " bytes" + (e.antes !== e.dir ? ": no cabía donde estaba, así que se copia a otro sitio y se libera el viejo" : ", sin moverse de sitio"));
    });
    const ctl = nuevos > 0 || (p.hilo !== antesDe.hilo && a.linea === p.linea) || (vu && !/^(\} else )?(if|while) /.test((lineas[quien - 1] || "").trim())) ? "" : control(quien, p.linea, p);
    if (ctl) hechos.unshift(ctl);
    // lo que entra en un canal y lo que sale de él
    const ca = (antesDe.canales || [])[0], cp = (p.canales || [])[0];
    if (ca && cp) {
      const x = ca.elementos.map(texto), y = cp.elementos.map(texto);
      if (y.length > x.length) hechos.push("entra en el canal " + lista(y.slice(x.length).map(cod)));
      else if (y.length < x.length) hechos.push("sale del canal " + lista(x.slice(0, x.length - y.length).map(cod)));
    } else if (ca && !cp) hechos.push("el canal ya no lo usa nadie: se cierra del todo");
    if (leeEn[i]) hechos.unshift("lee de la entrada lo que escribe el usuario: " + cod(leeEn[i].replace(/\n$/, "↵")));
    if (hechos.length) out.push("Línea " + quien + ": " + hechos.join("; ") + ".");
    if (p.escribe) out.push("La línea " + quien + " escribe " + cod(p.escribe.replace(/\n/g, "↵")) + " en la terminal.");
    // la última expresión de una función, o su return: de ahí sale lo que devuelve
    const t = (lineas[a.linea - 1] || "").trim(), sale = t.match(/(?:^| => )return\b ?(.*?)[;,]$/);
    if (!out.length && p.pila[0].funcion !== "main" && /^\s*\}$/.test(lineas[p.linea - 1] || "")) {
      if (sale) out.push("Línea " + a.linea + ": " + cod("return") + " termina " + cod(p.pila[0].funcion) + " aquí mismo" + (sale[1] ? ", y su resultado es " + cod(sale[1]) : "") + ".");
      else if (/^[})]+$/.test(t)) out.push("Se cierran las { }: " + cod(p.pila[0].funcion) + " ya tiene su resultado.");
      else if (!/[;{]$/.test(t) && !/^[})\],]+$/.test(t)) out.push("Línea " + a.linea + ": " + cod((t.match(/ => (.+?),?$/) || [0, t])[1]) + " es el resultado de " + cod(p.pila[0].funcion) + ".");
    }
    if (!out.length) out.push("Línea " + a.linea + ": no cambia nada de lo que se ve en la memoria.");
    return out.join(" ");
  }

  function pinta() {
    const n = q(".tc-narr");
    if (!compila) {
      const m = k ? marcas[k - 1] : null;
      pintaCodigo(m ? m.linea : null, lapiz ? "aviso" : "error");
      q(".tc-donde").textContent = T.donde || (lapiz ? "con Clippy" : "no compila");
      pintaTerminal(0, false);
    } else if (enMiri()) {
      const m = marcasMiri[k - deMiri - 1];
      q(".tc-caja-mem").style.display = "none";
      pintaCodigo(m ? m.linea : null, "error");
      q(".tc-donde").textContent = "con Miri";
      pintaTerminal();
    } else {
      q(".tc-caja-mem").style.display = "";
      const fin = k === pasos.length, paso = pasos[Math.min(k, pasos.length - 1)], roto = fin && (D.fin.panico || D.ejecucion.senal);
      enHilos = fin ? null : paso.hilos || null;
      quienVa = !fin && multi ? paso.hilo : "";
      pintaCodigo(fin ? (roto ? D.fin.panico || D.fin.linea : null) : paso.linea, roto ? "error" : null);
      q(".tc-donde").textContent = fin ? (roto ? "se para" : "ha terminado") : (multi ? "hilo " + paso.hilo + ": " : "va a ejecutar la ") + "línea " + paso.linea;
      pintaTerminal(fin ? pasos.length : k + 1, fin);
      if (fin) { q(".tc-mem").innerHTML = '<p class="tc-vacio">La memoria está vacía: el programa ha terminado.</p>'; q(".tc-mem-tam").textContent = ""; }
      else pintaMemoria(paso, k > 0 ? pasos[k - 1] : null);
    }
    n.innerHTML = narra(k) + (notas[k + 1] ? " " + notas[k + 1] : "");
    n.classList.toggle("error", !T.bien && (!compila && !lapiz || enMiri() && !miri.ok || (compila && k === pasos.length && !!D.fin.panico)));
    q(".tc-cuenta").textContent = "paso " + (k - inicio + 1) + " de " + (total - inicio);
    q(".atras").disabled = k === inicio;
    q(".paso").disabled = k === total - 1;
  }
  const para = () => { clearInterval(timer); timer = null; q(".repro").textContent = "Reproducir"; };
  q(".paso").onclick = () => { para(); if (k < total - 1) { k++; pinta(); } };
  q(".atras").onclick = () => { para(); if (k > inicio) { k--; pinta(); } };
  q(".reini").onclick = () => { para(); k = inicio; pinta(); };
  q(".repro").onclick = () => {
    if (timer) return para();
    if (k === total - 1) k = inicio;
    q(".repro").textContent = "Pausa";
    timer = setInterval(() => { if (k >= total - 1) return para(); k++; pinta(); }, 1600);
  };
  pinta();
}

export { dibuja, colorea, TRADUCE };
export default { render };
