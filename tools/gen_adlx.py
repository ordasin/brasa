"""Genera src/adlx/sys.rs a partir de las cabeceras oficiales de ADLX (MIT).
Uso: python tools/gen_adlx.py <ADLX/SDK/Include> src/adlx/sys.rs"""
import re, sys, pathlib
inc, out = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
src = "\n".join(p.read_text("utf-8-sig", "replace") for p in sorted(inc.glob("*.h")))
src = re.sub(r"/\*.*?\*/", "", src, flags=re.S)
src = re.sub(r"//[^\n]*", "", src)
PRIM = {"adlx_bool":"bool","adlx_int":"i32","adlx_uint":"u32","adlx_long":"i32","adlx_ulong":"u32",
 "adlx_int64":"i64","adlx_uint64":"u64","adlx_double":"f64","adlx_float":"f32","adlx_byte":"u8","adlx_uint8":"u8",
 "adlx_uint16":"u16","adlx_size":"usize","adlx_handle":"*mut c_void","wchar_t":"u16","char":"c_char","void":"c_void","ADLX_RESULT":"i32"}
o = ["// GENERADO por tools/gen_adlx.py desde el SDK ADLX de AMD (licencia MIT). No editar.",
 "#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code, clippy::all)]",
 "use std::ffi::{c_char, c_void};", ""]
enums = {}
for body, name in re.findall(r"typedef\s+enum\s*\w*\s*\{(.*?)\}\s*(\w+)\s*;", src, re.S):
    if name in enums: continue
    enums[name] = 1
    o.append(f"pub type {name} = i32;")
    prev = None
    for it in filter(None, (x.strip() for x in body.split(","))):
        n, _, v = (s.strip() for s in it.partition("="))
        v = v or ("0" if prev is None else f"{prev} + 1")
        o.append(f"pub const {n}: i32 = {v};"); prev = n
structs = {}
for body, name in re.findall(r"typedef\s+struct\s*\w*\s*\{([^{}]*)\}\s*(\w+)\s*;", src):
    if name.endswith("Vtbl") or name in structs or "(" in body: continue
    f = re.findall(r"(\w+)\s+(\w+)(?:\[([^\]]+)\])?\s*;", body)
    if len(f) != body.count(";"): continue
    structs[name] = f
known = set(PRIM) | set(enums) | set(structs)
for name, f in structs.items():
    if any(t not in known for t, _, _ in f): sys.exit(f"campo desconocido en {name}: {f}")
    o += ["#[repr(C)] #[derive(Clone, Copy)]", f"pub struct {name} {{"]
    for t, n, a in f:
        t = PRIM.get(t, t)
        if a: t = f"[{t}; {a.replace('MAX_USER_3DLUT_NUM_POINTS','17')}]"
        o.append(f"    pub {n}: {t},")
    o.append("}")
ifaces = {}
# Algunas tablas no se llaman como su interfaz (IADLXDisplayFreeSync usa IADLXFreeSyncVtbl).
owner = {v: n for n, v in re.findall(r"struct\s+(\w+)\s*\{\s*(?:const\s+)?(\w+)Vtbl\s*\*", src)}
for name, body in re.findall(r"typedef\s+struct\s+(\w+)Vtbl\s*\{(.*?)\}\s*\w+Vtbl\s*;", src, re.S):
    m = re.findall(r"([\w ]+?)\s*\(\s*ADLX_STD_CALL\s*\*\s*(\w+)\s*\)\s*\(([^)]*)\)\s*;", body)
    if len(m) != body.count(";"): sys.exit(f"{name}: {len(m)} metodos de {body.count(';')}")
    ifaces.setdefault(owner.get(name, name), m)
def ty(t):
    t = t.replace("const", " ").strip(); stars = t.count("*"); b = t.replace("*", "").strip()
    if b in PRIM: r = PRIM[b]
    elif b in enums or b in structs or b in ifaces: r = b
    elif stars: r = "c_void"
    else: sys.exit(f"tipo desconocido por valor: {t}")
    return "*mut " * stars + r
nm = 0
for name, ms in ifaces.items():
    o += ["#[repr(C)]", f"pub struct {name} {{ pub vt: *const {name}Vtbl }}", "#[repr(C)]", f"pub struct {name}Vtbl {{"]
    for ret, n, args in ms:
        ps = []
        for a in filter(None, (x.strip() for x in args.split(","))):
            mm = re.match(r"(.*[\s*])(\w+)\s*(\[\w*\])?$", a, re.S)
            ps.append(ty(mm.group(1) + ("*" if mm.group(3) else "")))
        o.append(f"    pub {n}: unsafe extern \"system\" fn({', '.join(ps)}) -> {ty(ret)},"); nm += 1
    o.append("}")
seen = set()
for n, v in re.findall(r"ADLX_DECLARE_IID\s*\(\s*(\w+)\s*,\s*L\"(\w+)\"", src):
    if n in ifaces and n not in seen:
        seen.add(n); o.append(f"impl super::Interface for {n} {{ const IID: &'static str = \"{v}\"; }}")
out.parent.mkdir(parents=True, exist_ok=True); out.write_text("\n".join(o) + "\n", "utf-8")
print(len(ifaces), "interfaces,", nm, "metodos,", len(enums), "enums,", len(structs), "structs,", len(seen), "IID")
