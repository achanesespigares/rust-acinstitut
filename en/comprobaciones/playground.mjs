// playground.mjs · un Rust Playground de mentira, con el cargo de este ordenador: contesta a las mismas peticiones que manda el
// laboratorio (widgets/laboratorio.mjs) y con la misma forma. Así se prueban todos los programas sin cansar al de verdad, que se
// prueba aparte con unos pocos (laboratorio.cjs --de-verdad).
import { spawn } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import os from "node:os";

const ESTABLE = "1.100.1", NOCTURNO = "nightly-2026-12-10";
const PROY = path.join(os.tmpdir(), "playground-de-mentira", "playground");
const corre = (args, { rust = ESTABLE, tope = 60000 } = {}) => new Promise(ok => {
  const p = spawn("cargo", args, { cwd: PROY, detached: true, env: { ...process.env, RUSTUP_TOOLCHAIN: rust, CARGO_TERM_COLOR: "never", RUST_BACKTRACE: "0" } });
  let out = "", err = "";
  const reloj = setTimeout(() => { try { process.kill(-p.pid, "SIGKILL"); } catch { /* ya ha acabado */ } }, tope);
  p.stdout.on("data", b => { if (out.length < 1e6) out += b; });
  p.stderr.on("data", b => { if (err.length < 1e6) err += b; });
  p.stdin.end();
  p.on("close", (codigo, senal) => { clearTimeout(reloj); ok({ codigo, senal, out, err: err.replaceAll(PROY, "/playground") }); });
});
let cola = Promise.resolve();      // una petición detrás de otra: comparten el proyecto

export const versiones = { stable: { rustc: { version: ESTABLE } } };
export function contesta(ruta, c) {
  const turno = cola.then(async () => {
    if (!fs.existsSync(path.join(PROY, "src"))) { fs.mkdirSync(path.join(PROY, "src"), { recursive: true }); fs.writeFileSync(path.join(PROY, "Cargo.toml"), '[package]\nname = "playground"\nversion = "0.0.1"\nedition = "2024"\n'); }
    fs.writeFileSync(path.join(PROY, "src", "main.rs"), c.code);
    const r = ruta === "execute" ? await corre(["run"], { tope: 20000 }) : ruta === "clippy" ? await corre(["clippy"]) : ruta === "miri" ? await corre(["miri", "run"], { rust: NOCTURNO }) : await corre(["fmt"]);
    const senal = /\(signal: (\d+)/.exec(r.err);
    const dice = r.senal ? "Exited with signal 9 (SIGKILL): kill program" : senal ? `Exited with signal ${senal[1]}` : "Exited with status " + r.codigo;
    const cuerpo = { success: r.codigo === 0, stdout: r.out, stderr: r.err };
    if (ruta === "format") cuerpo.code = fs.readFileSync(path.join(PROY, "src", "main.rs"), "utf8");
    cuerpo[ruta === "execute" || ruta === "format" ? "exitDetail" : "exit_detail"] = dice;
    return cuerpo;
  });
  cola = turno.catch(() => {});
  return turno;
}
