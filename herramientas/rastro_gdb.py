"""rastro_gdb.py · se ejecuta DENTRO de gdb y traza un programa de Rust.

Después de cada línea del programa guarda:
  - la línea que se va a ejecutar,
  - la pila: un marco por cada llamada, con sus variables (tipo, tamaño, dirección, bytes y valor),
  - el montón: los bloques que ha pedido el programa, y si ya se han liberado,
  - lo que ha escrito el programa hasta ese momento.

Lo lee todo de la memoria del programa de verdad: no calcula nada. Los tipos (&str, &mut i32,
Box<u8>…) los da el compilador (trazar.py los saca del MIR), porque gdb no distingue una
referencia de un puntero cualquiera.

Variables de entorno: RASTRO_FUENTE (el .rs, con su ruta), RASTRO_JSON (dónde guardar la traza),
RASTRO_SALIDA (lo que escribe el programa), RASTRO_ENTRADA (opcional), RASTRO_TIPOS (los tipos, en
JSON) y RASTRO_MAX (pasos como mucho).
"""
import json
import math
import os
import re
import traceback
import struct

import gdb

FUENTE = os.path.realpath(os.environ["RASTRO_FUENTE"])
SALIDA = os.environ["RASTRO_SALIDA"]
ENTRADA = os.environ.get("RASTRO_ENTRADA")
MAX = int(os.environ.get("RASTRO_MAX", "2000"))
MIR = json.load(open(os.environ["RASTRO_TIPOS"]))
TIPOS = MIR["tipos"]                                     # "nombre:línea" → tipo
MUEVE = MIR["mueve"]                                     # qué variable pierde su valor, en qué línea, y adónde va
REVIVE = MIR["revive"]                                   # en qué línea recibe otro valor
CAMBIA = MIR["cambia"]                                   # qué tiene prestado una closure para cambiarlo
LINEAS = open(FUENTE, encoding="utf-8").read().split("\n")
# de qué tipos se guardan cajas (Box) dentro de otros datos: gdb no distingue un Box de un préstamo
EN_BOX = set(re.findall(r"Box<(\w+)>", "\n".join(LINEAS)))
CRUDOS = re.search(r"\*(mut|const) |&raw ", "\n".join(LINEAS)) is not None      # usa punteros crudos
CAJA = "programa"                                         # el nombre del crate
# un programa con hilos: solo corre uno a la vez, y siempre en el mismo orden (ver «los hilos»)
HILOS = any("thread::" in t for t in LINEAS)
ORDEN = list(os.environ.get("RASTRO_ORDEN", ""))          # de quién es cada paso, a partir de que hay dos («1122»)

for orden in ("set pagination off", "set confirm off", "set width 0", "set print pretty off",
              "set disable-randomization on", "set debuginfod enabled off",
              "set debug-file-directory /nonexistent/mirar-y-ver-rust", "unset environment"):
    gdb.execute(orden)


def es_del_programa(sal):
    return sal.symtab is not None and sal.symtab.fullname() == FUENTE


def registro(nombre):
    return int(gdb.selected_frame().read_register(nombre)) & (2**64 - 1)


# ── el montón ───────────────────────────────────────────────────────────────────────────────────────
monton, eventos, cuenta = {}, [], [0]
CLASES = {1: "pide", 2: "pide", 3: "crece", 4: "libera"}


def de_quien():
    """¿Lo pide el programa, o la biblioteca por su cuenta (por ejemplo, el búfer de println!)?"""
    f, n = gdb.newest_frame(), 0
    while f is not None and n < 60:
        if es_del_programa(f.find_sal()):
            return True
        nombre = f.name() or ""
        if re.match(r"<?(std::|&?std::)", nombre) and "collections" not in nombre:
            return False
        f, n = f.older(), n + 1
    return False


class Vigia(gdb.Breakpoint):
    def stop(self):
        tipo, p, tam, antes = (registro(r) for r in ("rdi", "rsi", "rdx", "rcx"))
        tipo &= 0xFFFFFFFF
        cuenta[0] += 1
        suyo = de_quien()
        if tipo in (1, 2):
            monton[p] = {"tam": tam, "vivo": True, "orden": cuenta[0], "suyo": suyo}
        elif tipo == 3:
            viejo = monton.get(antes, {"suyo": suyo})
            suyo = suyo or viejo["suyo"]
            if p != antes:
                if antes in monton:
                    monton[antes] = dict(viejo, vivo=False)
                monton[p] = {"tam": tam, "vivo": True, "orden": cuenta[0], "suyo": suyo}
            else:
                monton[p] = dict({"orden": cuenta[0]}, **dict(viejo, tam=tam, vivo=True, suyo=suyo))
        elif p in monton:
            # un bloque que pidió la biblioteca (fs::read_to_string) pero que suelta el programa
            suyo = monton[p]["suyo"] or de_quien()
            monton[p]["vivo"] = False
        else:
            return False
        if suyo:
            eventos.append({"tipo": CLASES[tipo], "dir": p, "tam": tam, "antes": antes if tipo == 3 else None})
        return False


panico = []


class Panico(gdb.Breakpoint):
    """Cuando el programa entra en pánico: se apunta la línea del programa y se sigue."""
    def stop(self):
        f = gdb.newest_frame()
        while f is not None and not es_del_programa(f.find_sal()):
            f = f.older()
        if f is not None and not panico:
            panico.append(f.find_sal().line)
        return True


# ── los valores ─────────────────────────────────────────────────────────────────────────────────────
def lee(direccion, n):
    return gdb.selected_inferior().read_memory(direccion, n).tobytes() if n else b""


def limpio(t):
    """El tipo como se escribe en un programa: sin rutas ni asignadores."""
    t = re.sub(r",\s*(alloc::alloc::|std::alloc::)?Global", "", str(t))
    t = re.sub(r"[\w:]*(?:\{\w+#\d+\}[\w:]*)*\{closure_env#\d+\}(<[^<>]*>)?", "closure", t)
    t = re.sub(r"\b(?:[A-Za-z_]\w*::)+(?=[A-Za-z_])", "", t)
    return re.sub(r"&'\w+ ", "&", t)


def corto(x, tam):
    if not math.isfinite(x):
        return {"inf": "inf", "-inf": "-inf"}.get(repr(x), "NaN")
    f = "<f" if tam == 4 else "<d"
    if tam == 8:
        return repr(x)
    for c in range(1, 18):
        t = f"{x:.{c}g}"
        if struct.pack(f, float(t)) == struct.pack(f, x):
            return repr(float(t))
    return repr(x)


def numero(v):
    """Un puntero o un número envueltos en uno o varios structs (NonNull, Unique, UsizeNoHighBit…)."""
    while v.type.strip_typedefs().code == gdb.TYPE_CODE_STRUCT:
        v = v[v.type.strip_typedefs().fields()[0]]
    return int(v)


def suelto(v):
    """El número que hay dentro de varios structs de un solo campo (AtomicU32, UnsafeCell…)."""
    while v.type.strip_typedefs().code == gdb.TYPE_CODE_STRUCT:
        v = v[next(f for f in v.type.strip_typedefs().fields() if f.type.sizeof)]
    return int(v)


canales = {}      # dónde está el canal → su valor en gdb


def apunta_canal(v):
    """Un Sender o un Receiver: se apunta dónde está su canal, para enseñar lo que hay dentro."""
    x = re.search(r"0x[0-9a-f]+", str(v))
    if x and int(x.group(), 16) not in canales:
        m = re.match(r"std::sync::(?:mpsc|mpmc)::(?:Sender|Receiver)<(.*)>$", str(v.type.strip_typedefs()))
        try:
            t = gdb.lookup_type(f"std::sync::mpmc::counter::Counter<std::sync::mpmc::list::Channel<{m.group(1)}>>")
        except gdb.error:
            return
        canales[int(x.group(), 16)] = t


def los_canales():
    """Lo que hay en cada canal, esperando a que alguien lo recoja (en su primer bloque: 31 sitios)."""
    out = []
    for p, t in canales.items():
        try:
            c = gdb.Value(p).cast(t.pointer()).dereference()
            if not suelto(c["senders"]) and not suelto(c["receivers"]):      # ya no tiene a nadie: se ha liberado
                continue
            c = c["chan"]
            ini, fin_ = suelto(c["head"]["value"]["index"]) >> 1, suelto(c["tail"]["value"]["index"]) >> 1
            elementos = []
            if fin_ > ini:
                bloque = c["head"]["value"]["block"]
                while bloque.type.strip_typedefs().code == gdb.TYPE_CODE_STRUCT:
                    bloque = bloque[next(f for f in bloque.type.strip_typedefs().fields() if f.type.sizeof)]
                for i in range(ini, min(fin_, ini + 8)):
                    x = bloque.dereference()["slots"][i % 32]["msg"]["value"]["value"]
                    while [f.name for f in x.type.strip_typedefs().fields()] in (["uninit", "value"], ["value"]):
                        x = x["value"]
                    elementos.append(valor(x))
            out.append({"elementos": elementos})
        except (gdb.error, gdb.MemoryError, KeyError) as e:
            print("rastro: un canal que no se deja leer:", e)
    return out


def vec_de(v):
    """(puntero, capacidad, longitud) de un Vec."""
    dentro = v["buf"]["inner"]
    return numero(dentro["ptr"]), numero(dentro["cap"]), int(v["len"])


def escalares(t, base=0):
    """Los números sueltos de los que está hecho un tipo: (desplazamiento, tamaño, ¿con decimales?)."""
    t = t.strip_typedefs()
    if t.code != gdb.TYPE_CODE_STRUCT:
        return [(base, t.sizeof, t.code == gdb.TYPE_CODE_FLT)] if t.sizeof else []
    out = []
    for f in t.fields():
        if f.name is None:
            return None     # un enum dentro de otro tipo
        x = escalares(f.type, base + f.bitpos // 8)
        if x is None:
            return None
        out += x
    return sorted(out)


def pareja(t):
    """Si este tipo se guarda como dos números sueltos, cuáles son. Es como lo mira Rust al devolverlo:
    un struct con dos números, o un enum con la etiqueta y un número que va siempre en el mismo sitio."""
    t = t.strip_typedefs()
    if t.code != gdb.TYPE_CODE_STRUCT or t.sizeof > 16:
        return None
    campos = t.fields()
    if campos and campos[0].name is None and campos[0].artificial:
        eti = (campos[0].bitpos // 8, campos[0].type.sizeof, False)
        dentro = [escalares(f.type, f.bitpos // 8) for f in campos[1:]]
        if None in dentro or any(len(x) > 1 for x in dentro):
            return None
        sueltos = {x[0] for x in dentro if x}
        return [eti, sueltos.pop()] if len(sueltos) == 1 and eti[0] + eti[1] <= min(x[0] for x in sueltos) else None
    x = escalares(t)
    return x if x and len(x) == 2 else None


def devuelto(t):
    """Lo que acaba de devolver una función de este tipo, o None si no se puede saber. gdb lo lee como
    si fuera C, y Rust no reparte los registros igual: los dos números de una pareja van cada uno en
    el suyo (rax y rdx, o xmm0 y xmm1 si llevan decimales)."""
    t = t.strip_typedefs()
    par = pareja(t)
    if par:
        f, bytes_ = gdb.selected_frame(), bytearray(t.sizeof)
        enteros, reales = ["rax", "rdx"], ["xmm0", "xmm1"]
        for desp, tam, real in par:
            n = int(f.read_register(reales.pop(0))["v2_int64"][0]) if real else int(f.read_register(enteros.pop(0)))
            bytes_[desp:desp + tam] = (n % 2 ** 64).to_bytes(8, "little")[:tam]
        return gdb.Value(bytes(bytes_), t)
    if t.code in (gdb.TYPE_CODE_STRUCT, gdb.TYPE_CODE_UNION, gdb.TYPE_CODE_ARRAY) and 8 < t.sizeof <= 16 and not (
            t.code == gdb.TYPE_CODE_STRUCT and all(f.type.sizeof == 8 and f.name for f in t.fields())):
        return None
    return gdb.history(0)


def variante(v, t):
    """De las opciones de un enum, la que toca: la segunda, si gdb ya lo ha averiguado; si no, la que escribe."""
    campos = t.fields()
    if len(campos) == 2:
        return campos[1]
    m = re.match(r"(\w+)", str(v).removeprefix(str(t) + "::"))
    return next((f for f in campos[1:] if m and f.name == m.group(1)), None)


def futuro(d, v, t, hondo):
    """Lo que devuelve una función async: un enum que escribe el compilador, con una opción por cada
    sitio en el que se puede parar (Suspend0, Suspend1…) y, en cada una, las variables que hay que guardar."""
    nombre = re.match(rf"(?:{CAJA}::)?(.*?)::\{{async_(fn|block)_env#\d+\}}", str(t))
    funcion = nombre.group(1).split("::")[-1]
    fuera = "::" in nombre.group(1)      # no es del programa: de «minutos» basta saber que se la espera
    # el estado: 0, sin empezar; 1, terminado; 2, roto por un pánico; desde el 3, parado en un .await
    # (se lee a mano: gdb, al mirar un valor, solo enseña la opción que toca, sin la etiqueta)
    t = gdb.lookup_type(str(t))
    eti, *opciones = t.fields()
    estado = int.from_bytes(lee(d["dir"] + eti.bitpos // 8, eti.type.sizeof), "little")
    var = next(f for f in opciones if f.name == str(estado))
    d.update(clase="futuro", funcion=funcion if nombre.group(2) == "fn" else f"async de {funcion}", campos=[])
    d["estado"] = {0: "nuevo", 1: "hecho", 2: "roto"}.get(estado, "parado")
    if d["estado"] in ("nuevo", "parado"):
        dentro = gdb.Value(d["dir"] + var.bitpos // 8).cast(var.type.pointer()).dereference()
        for f in var.type.fields():
            if f.name == "__awaitee" and not fuera:
                d["espera"] = valor(dentro[f.name], hondo=hondo + 1)
            elif not f.name.startswith("_") and not (fuera and f.name in ("iter", "ha_pasado")):
                d["campos"].append(dict(valor(dentro[f.name], hondo=hondo + 1), nombre=f.name, desp=0))
    # en qué línea está parado: en el .await número k de su función
    ini = next((n for n, x in enumerate(LINEAS) if re.match(rf"\s*(pub )?async fn {funcion}\b", x)), None) if nombre.group(2) == "fn" and "::" not in nombre.group(1) else None
    if estado > 2 and ini is not None:
        paradas = [n + 1 for n in range(ini, len(LINEAS)) for _ in range(LINEAS[n].count(".await"))]
        if estado - 3 < len(paradas):
            d["linea"] = paradas[estado - 3]
    d.pop("bytes", None)      # tiene huecos con basura


presta = [False]      # el dato que se está leyendo lleva préstamos dentro: «Option<&Nodo>»


def valor(v, tipo=None, hondo=0):
    if not hondo:
        presta[0] = "&" in (tipo or "")
    t = v.type.strip_typedefs()
    nombre = str(t)
    d = {"tipo": tipo or limpio(nombre), "tam": t.sizeof, "dir": int(v.address) if v.address is not None else None}
    if d["dir"] is not None and t.sizeof:
        d["bytes"] = lee(d["dir"], t.sizeof).hex()
    c = t.code
    if nombre == "alloc::string::String":
        p, cap, n = vec_de(v["vec"])
        d.update(clase="string", ptr=p, len=n, cap=cap, texto=lee(p, min(n, 400)).decode("utf-8", "replace"))
    elif nombre.startswith("alloc::vec::Vec<"):
        dentro = t.template_argument(0)
        p, cap, n = vec_de(v)
        d.update(clase="vec", ptr=p, len=n, cap=cap)
        pp = gdb.Value(p).cast(dentro.pointer())
        d["elementos"] = [valor((pp + i).dereference(), hondo=hondo + 1) for i in range(min(n, 32))]
    elif nombre.startswith("std::collections::hash::map::HashMap<"):
        # una tabla de casillas; delante de ellas, un byte por casilla que dice si está ocupada
        tabla = v["base"]["table"]
        par = tabla.type.strip_typedefs().template_argument(0)
        dentro = tabla["table"]
        ctrl, casillas, n = numero(dentro["ctrl"]), int(dentro["bucket_mask"]) + 1, int(dentro["items"])
        pp = gdb.Value(ctrl).cast(par.pointer())
        pares = []
        for i, b in enumerate(lee(ctrl, casillas)) if casillas > 1 else []:
            if b < 0x80:
                x = (pp - i - 1).dereference()
                pares.append({"casilla": i, "clave": valor(x["__0"], hondo=hondo + 1), "valor": valor(x["__1"], hondo=hondo + 1)})
        largo = casillas * par.sizeof
        d.update(clase="mapa", ptr=ctrl - largo - -largo % 16 if casillas > 1 else ctrl, len=n, cap=n + int(dentro["growth_left"]),
                 casillas=casillas if casillas > 1 else 0, pares=sorted(pares, key=lambda x: x["clave"].get("texto") or x["clave"].get("valor") or ""))
    elif c == gdb.TYPE_CODE_STRUCT and [f.name for f in t.fields()] == ["pointer", "vtable"]:
        # un &dyn: dónde está el dato y dónde está la lista de sus métodos, que dice de qué tipo es
        # (la lista empieza por cómo se borra, cuánto ocupa y cómo se alinea; después van los métodos)
        # en la de una closure hay tres (una por Fn, FnMut y FnOnce), y alguno es el que ha escrito el programa
        for hueco in (24, 32, 40) if "dyn Fn" in d["tipo"] else (24,):
            b = gdb.block_for_pc(int.from_bytes(lee(int(v["vtable"]) + hueco, 8), "little"))
            if b is not None and b.function is not None and b.function.symtab.fullname() == FUENTE:
                break
        de = re.match(r"\s*impl\b.* for ([\w:]+)", cabecera(b.function.line)) if b is not None and b.function is not None and b.function.symtab.fullname() == FUENTE else None
        d.update(clase="dyn", ptr=int(v["pointer"]), tabla=int(v["vtable"]), de=de.group(1) if de else f"la closure de la línea {b.function.line}" if b is not None and b.function is not None and "dyn Fn" in d["tipo"] else "")
        if d["tipo"].startswith("Box<") or nombre.startswith("alloc::boxed::Box<"):
            d["caja"] = True
        # un «dyn Future»: el método de la lista (poll) dice qué función async es
        m = re.search(r"(.*::\{async_(?:fn|block))(#\d+\})$", b.function.name) if "dyn Future" in d["tipo"] + nombre.replace("core::future::future::", "") and b is not None and b.function is not None else None
        if m:
            x = gdb.Value(d["ptr"]).cast(gdb.lookup_type(m.group(1) + "_env" + m.group(2)).pointer()).dereference()
            d["dentro"] = valor(x, hondo=hondo + 1)
            d["de"] = d["dentro"]["funcion"]
    elif re.match(r"[^*&].*::\{async_(fn|block)_env#\d+\}(<.*>)?$", nombre):
        futuro(d, v, t, hondo)
    elif nombre.startswith("core::pin::Pin<"):
        # un Pin es lo que lleva dentro (un Box o un préstamo), con la promesa de no mudarlo
        x = valor(v[t.fields()[0]], "Box<>" if "::boxed::Box<" in nombre else None, hondo)
        d = dict(x, tipo=re.sub(r"\{async (?:fn )?body of (\w+).*?\}", r"\1", d["tipo"]))
    elif re.match(r"alloc::rc::Rc<", nombre) and v["ptr"]["pointer"].type.strip_typedefs().code == gdb.TYPE_CODE_PTR:
        # un Rc: la dirección de un bloque con dos contadores y, detrás, el dato
        x = v["ptr"]["pointer"].dereference()
        d.update(clase="rc", ptr=int(v["ptr"]["pointer"]), fuertes=int(x["strong"]["value"]["value"]), debiles=int(x["weak"]["value"]["value"]) - 1)
        if hondo < 2:
            d["dentro"] = valor(x["value"], hondo=hondo + 1)
    elif re.match(r"alloc::sync::Arc<", nombre) and v["ptr"]["pointer"].type.strip_typedefs().code == gdb.TYPE_CODE_PTR:
        # un Arc: como un Rc, con los contadores a prueba de hilos
        x = v["ptr"]["pointer"].dereference()
        d.update(clase="rc", ptr=int(v["ptr"]["pointer"]), fuertes=suelto(x["strong"]), debiles=suelto(x["weak"]) - 1)
        if hondo < 2:
            d["dentro"] = valor(x["data"], hondo=hondo + 1)
    elif re.match(r"std::sync::poison::mutex::Mutex<", nombre):
        # un Mutex: el dato y su cerrojo (0, abierto; 1, cerrado; 2, cerrado y con gente esperando)
        d.update(clase="mutex", cerrojo=suelto(v["inner"]["futex"]), envenenado=bool(suelto(v["poison"])), dentro=valor(v["data"]["value"], hondo=hondo + 1))
    elif re.match(r"std::sync::poison::mutex::MutexGuard<", nombre):
        x = v["lock"].dereference()["data"]["value"]
        d.update(clase="ref", ptr=int(x.address), tam_destino=x.type.sizeof, vale=valor(x, hondo=hondo + 1))
        d["tipo"] = re.sub(r"^.*MutexGuard<(?:'\w+, )?", "MutexGuard<", d["tipo"])
    elif re.match(r"std::thread::(join_handle::|scoped::)?(Scoped)?JoinHandle<", nombre):
        d.update(clase="recibo")
    elif m := re.match(r"std::sync::(?:mpsc|mpmc)::(Sender|Receiver)<", nombre):
        d.update(clase="canal", extremo="emisor" if m.group(1) == "Sender" else "receptor")
        apunta_canal(v)
    elif re.match(r"core::sync::atomic::Atomic", nombre):
        d.update(clase="entero", valor=str(suelto(v)))
    elif re.match(r"core::cell::RefCell<", nombre):
        # un RefCell: el dato y la libreta del conserje, que dice cuántos préstamos hay (-1: uno para cambiar)
        d.update(clase="refcell", prestado=int(v["borrow"]["value"]["value"]), dentro=valor(v["value"]["value"], hondo=hondo + 1))
    elif re.match(r"core::cell::Ref(Mut)?<", nombre) and v["value"]["pointer"].type.strip_typedefs().code == gdb.TYPE_CODE_PTR:
        d.update(clase="ref", ptr=int(v["value"]["pointer"]), tam_destino=v["value"]["pointer"].type.strip_typedefs().target().sizeof, vale=valor(v["value"]["pointer"].dereference(), hondo=hondo + 1))
    elif c == gdb.TYPE_CODE_STRUCT and [f.name for f in t.fields()] == ["data_ptr", "length"]:
        p, n = int(v["data_ptr"]), int(v["length"])
        d.update(clase="trozo", ptr=p, len=n)
        if re.fullmatch(r"&(mut )?str", nombre):
            d["texto"] = lee(p, min(n, 400)).decode("utf-8", "replace")
        else:
            d["elementos"] = [valor((v["data_ptr"] + i).dereference(), hondo=hondo + 1) for i in range(min(n, 32))]
    elif nombre == "core::alloc::layout::Layout":      # cuánto sitio se pide
        d.update(clase="otro", valor=f"{suelto(v['size'])} bytes")
    elif c == gdb.TYPE_CODE_PTR and t.target().strip_typedefs().code == gdb.TYPE_CODE_FUNC:
        b = gdb.block_for_pc(int(v))
        d.update(clase="funcion", valor=limpio(b.function.name) if b is not None and b.function is not None else "")
    elif c == gdb.TYPE_CODE_PTR:
        destino = t.target().strip_typedefs()
        caja = (tipo or "").startswith("Box<") or hondo and not presta[0] and limpio(destino) in EN_BOX and monton.get(int(v), {}).get("vivo")
        d.update(clase="caja" if caja else "ref", ptr=int(v), tam_destino=destino.sizeof)
        if caja:
            d["tipo"] = tipo or f"Box<{limpio(destino)}>"
        if hondo < (24 if caja else 4) and destino.sizeof and destino.code != gdb.TYPE_CODE_VOID:
            try:
                w = v.dereference()
                # también lo que hay en un bloque al que llega un puntero crudo (*mut T, capítulo 21)
                if d["clase"] == "caja" or CRUDOS and monton.get(int(v), {}).get("vivo") and monton[int(v)]["tam"] == destino.sizeof:
                    d["dentro"] = valor(w, hondo=hondo + 1)
                    if d["clase"] != "caja":
                        d["crudo"] = True
            except gdb.MemoryError:
                pass
    elif c == gdb.TYPE_CODE_ARRAY:
        n = t.range()[1] + 1
        d.update(clase="array", elementos=[valor(v[i], hondo=hondo + 1) for i in range(min(n, 32))])
    elif c == gdb.TYPE_CODE_FLT:
        d.update(clase="real", valor=corto(float(v), t.sizeof))
    elif c == gdb.TYPE_CODE_BOOL:
        d.update(clase="bool", valor="true" if int(v) else "false")
    elif nombre == "()":
        d.update(clase="otro", valor="()")
    elif c == gdb.TYPE_CODE_CHAR or nombre == "char":
        d.update(clase="char", valor=chr(int(v)))
    elif c == gdb.TYPE_CODE_INT:
        d.update(clase="entero", valor=str(int(v)))
    elif c == gdb.TYPE_CODE_STRUCT and re.search(r"::\{closure_env#\d+\}(<.*>)?$", nombre):
        # una closure es un struct con lo que captura: «_ref__x», un préstamo de x; «x», el propio x
        d["clase"] = "closure"
        d["campos"] = [dict(valor(v[f.name], hondo=hondo + 1), nombre=f.name.removeprefix("_ref__"), desp=f.bitpos // 8) for f in t.fields()]
        for x in d["campos"]:
            x["tipo"] = x["tipo"].replace("*mut ", "&mut " if x["nombre"] in CAMBIA else "&")
    elif c == gdb.TYPE_CODE_STRUCT and re.match(r"core::(slice::iter::Iter|iter::adapters::\w+::\w+|array::iter::IntoIter|ops::range::Range\w*)<", nombre):
        d["clase"] = "iter"
        x = v
        while not str(x.type.strip_typedefs()).startswith("core::slice::iter::Iter<") and any(f.name == "iter" for f in x.type.strip_typedefs().fields()):
            x = x["iter"]
        if str(x.type.strip_typedefs()).startswith("core::slice::iter::Iter<"):
            de = x.type.strip_typedefs().template_argument(0)
            p, fin_ = numero(x["ptr"]), int(x["end_or_len"])
            pp = gdb.Value(p).cast(de.pointer())
            d.update(ptr=p, quedan=[valor((pp + i).dereference(), hondo=hondo + 1) for i in range(min((fin_ - p) // de.sizeof, 32))])
    elif c == gdb.TYPE_CODE_STRUCT and nombre.startswith("("):
        d["clase"] = "tupla"
        d["campos"] = [dict(valor(v[f.name], hondo=hondo + 1), nombre=f.name[2:], desp=f.bitpos // 8) for f in t.fields()]
    elif c == gdb.TYPE_CODE_STRUCT and re.match(rf"{CAJA}::\w+(<.*>)?$", nombre) and all(f.name for f in t.fields()) and not any(f.is_base_class for f in t.fields()):
        d["clase"] = "struct"
        d["campos"] = [dict(valor(v[f.name], hondo=hondo + 1), nombre=f.name.removeprefix("__"), desp=f.bitpos // 8) for f in t.fields()]
    elif c == gdb.TYPE_CODE_ENUM and "::" in str(v):
        d.update(clase="enum", variante=str(v).split("::")[-1], campos=[])
    elif c == gdb.TYPE_CODE_STRUCT and [f.name for f in t.fields()][:1] == [None] and variante(v, t):
        # un enum con datos: gdb enseña la etiqueta (sin nombre) y la variante que toca
        eti, var = t.fields()[0], variante(v, t)
        dentro = v[var]
        d.update(clase="enum", variante=var.name)
        d["campos"] = [dict(valor(dentro[f.name], hondo=hondo + 1), nombre=f.name.removeprefix("__"), desp=(var.bitpos + f.bitpos) // 8) for f in dentro.type.fields()]
        de, n = eti.bitpos // 8, eti.type.sizeof
        # si cae encima de los datos, es que Rust la ha escondido en un valor imposible
        if d.get("bytes") and not any(x["desp"] < de + n and de < x["desp"] + x["tam"] for x in d["campos"]):
            d["etiqueta"] = {"desp": de, "tam": n, "bytes": d["bytes"][2 * de:2 * (de + n)]}
    else:
        # «Option<u8>::Some(3)» se lee mejor como se escribe: Some(3)
        d["clase"], d["valor"] = "otro", re.sub(r"\b(?:Option|Result)<.*?>::(?=None|Some|Ok|Err)", "", limpio(str(v)))
        d["valor"] = re.sub(r" ?\{(.+)\}", r" { \1 }", d["valor"])     # como lo escribe {:?}
    # lo que hay dentro de estos es cosa de la biblioteca, y puede llevar basura
    if d["clase"] in ("recibo", "canal") or d["tipo"].startswith("MutexGuard<"):
        d.pop("bytes", None)
    if d["clase"] == "mutex" and d.get("bytes"):
        d["bytes"] = encaja("··" * t.sizeof, [(d["dentro"]["dir"] - d["dir"], d["dentro"].get("bytes", "")), (int(v["inner"].address) - d["dir"], lee(int(v["inner"].address), 4).hex())])
    if d["clase"] == "refcell" and d.get("bytes"):
        d["bytes"] = encaja("··" * t.sizeof, [(d["dentro"]["dir"] - d["dir"], d["dentro"].get("bytes", "")), (int(v["borrow"].address) - d["dir"], lee(int(v["borrow"].address), 8).hex())])
    # los bytes que una variante no usa son basura, distinta en cada ordenador: se guardan como «··»
    if d["clase"] == "enum" and c == gdb.TYPE_CODE_STRUCT and d.get("bytes"):
        usados = [(x["desp"], x["bytes"]) for x in d["campos"] + ([d["etiqueta"]] if "etiqueta" in d else []) if x.get("bytes")]
        d["bytes"] = encaja("··" * t.sizeof, usados)
    elif d["clase"] in ("array", "tupla", "struct") and d.get("bytes"):
        d["bytes"] = encaja(d["bytes"], [(x["dir"] - d["dir"], x["bytes"]) for x in d.get("elementos", []) + d.get("campos", []) if x.get("bytes")])
    return d


def encaja(bytes_, partes):
    """Los bytes de un dato, con los de sus partes puestos en su sitio."""
    for desp, b in partes:
        bytes_ = bytes_[:2 * desp] + b + bytes_[2 * desp + len(b):]
    return bytes_


def cabecera(linea):
    """La línea del impl o del trait en el que está una función, si está en alguno."""
    if not re.match(r"\s", LINEAS[linea - 1]):
        return ""
    return next((x for x in reversed(LINEAS[:linea - 1]) if re.match(r"(impl|trait)\b", x)), "")


def nombres_genericos(t):
    """Los nombres de los tipos genéricos en «fn mayor<T: PartialOrd, 'a>»: T."""
    m = re.match(r"\s*(?:fn \w+|impl|trait \w+)<(.*?)>\s*[(\w{:]", t)
    return [re.match(r"\w+", x.strip()).group() for x in m.group(1).split(",") if re.match(r"\w", x.strip())] if m else []


def concreto(tipo, f):
    """El tipo de una variable, con los genéricos cambiados por lo que son en esta llamada: T → i32."""
    nombre = limpio(f.name() or "")
    if not tipo or not nombre.endswith(">") or f.function() is None:
        return tipo
    i, nivel = len(nombre) - 1, 1      # el «<» que abre lo último: «Pareja<i32>::gira<i32>»
    while nivel and i:
        i -= 1
        nivel += {">": 1, "<": -1}.get(nombre[i], 0)
    args = nombre[i + 1:-1]
    n = f.function().line
    cab = cabecera(n)
    nombres = (["Self"] if cab.startswith("trait") else []) + nombres_genericos(cab) + nombres_genericos(LINEAS[n - 1])
    for a, b in zip(nombres, re.split(r", (?![^<]*>)", args)):
        tipo = re.sub(rf"\b{a}\b", b, tipo)
    return tipo


def nombre_funcion(f):
    n = (f.name() or "?").removeprefix(CAJA + "::")
    # el método de un trait, «{impl#0}::area»: se llama como el tipo que lo tiene, «Cuadrado::area»
    m = re.match(r"\{impl#\d+\}::(\w+)$", n)
    if m and f.function() is not None:
        de = re.match(r"\s*impl\b.* for ([\w:]+)", cabecera(f.function().line))
        return f"{de.group(1)}::{m.group(1)}" if de else m.group(1)
    n = re.sub(r"::\{async_fn#\d+\}$", "", n)
    m = re.match(r"(.*)::\{async_block#\d+\}$", n)
    if m:
        return f"async de {limpio(m.group(1))}"
    m = re.match(r"(.*?)(::\{closure#\d+\})+$", n)
    if m:
        return f"closure de {limpio(m.group(1))}"
    n = re.sub(r"<closure(, closure)*>$", "", limpio(n))        # «filtra<closure>», con una closure en lugar de un tipo: «filtra»
    return re.sub(r"^(\w+<.*>::\w+)<.*>$", r"\1", n)


llenas = {}       # (marco, función) → las variables declaradas sin valor que ya lo han recibido
movidas = {}      # (marco, función) → {"nombre:línea": adónde fue su valor}


def al_dar_valor(linea, marco):
    """Se ha terminado de ejecutar esta línea: si era «x = …», la variable x ya tiene valor."""
    dada = re.match(r"\s*(\w+)\s*=[^=]", LINEAS[linea - 1])
    if dada:
        for n in range(linea - 1, 0, -1):
            if re.match(rf"\s*let (mut )?{dada.group(1)}\s*(:[^=]+)?;\s*$", LINEAS[n - 1]):
                llenas.setdefault(marco, set()).add(f"{dada.group(1)}:{n}")
                break


def al_ejecutar(linea, marco):
    """Se ha ejecutado esta línea en este marco: lo que se mueve y lo que recibe otro valor en ella."""
    m = movidas.setdefault(marco, {})
    for x in MUEVE:
        if x["linea"] == linea:
            m[f"{x['nombre']}:{x['declarada']}" + (f".{x['campo']}" if "campo" in x else "")] = dict(x["a"], linea=linea)
    for x in REVIVE:
        if x["linea"] == linea:
            clave = f"{x['nombre']}:{x['declarada']}"
            for k in [k for k in m if k == clave or k.startswith(clave + ".")]:
                del m[k]


VISTAS = {}       # (marco, función, variable, línea, dirección) → su tipo en gdb y en el programa


def ya_movida(v, marco):
    """Una variable que gdb ya no ve: si la última línea la ha movido, sale movida."""
    ida = movidas.get((marco["marco"], marco["funcion"]), {}).get(f"{v['nombre']}:{v['linea']}")
    if ida is None and v["clase"] != "movida" and v.get("dir") is not None and not any(x["clase"] == "movida" for x in v.get("campos", [])):
        # sigue en su sitio: se vuelve a leer, por si la última línea la ha cambiado
        t, tipo = VISTAS.get((marco["marco"], marco["funcion"], v["nombre"], v["linea"], v["dir"]), (None, None))
        if t is not None:
            try:
                return valor(gdb.Value(v["dir"]).cast(t.pointer()).dereference(), tipo) | {x: v[x] for x in ("nombre", "linea", "argumento", "tapada", "capturada") if x in v}
            except (gdb.error, gdb.MemoryError):
                pass
    if ida is None or v["clase"] == "movida":
        return v
    return {x: v[x] for x in ("tipo", "tam", "dir", "bytes", "nombre", "linea", "argumento", "tapada") if x in v} | {"clase": "movida", "movida": ida}


def marcos():
    out, f = [], gdb.newest_frame()
    while f is not None:
        sal = f.find_sal()
        if not es_del_programa(sal):
            f = f.older()
            continue
        variables, vistos = [], set()
        try:
            bloque = f.block()
        except RuntimeError:
            f = f.older()
            continue
        while bloque is not None:
            for s in bloque:
                # solo lo que escribe el programa: lo que hay dentro de println! y otras macros no
                if not (s.is_variable or s.is_argument) or s.symtab.fullname() != FUENTE or s.name in ("args", "iter", "_task_context") or re.search(r"\bScope\b", str(s.type)):
                    continue
                # «let x;»: hasta que recibe un valor, lo que hay en su sitio es basura
                if re.match(rf"\s*let (mut )?{re.escape(s.name)}\s*(:[^=]+)?;\s*$", LINEAS[s.line - 1]) and f"{s.name}:{s.line}" not in llenas.get((int(f.read_register("rsp")), nombre_funcion(f)), ()):
                    continue
                # la línea que la crea aún no se ha ejecutado
                if s.line == sal.line and not s.is_argument:
                    continue
                clave = f"{s.name}:{s.line}"
                ida = movidas.get((int(f.read_register("rsp")), nombre_funcion(f)), {}).get(clave)
                try:
                    v = s.value(f)
                    if ida is not None:    # sus bytes siguen ahí, pero ya no es suyo lo que señalan
                        var = {"tipo": concreto(TIPOS.get(clave), f) or limpio(v.type), "tam": v.type.sizeof, "dir": int(v.address),
                               "bytes": lee(int(v.address), v.type.sizeof).hex(), "clase": "movida", "movida": ida}
                        try:
                            x = valor(v, concreto(TIPOS.get(clave), f))
                            var["bytes"] = x.get("bytes", "" if x["clase"] in ("recibo", "canal") else var["bytes"])
                        except (gdb.error, gdb.MemoryError):
                            pass
                    else:
                        var = valor(v, concreto(TIPOS.get(clave), f))
                        # dentro de una closure: lo que ha capturado, y lo que vale lo que le prestan
                        if nombre_funcion(f).startswith("closure "):
                            if s.line < f.function().line or s.line == f.function().line and not s.is_argument and not any(x.name == s.name for x in f.block()):
                                var["capturada"] = True
                            elif s.is_argument and var["clase"] == "ref":
                                var["vale"] = valor(v.dereference())
                        # los campos que se han movido por su cuenta
                        for k, campo in enumerate(var.get("campos", [])):
                            ida = movidas.get((int(f.read_register("rsp")), nombre_funcion(f)), {}).get(f"{clave}.{k}")
                            if ida is not None:
                                var["campos"][k] = {x: campo[x] for x in ("tipo", "tam", "dir", "bytes", "nombre", "desp") if x in campo} | {"clase": "movida", "movida": ida}
                except (gdb.error, gdb.MemoryError) as e:
                    if os.environ.get("RASTRO_VER"):
                        print("rastro: no se lee", s.name, e, traceback.format_exc())
                    continue
                var.update(nombre=s.name, linea=s.line, argumento=s.is_argument)
                if v.address is not None:
                    VISTAS[int(f.read_register("rsp")), nombre_funcion(f), s.name, s.line, int(v.address)] = (v.type, concreto(TIPOS.get(clave), f))
                if s.name in vistos:
                    var["tapada"] = True      # otra variable con el mismo nombre, más nueva, la tapa
                vistos.add(s.name)
                variables.append(var)
            if bloque.function is not None:
                break
            bloque = bloque.superblock
        variables.sort(key=lambda x: (not x["argumento"], x["linea"]))
        out.append({"funcion": nombre_funcion(f), "linea": sal.line, "variables": variables, "marco": int(f.read_register("rsp"))})
        if "{async_" in (f.name() or ""):
            out[-1]["async"] = True
        f = f.older()
    return out


def olvida(pilas):
    """Los marcos que ya no están en ninguna pila: lo que se movió en ellos ya no cuenta."""
    vivos = {(m["marco"], m["funcion"]) for pila in pilas for m in pila}
    for k in [k for k in movidas if k not in vivos]:
        del movidas[k]


def bloques(pila):
    """Los bloques del montón que son del programa, con lo que hay dentro según quien los señala."""
    que = {}

    def busca(v):
        p = v.get("ptr")
        if p in monton and (v["clase"] in ("string", "vec", "caja", "mapa", "rc") or v.get("caja") or v.get("crudo")):
            if p not in que or "dentro" in v and "dentro" not in que[p]:
                que[p] = v
        for x in v.get("pares", []):
            busca(x["clave"])
            busca(x["valor"])
        for x in v.get("elementos", []) + v.get("campos", []) + ([v["dentro"]] if "dentro" in v else []):
            busca(x)

    for m in pila:
        for v in m["variables"]:
            busca(v)
    for c in los_canales() if HILOS else []:
        for v in c["elementos"]:
            busca(v)
    out = []
    for d, b in sorted(monton.items(), key=lambda x: x[1]["orden"]):
        if not b["suyo"] and d not in que:
            continue
        x = {"dir": d, "tam": b["tam"], "vivo": b["vivo"]}
        if b["vivo"]:
            x["bytes"] = lee(d, min(b["tam"], 96)).hex()
            q = que.get(d)
            if q and q["clase"] == "string":
                x["texto"], x["len"] = q["texto"], q["len"]
            elif q and q["clase"] == "vec":
                x["elementos"], x["len"] = q["elementos"], q["len"]
                x["bytes"] = encaja(x["bytes"], [(e["dir"] - d, e["bytes"]) for e in q["elementos"] if e.get("bytes") and e["dir"] + e["tam"] <= d + 96])
            elif q and q["clase"] == "mapa":     # sus bytes no: las casillas vacías tienen basura
                x["pares"], x["casillas"], x["len"] = q["pares"], q["casillas"], q["len"]
                del x["bytes"]
            elif q and (q["clase"] == "caja" or q.get("caja") or q.get("crudo")) and "dentro" in q:
                x["elementos"], x["len"], x["uno"] = [q["dentro"]], 1, True
                if q["dentro"]["clase"] == "futuro":
                    del x["bytes"]
                    out.append(x)
                    continue
                x["bytes"] = encaja(x["bytes"], [(0, q["dentro"].get("bytes", ""))]) if b["tam"] <= 96 else x["bytes"]
            elif q and q["clase"] == "rc":      # sus bytes no: entre los contadores y el dato puede haber basura
                x["fuertes"], x["debiles"] = q["fuertes"], q["debiles"]
                if "dentro" in q:
                    x["elementos"], x["len"] = [q["dentro"]], 1
                del x["bytes"]
        out.append(x)
    return out


# ── el recorrido ────────────────────────────────────────────────────────────────────────────────────
gdb.execute(f"break {CAJA}::main", to_string=True)
Vigia("rastro_evento", internal=True)
Panico("std::panicking::panic_with_hook" if gdb.lookup_static_symbol("std::panicking::panic_with_hook") else "__rustc::rust_begin_unwind", internal=True)
redir = f" < {ENTRADA}" if ENTRADA else " < /dev/null"
gdb.execute(f"run{redir} > {SALIDA} 2>&1", to_string=True)
eventos.clear()


def vivo():
    return gdb.selected_inferior().pid != 0


# las filas (dirección, línea) del archivo del programa
FILAS = [(l.pc, l.line) for l in gdb.selected_frame().find_sal().symtab.linetable() if l.line]


def funciones():
    """Las funciones que escribe el programa (todas menos main): dónde empieza su primera línea."""
    tabla = gdb.selected_frame().find_sal().symtab
    pcs = sorted({l.pc for l in tabla.linetable()})
    out = {}
    for bloque in (tabla.global_block(), tabla.static_block()):
        for s in bloque:
            if s.is_function and s.symtab.fullname() == FUENTE and s.name != f"{CAJA}::main" and not LINEAS[s.line - 1].strip().startswith("#["):
                if "{async_" in str(s.type.target()):      # llamar a una función async no la ejecuta: solo la prepara
                    continue
                ini = int(s.value().address)
                fin = gdb.block_for_pc(ini).end
                dentro = [p for p in pcs if ini < p < fin]
                out[dentro[0] if dentro else ini] = s.name
    return out


def de_la_funcion(pc):
    """El bloque de la función que contiene esa dirección."""
    b = gdb.block_for_pc(pc)
    while b.function is None or b.function.symtab.fullname() != FUENTE:
        b = b.superblock
    return b


def ultima_linea(f):
    """La línea de la llave de cierre de la función: la más alta de las suyas."""
    b = de_la_funcion(f.pc())
    return max((n for pc, n in FILAS if b.start <= pc < b.end), default=0)


def saltos_a_la_llave(pc):
    """Las direcciones de la línea de cierre a las que se llega de un salto, sin pasar por el
    principio de la línea: gdb no para en ellas, y hay que decirle que pare."""
    b = de_la_funcion(pc)
    filas = [(d, n) for d, n in FILAS if b.start <= d < b.end]
    if not filas:
        return []
    cierre, inicios = max(n for _, n in filas), {d for d, _ in filas}
    texto = gdb.execute(f"disassemble {b.start},{b.end}", to_string=True)
    destinos = {int(x, 16) for x in re.findall(r"\bj\w+\s+0x([0-9a-f]+)", texto)}
    # a veces ese sitio no es el final: son los primeros pasos de otra línea, apuntados a esta por error.
    # Se nota en que lo que viene detrás no es volver, sino seguir con la otra línea
    codigo = {int(x, 16): o for x, o in re.findall(r"0x([0-9a-f]+)[^:]*:\s+(\w+)", texto)}

    def final(d):
        sig = min((x for x in inicios if x > d), default=b.end)
        ultima = codigo[max(x for x in codigo if d <= x < sig)]
        return ultima.startswith(("ret", "jmp")) or sig == b.end or gdb.find_pc_line(sig).line == cierre
    return [d for d in destinos if b.start <= d < b.end and d not in inicios and gdb.find_pc_line(d).line == cierre and final(d)]


ENTRADAS = set(funciones())
for pc in ENTRADAS:
    gdb.Breakpoint(f"*{pc}", internal=True)
for pc in list(funciones()) + [gdb.selected_frame().pc()]:
    for d in saltos_a_la_llave(pc):
        gdb.Breakpoint(f"*{d}", internal=True)

senales = []
gdb.events.stop.connect(lambda e: senales.append(e.stop_signal) if isinstance(e, gdb.SignalEvent) else None)
pasos, escrito, vuelta = [], "", None


def lo_escrito():
    with open(SALIDA, "rb") as s:
        return s.read().decode("utf-8", "replace")


# ── los hilos ───────────────────────────────────────────────────────────────────────────────────────
# En un programa con hilos, cada ejecución puede ir en un orden distinto. Para que la traza salga
# siempre igual, gdb deja correr solo uno (scheduler-locking), y sigue con él hasta que termina o
# tiene que esperar a otro; entonces le toca al primero que pueda seguir. RASTRO_ORDEN lo cambia.
esperas = {}       # hilo → a qué espera: ("futex", dirección, valor) o ("fin", hilo)
aquis = {}         # hilo → dónde estaba antes de dar su último paso


def hilos():
    return {t.num: t for t in gdb.selected_inferior().threads() if t.is_valid()}


def actual():
    try:
        t = gdb.selected_thread()
        return t.num if t is not None and t.is_valid() else None
    except SystemError:         # acaba de terminar
        return None


def espera(n):
    """¿Sigue esperando este hilo?"""
    if n not in esperas:
        return False
    tipo, a, b = esperas[n]
    if tipo == "futex":
        return int.from_bytes(lee(a, 4), "little") == b
    return any(int.from_bytes(t.handle(), "little") == a for t in hilos().values())


class Espera(gdb.Breakpoint):
    """El hilo está a punto de ponerse a esperar: a otro hilo (pthread_join) o a que cambie un número
    de la memoria (futex: así esperan un Mutex cerrado, un canal vacío o el final de un scope)."""
    def stop(self):
        if self.location == "pthread_join":
            x = ("fin", registro("rdi"), 0)
        elif registro("rdi") == 202 and registro("rdx") & 0x7f in (0, 9):
            x = ("futex", registro("rsi"), registro("rcx") & 0xFFFFFFFF)
        else:
            return False
        n = gdb.selected_thread().num
        esperas[n] = x
        if espera(n):
            return True
        del esperas[n]
        return False


if HILOS:
    gdb.execute("set print thread-events off")
    gdb.execute("set scheduler-locking on")
    Espera("pthread_join", internal=True)
    Espera("syscall", internal=True)


def reparte(pide=None):
    """Elige el hilo que sigue. Devuelve False si nadie puede seguir."""
    libres = [n for n in sorted(hilos()) if not espera(n)]
    if not libres:
        return False
    n = pide if pide in libres else actual() if actual() in libres else libres[0]
    esperas.pop(n, None)
    if n != actual():
        gdb.execute(f"thread {n}", to_string=True)
    return True


def los_hilos():
    """Todos los hilos: cada uno, con su pila y cómo está."""
    yo, out = actual(), []
    for n in sorted(hilos()):
        gdb.execute(f"thread {n}", to_string=True)
        pila = marcos()
        out.append({"hilo": n, "pila": pila, "estado": "corre" if n == yo else "espera" if espera(n) else "nuevo" if not pila else "listo"})
    gdb.execute(f"thread {yo}", to_string=True)
    gdb.newest_frame().select()
    return out


def corre(orden):
    """Una orden de gdb que hace avanzar el programa."""
    try:
        gdb.execute(orden, to_string=True)
    except gdb.error:
        if not HILOS or actual() is not None:
            raise


def sitio(f):
    return (f.find_sal().line, f.name(), int(f.read_register("rsp")))


while len(pasos) < MAX and vivo() and not panico and not senales:
    f = gdb.selected_frame()
    sal = f.find_sal()
    if pasos:
        ultimo = pasos[-1]
        al_ejecutar(ultimo["linea"], (ultimo["pila"][0]["marco"], ultimo["pila"][0]["funcion"]))
        suyo = (int(f.read_register("rsp")), nombre_funcion(f))
        for m in ultimo["pila"]:
            if (m["marco"], m["funcion"]) == suyo:
                al_dar_valor(m["linea"], suyo)
    yo = actual()
    todos = los_hilos() if HILOS and len(hilos()) > 1 else None
    pila = next(x["pila"] for x in todos if x["hilo"] == yo) if todos else marcos()
    olvida([x["pila"] for x in todos] if todos else [pila])
    # en la llave de cierre, gdb ya no ve algunas variables, pero siguen ahí: se liberan justo ahora
    mio = next((x for x in reversed(pasos) if x["hilo"] == yo), None)
    previo = next((m for m in mio["pila"] if (m["marco"], m["funcion"]) == (pila[0]["marco"], pila[0]["funcion"])), None) if mio and pila else None
    if previo and sal.line == ultima_linea(f):
        estan = {(v["nombre"], v["linea"]) for v in pila[0]["variables"]}
        pila[0]["variables"] += [ya_movida(v, pila[0]) for v in previo["variables"] if (v["nombre"], v["linea"]) not in estan]
        pila[0]["variables"].sort(key=lambda x: (not x["argumento"], x["linea"]))
    # y en la de un bloque de dentro, lo mismo: las del bloque siguen ahí hasta que se pasa la llave
    elif previo and LINEAS[sal.line - 1].strip() == "}":
        estan = {(v["nombre"], v["linea"]) for v in pila[0]["variables"]}
        pila[0]["variables"] += [ya_movida(v, pila[0]) for v in previo["variables"] if (v["nombre"], v["linea"]) not in estan]
        pila[0]["variables"].sort(key=lambda x: (not x["argumento"], x["linea"]))
    # una variable que ya no está (se han cerrado sus { }, o vuelve a su línea en otra vuelta de un bucle)
    # se olvida de que la habían movido: cuando aparezca otra vez, será una variable nueva
    for marco in [m for x in todos for m in x["pila"]] if todos else pila:
        vistas = {f"{v['nombre']}:{v['linea']}" for v in marco["variables"]}
        m = movidas.get((marco["marco"], marco["funcion"]), {})
        for k in [k for k in m if k.split(".")[0] not in vistas]:
            del m[k]
    ahora = lo_escrito()
    paso = {"linea": sal.line, "hilo": yo, "pila": pila, "monton": bloques([m for x in todos for m in x["pila"]] if todos else pila), "escribe": ahora[len(escrito):], "eventos": eventos[:]}
    if todos:
        paso["hilos"] = [x for x in todos if x["hilo"] != yo]
    if HILOS and canales:
        paso["canales"] = los_canales()
    if vuelta:
        paso["vuelve"], vuelta = vuelta, None
    pasos.append(paso)
    escrito = ahora
    eventos.clear()
    if os.environ.get("RASTRO_VER"):
        print("rastro:", yo, sitio(f), hex(f.pc()))
    if todos and ORDEN:
        reparte(int(ORDEN.pop(0)))
        f = gdb.selected_frame()
        sal = f.find_sal()
        yo = actual()
    if es_del_programa(sal):
        aquis[yo] = sitio(f)
    suya = ("", "", 0)
    try:
        if es_del_programa(sal) and nombre_funcion(f) != "main" and sal.line == ultima_linea(f):
            vuelta = {"funcion": nombre_funcion(f)}
            tipo, rsp = f.function().type.target(), int(f.read_register("rsp"))
            for _ in range(4):
                corre("finish")
                # si se ha parado antes de salir, en otra parte de la llave de cierre, falta un poco
                if not vivo() or panico or int(gdb.selected_frame().read_register("rsp")) != rsp or not es_del_programa(gdb.selected_frame().find_sal()):
                    break
            # si ahora hay más pila que antes, no ha vuelto: en esa misma línea llama a otra función
            if vivo() and not panico and actual() == yo and int(gdb.selected_frame().read_register("rsp")) < rsp and es_del_programa(gdb.selected_frame().find_sal()):
                vuelta = None
            elif vivo() and not panico and str(tipo) != "()" and tipo.sizeof:
                try:
                    v = devuelto(tipo)
                    if v is not None:
                        vuelta["valor"] = valor(v)
                except (gdb.error, gdb.MemoryError, KeyError):
                    pass
        elif es_del_programa(sal):
            antes = f.name() or ""
            suya = (antes, nombre_funcion(f), int(f.read_register("rsp")))
            corre("next")
        # hasta la siguiente línea del programa: lo que queda de esta, o lo que hay fuera, se termina
        for _ in range(400):
            if not vivo() or panico or senales:
                break
            if HILOS and (actual() is None or actual() in esperas):     # ha terminado, o tiene que esperar
                if actual() is None and vuelta:
                    vuelta["hilo"] = yo
                if not reparte():
                    raise gdb.error("todos los hilos esperan")
            g = gdb.selected_frame()
            s2 = g.find_sal()
            if not es_del_programa(s2):
                h = g.older()
                while h is not None and not es_del_programa(h.find_sal()):
                    h = h.older()
                corre("finish" if h is not None else "continue")
            elif g.pc() in ENTRADAS:      # otra llamada, aunque sea a la misma closure desde el mismo sitio
                break
            elif vuelta and "hilo" not in vuelta and actual() == yo and g.pc() != s2.pc or sitio(g) == aquis.get(actual()):
                corre("next")
            else:
                break
        # una función async que ha soltado el turno en un .await: su marco ya no está
        if "{async_" in suya[0] and not vuelta and vivo() and not panico and actual() == yo and int(gdb.selected_frame().read_register("rsp")) > suya[2]:
            vuelta = {"funcion": suya[1], "pausa": sal.line, "valor": {"tipo": "Poll", "tam": 0, "dir": None, "clase": "enum", "variante": "Pending", "campos": []}}
    except gdb.error as e:
        print("rastro: se para:", e)
        break

fin = {"linea": pasos[-1]["linea"], "eventos": eventos[:]}
if panico:
    fin["panico"] = panico[0]
if senales:
    fin["senal"] = senales[0]
codigo = None
if vivo() and not senales:
    gdb.execute("delete", to_string=True)
    try:
        gdb.execute("continue", to_string=True)
    except gdb.error:
        pass
try:
    codigo = int(gdb.parse_and_eval("$_exitcode"))
except (gdb.error, TypeError):
    pass

# una llave de cierre en la que no pasa nada (ni se libera ni se escribe) no es un paso que enseñe algo

def mismo(a, b):
    return a["hilo"] == b["hilo"] and len(a["pila"]) == len(b["pila"]) and a["pila"][0]["marco"] == b["pila"][0]["marco"] and a["pila"][0]["funcion"] == b["pila"][0]["funcion"]


# el compilador atribuye a veces a la llave de cierre unas instrucciones que son de la línea de antes:
# si después de «cerrar» main el programa sigue en ella, ese paso no existe
for i in range(len(pasos) - 2, 0, -1):
    p, sig = pasos[i], pasos[i + 1]
    falso = p["pila"][0]["funcion"] == "main" and mismo(p, sig) and p["linea"] == max(x["linea"] for x in pasos) and LINEAS[p["linea"] - 1].strip() == "}"
    if falso:
        sig["eventos"], sig["escribe"] = p["eventos"] + sig["eventos"], p["escribe"] + sig["escribe"]
        if sig["linea"] == pasos[i - 1]["linea"] and mismo(sig, pasos[i - 1]) and "vuelve" not in sig:
            # y la línea de antes no se ejecuta dos veces
            despues = pasos[i + 2] if i + 2 < len(pasos) else None
            if despues:
                despues["eventos"], despues["escribe"] = sig["eventos"] + despues["eventos"], sig["escribe"] + despues["escribe"]
                del pasos[i + 1]
        del pasos[i]
# el final de un «if» o un «match», y el principio de un «match», llevan a veces instrucciones que el
# compilador apunta en su primera línea: parecen una vuelta atrás que no existe
for i in range(len(pasos) - 2, 0, -1):
    ant, p, sig = pasos[i - 1], pasos[i], pasos[i + 1]
    if not (mismo(ant, p) and mismo(p, sig)) or p.get("vuelve") or sig.get("vuelve") or sig["eventos"] or sig["escribe"]:
        continue
    cabecera = re.match(r"(let .*= |\} else )?(if|match)\b.*\{$", LINEAS[p["linea"] - 1].strip())
    sobra = cabecera and ant["linea"] > p["linea"] and sig["linea"] > ant["linea"]
    antes = re.match(r"(let .*= )?match\b.*\{$", LINEAS[sig["linea"] - 1].strip()) and p["linea"] == sig["linea"] + 1
    if sobra or antes:
        sig["eventos"], sig["escribe"] = p["eventos"] + sig["eventos"], p["escribe"] + sig["escribe"]
        del pasos[i]
# y al acabar el bloque de un «if» que está dentro de un «for» o un «while»: de ahí se vuelve a la línea del
# bucle, no a la del «if»
def bucle_de(n):
    """El tipo del bucle más cercano que tiene dentro la línea n."""
    sangra = lambda t: len(t) - len(t.lstrip())
    i = n
    for k in range(n - 1, 0, -1):
        t = LINEAS[k - 1]
        if t.strip() and sangra(t) < sangra(LINEAS[i - 1]):
            m = re.match(r"\s*(?:'\w+: )?(for|while|loop)\b", t)
            if m:
                return m.group(1), k
            i = k
    return None, 0


for i in range(len(pasos) - 2, 0, -1):
    ant, p, sig = pasos[i - 1], pasos[i], pasos[i + 1]
    if not (mismo(ant, p) and mismo(p, sig)) or p.get("vuelve") or sig.get("vuelve"):
        continue
    tipo, n = bucle_de(p["linea"])
    if re.match(r"if\b.*\{$", LINEAS[p["linea"] - 1].strip()) and tipo in ("for", "while") and sig["linea"] == n and ant["linea"] > p["linea"]:
        sig["eventos"], sig["escribe"] = p["eventos"] + sig["eventos"], p["escribe"] + sig["escribe"]
        del pasos[i]
# al volver de una función a mitad de un «if» o un «match», lo mismo: lo que queda por hacer es de la
# línea que esperaba, no de la primera
for i in range(len(pasos) - 2, 0, -1):
    ant, p, sig = pasos[i - 1], pasos[i], pasos[i + 1]
    if not p.get("vuelve") or sig.get("vuelve") or not mismo(p, sig) or len(ant["pila"]) < 2:
        continue
    espera = ant["pila"][1]["linea"]
    if re.match(r"(let .*= |\} else )?(if|match)\b.*\{$", LINEAS[p["linea"] - 1].strip()) and p["linea"] < espera < sig["linea"]:
        sig["vuelve"] = p["vuelve"]
        sig["eventos"], sig["escribe"] = p["eventos"] + sig["eventos"], p["escribe"] + sig["escribe"]
        del pasos[i]
# y si al volver se queda en la misma línea, terminando lo que le falta, es un solo paso
for i in range(len(pasos) - 2, 0, -1):
    ant, p, sig = pasos[i - 1], pasos[i], pasos[i + 1]
    if p.get("vuelve") and not sig.get("vuelve") and mismo(p, sig) and len(ant["pila"]) > 1 and p["linea"] == ant["pila"][1]["linea"] != sig["linea"]:
        sig["vuelve"] = p["vuelve"]
        sig["eventos"], sig["escribe"] = p["eventos"] + sig["eventos"], p["escribe"] + sig["escribe"]
        del pasos[i]
# si el programa entra en pánico, la línea que falla es la última: lo que gdb ve después no existe
if fin.get("panico") and len(pasos) > 1 and mismo(pasos[-2], pasos[-1]) and pasos[-2]["linea"] == fin["panico"] != pasos[-1]["linea"] and not pasos[-1]["eventos"] and not pasos[-1]["escribe"]:
    del pasos[-1]
    fin["linea"] = fin["panico"]
utiles = []
for i, p in enumerate(pasos):
    sig = pasos[i + 1] if i + 1 < len(pasos) else None
    llave = re.fullmatch(r"[})\];,]+", LINEAS[p["linea"] - 1].strip() or "x")
    if llave and sig and not p.get("vuelve") and not sig["eventos"] and not sig["escribe"] and not sig.get("vuelve") and sig["hilo"] == p["hilo"] and len(sig["pila"]) == len(p["pila"]):
        sig["eventos"], sig["escribe"] = p["eventos"] + sig["eventos"], p["escribe"] + sig["escribe"]
        continue
    utiles.append(p)

# el número del hilo solo se guarda si hay más de uno
if not any("hilos" in p for p in utiles):
    for p in utiles:
        del p["hilo"]

with open(os.environ["RASTRO_JSON"], "w", encoding="utf-8") as j:
    json.dump({"pasos": utiles, "fin": fin, "salida": lo_escrito(), "codigo_salida": codigo, "cortado": len(pasos) >= MAX}, j, ensure_ascii=False)
