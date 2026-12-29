//! Lo que egui no cubre: bandeja, instancia unica y ocultar la ventana.
use crate::APP;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};
use tray_icon::{
    Icon, MouseButton, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem},
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HWND, INVALID_HANDLE_VALUE, LPARAM},
    System::{
        Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW},
        Console::{ATTACH_PARENT_PROCESS, AttachConsole},
        Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS},
        Threading::{CreateMutexW, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW},
    },
    UI::Controls::Dialogs::{GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_HIDEREADONLY, OFN_NOCHANGEDIR, OPENFILENAMEW},
    UI::WindowsAndMessaging::{
        EnumWindows, FindWindowW, GetWindowTextLengthW, GetWindowThreadProcessId, IsIconic, IsWindowVisible, SW_HIDE, SW_RESTORE, SW_SHOW, SetForegroundWindow, ShowWindow,
    },
};

pub const ICON: u32 = 32;
pub static QUIT: AtomicBool = AtomicBool::new(false);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn hwnd() -> HWND {
    // La clase es la que registra winit. Solo por titulo se podria acertar una carpeta llamada «Brasa».
    // SAFETY: textos terminados en cero; un resultado nulo se tolera en todos los usos.
    unsafe { FindWindowW(wide("Window Class").as_ptr(), wide(APP).as_ptr()) }
}
pub fn show() {
    let h = hwnd();
    // SAFETY: estas funciones aceptan identificadores no validos y devuelven error.
    unsafe {
        ShowWindow(h, if IsIconic(h) != 0 { SW_RESTORE } else { SW_SHOW });
        SetForegroundWindow(h);
    }
}
pub fn hide() {
    // SAFETY: igual que en `show`.
    unsafe { ShowWindow(hwnd(), SW_HIDE) };
}
pub fn is_visible() -> bool {
    let h = hwnd();
    // SAFETY: igual que en `show`.
    unsafe { IsWindowVisible(h) != 0 && IsIconic(h) == 0 }
}
pub fn attach_console() {
    // SAFETY: sin requisitos; falla sin efectos si no hay consola.
    unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
}
pub fn claim_single_instance() -> bool {
    // SAFETY: el identificador se conserva a proposito hasta que acaba el proceso.
    unsafe {
        let m = CreateMutexW(null_mut(), 0, wide("Local\\Brasa.instancia").as_ptr());
        m.is_null() || GetLastError() != ERROR_ALREADY_EXISTS
    }
}

/// Una llama sencilla dibujada por codigo.
pub fn icon_rgba(size: u32) -> Vec<u8> {
    let n = size as f32;
    let flame = |x: f32, y: f32, scale: f32| {
        let v = 1.0 - (y - (1.0 - scale) * 0.85) / scale;
        if !(0.0..=1.0).contains(&v) {
            return false;
        }
        let half = 0.62 * scale * (1.0 - v).powf(0.75) * (v + 0.12).powf(0.45);
        (x - 0.5 - 0.06 * (v * 6.0).sin() * v).abs() < half
    };
    (0..size * size)
        .flat_map(|i| {
            let (x, y) = (((i % size) as f32 + 0.5) / n, ((i / size) as f32 + 0.5) / n);
            if flame(x, y, 0.5) {
                [255, 214, 130, 255]
            } else if flame(x, y, 0.98) {
                [240, 106, 46, 255]
            } else {
                [0; 4]
            }
        })
        .collect()
}

pub fn tray(ctx: eframe::egui::Context) -> Option<TrayIcon> {
    let menu = Menu::new();
    let open = MenuItem::new("Abrir", true, None);
    let quit = MenuItem::new("Salir", true, None);
    menu.append(&open).ok()?;
    menu.append(&quit).ok()?;
    let quit_id = quit.id().clone();
    MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e: MenuEvent| {
        if e.id == quit_id {
            QUIT.store(true, Ordering::Relaxed);
        }
        // Tambien al salir: con la ventana oculta egui no procesa el cierre.
        show();
        ctx.request_repaint();
    })));
    TrayIconEvent::set_event_handler(Some(|e| {
        if let TrayIconEvent::Click { button: MouseButton::Left, .. } = e {
            show();
        }
    }));
    TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_tooltip(APP)
        .with_icon(Icon::from_rgba(icon_rgba(ICON), ICON, ICON).ok()?)
        .build()
        .ok()
}

pub fn cpu_name() -> String {
    let (key, value) = (wide("HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0"), wide("ProcessorNameString"));
    let mut buf = [0u16; 128];
    let mut size = std::mem::size_of_val(&buf) as u32;
    // SAFETY: `size` es el tamano real del destino en bytes.
    let r = unsafe {
        RegGetValueW(HKEY_LOCAL_MACHINE, key.as_ptr(), value.as_ptr(), RRF_RT_REG_SZ, null_mut(), buf.as_mut_ptr().cast(), &mut size)
    };
    if r != 0 {
        return String::new();
    }
    String::from_utf16_lossy(buf.split(|c| *c == 0).next().unwrap_or(&[])).trim().to_owned()
}

fn text(buf: &[u16]) -> String {
    String::from_utf16_lossy(buf.split(|c| *c == 0).next().unwrap_or(&[]))
}

/// Ruta de un proceso. Solo pide el permiso minimo de consulta: no lee ni toca el programa.
fn process_path(pid: u32) -> Option<String> {
    let mut buf = [0u16; 1024];
    let mut len = buf.len() as u32;
    // SAFETY: `len` es el tamano real del destino y el identificador se cierra aqui mismo.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(h);
        (ok != 0).then(|| text(&buf))
    }
}

/// Cuales de esas rutas estan abiertas ahora. `None` si Windows no da la lista.
pub fn running(paths: &[String]) -> Option<Vec<String>> {
    let file = |p: &str| p.rsplit('\\').next().unwrap_or(p).to_lowercase();
    let mut out = vec![];
    // SAFETY: `dwSize` indica el tamano de la estructura y el identificador se cierra al terminar.
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut e: PROCESSENTRY32W = std::mem::zeroed();
        e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut more = Process32FirstW(snap, &mut e);
        while more != 0 {
            let exe = text(&e.szExeFile).to_lowercase();
            for p in paths.iter().filter(|p| file(p) == exe) {
                // Si el juego no deja ver su ruta, basta con el nombre del archivo.
                if process_path(e.th32ProcessID).is_none_or(|real| real.to_lowercase() == p.to_lowercase()) {
                    out.push(p.clone());
                }
            }
            more = Process32NextW(snap, &mut e);
        }
        CloseHandle(snap);
    }
    Some(out)
}

/// Programas con ventana visible, sin los de Windows ni Brasa.
pub fn open_programs() -> Vec<String> {
    unsafe extern "system" fn each(h: HWND, out: LPARAM) -> i32 {
        // SAFETY: `out` es el vector que pasa `open_programs`, vivo durante toda la enumeracion.
        unsafe {
            if IsWindowVisible(h) != 0 && GetWindowTextLengthW(h) > 0 {
                let mut pid = 0;
                GetWindowThreadProcessId(h, &mut pid);
                (*(out as *mut Vec<u32>)).push(pid);
            }
        }
        1
    }
    let mut pids: Vec<u32> = vec![];
    // SAFETY: `each` solo usa el puntero mientras dura la llamada.
    unsafe { EnumWindows(Some(each), &mut pids as *mut _ as LPARAM) };
    let own = std::process::id();
    let windows = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into()).to_lowercase() + "\\";
    let mut out: Vec<String> = pids.into_iter().filter(|p| *p != own).filter_map(process_path).collect();
    out.retain(|p| !p.to_lowercase().starts_with(&windows));
    out.sort_by_key(|p| crate::profiles::name(p).to_lowercase());
    out.dedup();
    out
}

/// Pide un ejecutable. Bloquea hasta que se cierra el dialogo: se llama desde un hilo aparte.
pub fn pick_program() -> Option<String> {
    let mut buf = [0u16; 1024];
    let filter: Vec<u16> = "Programas (*.exe)\0*.exe\0\0".encode_utf16().collect();
    let title = wide("Elige el ejecutable del juego");
    // SAFETY: todos los punteros viven hasta que vuelve la llamada y `nMaxFile` es el tamano real.
    unsafe {
        let mut o: OPENFILENAMEW = std::mem::zeroed();
        o.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
        o.hwndOwner = hwnd();
        o.lpstrFilter = filter.as_ptr();
        o.lpstrFile = buf.as_mut_ptr();
        o.nMaxFile = buf.len() as u32;
        o.lpstrTitle = title.as_ptr();
        o.Flags = OFN_FILEMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR;
        (GetOpenFileNameW(&mut o) != 0).then(|| text(&buf))
    }
}
