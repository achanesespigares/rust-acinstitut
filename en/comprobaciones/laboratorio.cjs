// laboratorio.cjs · ejecuta en Chromium todos los ejemplos del laboratorio tal cual, hasta el último paso, y unos cuantos programas
// que se escriben en él, con los cuatro botones: Run, Clippy, Miri y Format. Con la web servida:
//     node en/comprobaciones/laboratorio.cjs [http://localhost:8123/en] [--de-verdad]
// El Rust Playground lo hace el cargo de este ordenador (playground.mjs), salvo con --de-verdad, que manda unos pocos programas a
// play.rust-lang.org.
const { chromium } = require('playwright');
const DV = process.argv.includes('--de-verdad');
const BASE = process.argv.slice(2).find(a => a.startsWith('http')) || 'http://localhost:8123/en';
const ES = /[¿¡]|[áéíóú]|\b(línea|paso|pasos|montón|pila|aviso|función|ejecuta|del|los|las|una|que|con|para|sin|compila|programa|señal|código|pánico)\b/i;
const QUIJOTE = /SEÑOR|señor|Él|él|sí|SÍ|née|façade|soufflé|jalapeño|éclair|élan|über|ñ|'[¡íé]'|Quixote|En un lugar/;
const M = 'fn main() {\n';
const PROPIOS = {
  'changed': [M + '    let rows = 3 + 2;\n    println!("{rows}");\n}', '.lab-ejecuta'],
  'syntax': [M + '    let x = 3\n    println!("{x}");\n}', '.lab-ejecuta'],
  'moved': [M + '    let a = String::from("tea");\n    let b = a;\n    println!("{a} {b}");\n}', '.lab-ejecuta'],
  'warning': [M + '    let x = 3;\n}', '.lab-ejecuta'],
  'two warnings': [M + '    let x = 3;\n    let mut y = 4;\n    println!("{y}");\n}', '.lab-ejecuta'],
  'panic': [M + '    let v = [1, 2];\n    let i = v.len();\n    println!("before");\n    println!("{}", v[i]);\n}', '.lab-ejecuta'],
  'panic and warning': [M + '    let x = 3;\n    let n: Option<i32> = None;\n    println!("{}", n.unwrap());\n}', '.lab-ejecuta'],
  'exit code': [M + '    std::process::exit(3);\n}', '.lab-ejecuta'],
  'signal': [M + '    std::process::abort();\n}', '.lab-ejecuta'],
  'endless': [M + '    let mut n = 0u64;\n    loop {\n        n = n.wrapping_add(1);\n        if n == 1 << 63 { break; }\n    }\n}', '.lab-ejecuta'],
  'clippy, nothing': [M + '    println!("fine");\n}', '.lab-clippy'],
  'clippy, one': [M + '    let v: Vec<i32> = Vec::new();\n    if v.len() == 0 {\n        println!("empty");\n    }\n}', '.lab-clippy'],
  'clippy, several': [M + '    let v = vec![1, 2];\n    if v.len() == 0 {\n        return ();\n    }\n    for i in 0..v.len() {\n        println!("{}", v[i]);\n    }\n}', '.lab-clippy'],
  'clippy, broken': [M + '    let x: i32 = "a";\n}', '.lab-clippy'],
  'miri, clean': [M + '    println!("fine");\n}', '.lab-miri'],
  'miri, dangling': [M + '    let p: *const i32;\n    {\n        let b = Box::new(3);\n        p = &*b;\n    }\n    println!("{}", unsafe { *p });\n}', '.lab-miri'],
  'miri, panic': [M + '    let v = [1, 2];\n    let i = v.len();\n    println!("{}", v[i]);\n}', '.lab-miri'],
  'miri, broken': [M + '    let x: i32 = "a";\n}', '.lab-miri'],
  'format': ['fn main(){let x=3;println!("{x}");}', '.lab-formato'],
  'format, nothing': [M + '    println!("fine");\n}\n', '.lab-formato'],
  'format, broken': ['fn main( {', '.lab-formato'],
};
const POCOS = ['changed', 'moved', 'panic', 'clippy, one', 'miri, dangling', 'format'];
(async () => {
  const { contesta, versiones } = await import('./playground.mjs');
  const b = await chromium.launch(DV && process.env.HTTPS_PROXY ? { proxy: { server: process.env.HTTPS_PROXY, bypass: 'localhost' } } : {});
  let mal = 0, peticiones = 0;
  for (const w of DV ? [1280] : [1280, 390]) {
    const p = await (await b.newContext({ viewport: { width: w, height: 1000 }, ignoreHTTPSErrors: DV })).newPage();
    if (!DV) await p.route('https://play.rust-lang.org/**', async r => {
      const ruta = new URL(r.request().url()).pathname.slice(1);
      peticiones++;
      const cabeceras = { 'access-control-allow-origin': '*', 'access-control-allow-headers': '*' };
      await r.fulfill({ json: ruta === 'meta/versions' ? versiones : await contesta(ruta, JSON.parse(r.request().postData())), headers: cabeceras });
    });
    else p.on('request', r => { if (r.url().includes('play.rust-lang.org')) peticiones++; });
    p.on('console', m => { if (m.type() === 'error' && !/jsdelivr|net::ERR_/.test(m.text())) { mal++; console.log('  consola:', m.text().slice(0, 200)); } });
    p.on('pageerror', e => { mal++; console.log('  error:', e.message.slice(0, 200)); });
    await p.goto(BASE + '/chapters/lab');
    await p.locator('.lab-ej option').nth(5).waitFor({ state: 'attached' });
    const lab = p.locator('.lab');
    const libre = () => p.waitForFunction(() => { const q = r => { for (const e of r.querySelectorAll('*')) { if (e.matches('.lab .lab-ejecuta')) return e; if (e.shadowRoot) { const x = q(e.shadowRoot); if (x) return x; } } return null; }; return !q(document).disabled; }, null, { timeout: 120000 });
    const corre = async boton => {
      await p.locator('.lab ' + boton).click();
      await libre();
      return lab.evaluate(el => {
        const t = new Set(), narr = [], res = el.querySelector('.lab-salida');
        const coge = () => { res.innerText.split('\n').forEach(l => l.trim() && t.add(l.trim())); const n = res.querySelector('.tc-narr'); if (n) narr.push(n.innerText); };
        coge();
        const s = res.querySelector('.paso'); let k = 0;
        if (s) while (!s.disabled && k++ < 2100) { s.click(); coge(); }
        return { k, fin: !s || s.disabled, visor: !!s, t: [...t], narr, aviso: res.querySelector('.lab-aviso')?.innerText || '', ancho: el.scrollWidth > el.clientWidth + 1 };
      });
    };
    const espanol = r => r.t.filter(x => ES.test(x) && !QUIJOTE.test(x));
    if (!DV) {
      const ops = await p.locator('.lab-ej option').evaluateAll(o => o.map(x => [x.value, x.textContent]));
      let bien = 0, pasos = 0;
      for (const [v, nombre] of ops) {
        await p.locator('.lab-ej').selectOption(v);
        await libre();
        const r = await corre(/for Miri/.test(nombre) ? '.lab-miri' : /for Clippy/.test(nombre) ? '.lab-clippy' : '.lab-ejecuta'), es = espanol(r);
        // lo que dice de cada programa tiene que cuadrar con lo que pone en la lista
        const cuadra = /doesn't compile/.test(nombre) === /doesn't accept it/.test(r.narr[0] || '');
        if (r.fin && r.visor && !r.ancho && !es.length && cuadra) { bien++; pasos += r.k; } else { mal++; console.log(w, '✗', nombre, r.fin ? '' : 'no llega al final', r.ancho ? 'se sale' : '', cuadra ? '' : 'no cuadra: ' + (r.narr[0] || r.aviso).slice(0, 160), es.slice(0, 3)); }
      }
      console.log(w, bien, 'de', ops.length, 'ejemplos hasta el final,', pasos, 'pasos');
    }
    for (const [n, [cod, boton]] of Object.entries(PROPIOS).filter(([n]) => !DV || POCOS.includes(n))) {
      await p.locator('.lab-cod').fill(cod);
      const r = await corre(boton), es = espanol(r);
      if (es.length || !r.fin || r.ancho || (!r.visor && !r.aviso)) mal++;
      if (w === 1280) console.log(`\n[${n}] ` + (r.narr.length ? r.narr.join('\n   ') : r.aviso) + '\n   · ' + r.t.slice(-4).join(' ⏎ ') + (es.length ? '\n   ES? ' + es : ''));
    }
    const d = await p.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    if (d > 0) mal++;
    console.log(w, 'desborde', d);
  }
  await b.close();
  console.log(peticiones, 'peticiones.', mal ? '✗ ' + mal + ' problemas' : '✓ sin problemas');
  process.exitCode = mal ? 1 : 0;
})();
