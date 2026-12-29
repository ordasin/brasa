//! Capa segura minima sobre ADLX, la API publica de AMD que instala el driver.
pub mod sys;

use std::ffi::{CStr, c_char, c_void};
use std::ptr::{NonNull, null_mut};
use windows_sys::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};

pub trait Interface {
    const IID: &'static str;
}

/// Puntero con recuento de referencias a una interfaz ADLX.
pub struct Com<T>(NonNull<T>);

impl<T> Com<T> {
    /// # Safety
    /// `p` debe ser nulo o una referencia ADLX cuya propiedad se transfiere.
    pub unsafe fn from_raw(p: *mut T) -> Option<Self> {
        NonNull::new(p).map(Self)
    }
    pub fn raw(&self) -> *mut T {
        self.0.as_ptr()
    }
    pub fn cast<U: Interface>(&self) -> Option<Com<U>> {
        let iid = wide(U::IID);
        let base = self.raw() as *mut sys::IADLXInterface;
        let mut out: *mut c_void = null_mut();
        // SAFETY: toda interfaz ADLX con recuento empieza por la tabla de IADLXInterface.
        unsafe {
            let r = ((*(*base).vt).QueryInterface)(base, iid.as_ptr() as *mut _, &mut out);
            if r == 0 { Com::from_raw(out as *mut U) } else { None }
        }
    }
}

impl<T> Drop for Com<T> {
    fn drop(&mut self) {
        let base = self.raw() as *mut sys::IADLXInterface;
        // SAFETY: somos duenos de una referencia.
        unsafe { ((*(*base).vt).Release)(base) };
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// Lee un valor de salida simple: `get!(metricas, GPUUsage)`.
macro_rules! get {
    ($p:expr, $m:ident $(, $a:expr)*) => {{
        let p = $p.raw();
        let mut v = Default::default();
        // SAFETY: `p` es una interfaz viva y la firma viene de las cabeceras oficiales.
        let r = unsafe { ((*(*p).vt).$m)(p $(, $a)*, &mut v) };
        if r == 0 { Some(v) } else { None }
    }};
}
/// Obtiene otra interfaz: `com!(sistema, GetGPUs)`.
macro_rules! com {
    ($p:expr, $m:ident $(, $a:expr)*) => {{
        let p = $p.raw();
        let mut v = std::ptr::null_mut();
        // SAFETY: igual que en `get!`; ADLX nos entrega una referencia propia.
        unsafe {
            let r = ((*(*p).vt).$m)(p $(, $a)*, &mut v);
            if r == 0 { $crate::adlx::Com::from_raw(v) } else { None }
        }
    }};
}
/// Lee un texto propiedad de la interfaz y lo copia.
macro_rules! text {
    ($p:expr, $m:ident) => {{
        let p = $p.raw();
        let mut v: *mut std::ffi::c_char = std::ptr::null_mut();
        // SAFETY: igual que en `get!`.
        let r = unsafe { ((*(*p).vt).$m)(p, &mut v) };
        if r == 0 { $crate::adlx::copy_str(v) } else { None }
    }};
}
/// Lee un intervalo (minimo, maximo, paso).
macro_rules! range {
    ($p:expr, $m:ident) => {{
        let p = $p.raw();
        let mut v = $crate::adlx::sys::ADLX_IntRange { minValue: 0, maxValue: 0, step: 0 };
        // SAFETY: igual que en `get!`.
        let r = unsafe { ((*(*p).vt).$m)(p, &mut v) };
        if r == 0 { Some(v) } else { None }
    }};
}
pub(crate) use {com, get, range, text};

pub fn copy_str(p: *const c_char) -> Option<String> {
    // SAFETY: ADLX devuelve cadenas terminadas en cero o un puntero nulo.
    (!p.is_null()).then(|| unsafe { CStr::from_ptr(p) }.to_string_lossy().trim().to_owned())
}

/// Conexion con el driver. IADLXSystem no usa recuento de referencias.
pub struct Adlx {
    system: NonNull<sys::IADLXSystem>,
    terminate: unsafe extern "C" fn() -> i32,
    pub version: String,
}

impl Adlx {
    pub fn new() -> Result<Self, String> {
        type Query = unsafe extern "C" fn(*mut u64) -> i32;
        type Init = unsafe extern "C" fn(u64, *mut *mut sys::IADLXSystem) -> i32;
        let name = wide("amdadlx64.dll");
        // SAFETY: solo se busca en System32; las firmas son las de ADLX.h.
        unsafe {
            let dll = LoadLibraryExW(name.as_ptr(), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
            if dll.is_null() {
                return Err("No se encuentra amdadlx64.dll. Hace falta el driver de AMD.".into());
            }
            let sym = |n: &CStr| {
                GetProcAddress(dll, n.as_ptr() as *const u8)
                    .ok_or_else(|| format!("El driver no ofrece {}", n.to_string_lossy()))
            };
            let query: Query = std::mem::transmute(sym(c"ADLXQueryFullVersion")?);
            let init: Init = std::mem::transmute(sym(c"ADLXInitialize")?);
            let terminate = std::mem::transmute::<_, unsafe extern "C" fn() -> i32>(sym(c"ADLXTerminate")?);
            let mut v = 0u64;
            let r = query(&mut v);
            if r != 0 {
                return Err(format!("No se pudo leer la version de ADLX (error {r})"));
            }
            let mut system = null_mut();
            let r = init(v, &mut system);
            let system = NonNull::new(system)
                .filter(|_| r == 0)
                .ok_or_else(|| format!("El driver rechazo la conexion (error {r})"))?;
            let version = format!("{}.{}.{}.{}", v >> 48, v >> 32 & 0xffff, v >> 16 & 0xffff, v & 0xffff);
            Ok(Self { system, terminate, version })
        }
    }
    pub fn raw(&self) -> *mut sys::IADLXSystem {
        self.system.as_ptr()
    }
    pub fn cast<U: Interface>(&self) -> Option<Com<U>> {
        let iid = wide(U::IID);
        let mut out: *mut c_void = null_mut();
        let p = self.raw();
        // SAFETY: `p` vive mientras no se llame a ADLXTerminate.
        unsafe {
            let r = ((*(*p).vt).QueryInterface)(p, iid.as_ptr() as *mut _, &mut out);
            if r == 0 { Com::from_raw(out as *mut U) } else { None }
        }
    }
}

impl Drop for Adlx {
    fn drop(&mut self) {
        // SAFETY: las interfaces derivadas se liberan antes (ver el orden en `Gpu`).
        unsafe { (self.terminate)() };
    }
}
