//! Lo que egui no cubre: bandeja, instancia unica y ocultar la ventana.
use crate::APP;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};
use tray_icon::{
    Icon, MouseButton, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem},
};
use windows_sys::Win32::{
    Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HWND},
    System::{
        Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW},
        Console::{ATTACH_PARENT_PROCESS, AttachConsole},
        Threading::CreateMutexW,
    },
    UI::WindowsAndMessaging::{
        FindWindowW, IsIconic, IsWindowVisible, SW_HIDE, SW_RESTORE, SW_SHOW, SetForegroundWindow, ShowWindow,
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
