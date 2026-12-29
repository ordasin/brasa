#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod adlx;
mod gpu;
mod ui;
mod window;

use eframe::egui;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

pub const APP: &str = "Brasa";
const HISTORY: usize = 120;

#[derive(Default)]
pub struct State {
    pub error: Option<String>,
    /// La lista de funciones solo se relee mientras se esta mirando.
    pub want_features: bool,
    /// Cambios pedidos desde la ventana y pendientes de enviar al driver.
    pub requests: Vec<(String, &'static str, gpu::Change)>,
    /// Segundos entre lecturas de metricas; 0 equivale a 1.
    pub interval: f32,
    /// Registro en curso a un archivo CSV.
    pub log: Option<(Arc<std::fs::File>, std::path::PathBuf)>,
    pub notice: Option<String>,
    pub info: gpu::Info,
    pub features: Vec<gpu::Feature>,
    pub history: std::collections::VecDeque<gpu::Metrics>,
}

/// Un fallo en el hilo del driver no debe tumbar tambien la ventana.
pub fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

fn main() -> eframe::Result {
    if std::env::args().any(|a| a == "--probe") {
        window::attach_console();
        probe();
        return Ok(());
    }
    let args: Vec<String> = std::env::args().collect();
    if let [_, flag, name, value] = args.as_slice()
        && flag == "--set"
    {
        window::attach_console();
        // Varios niveles se separan con una coma: `--set Chill 60,120`.
        let changes: Vec<gpu::Change> = match value.as_str() {
            "on" => vec![gpu::Change::On(true)],
            "off" => vec![gpu::Change::On(false)],
            _ => match value.split(',').map(str::parse).collect::<Result<Vec<i32>, _>>() {
                Ok(v) => v.into_iter().enumerate().map(|(i, v)| gpu::Change::Level(i, v)).collect(),
                Err(_) => {
                    eprintln!("Usa on, off o un número");
                    std::process::exit(2)
                }
            },
        };
        if let Err(e) = gpu::Gpu::open().and_then(|g| changes.iter().try_for_each(|c| g.set("Gráficos", name, *c))) {
            eprintln!("{e}");
            std::process::exit(1)
        }
        println!("{name}: {value}");
        return Ok(());
    }
    // Una sola copia: la segunda solo trae la primera al frente.
    if !window::claim_single_instance() {
        window::show();
        return Ok(());
    }
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: egui::ViewportBuilder::default()
            .with_title(APP)
            .with_decorations(false)
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([860.0, 520.0])
            .with_icon(egui::IconData { rgba: window::icon_rgba(window::ICON), width: window::ICON, height: window::ICON }),
        ..Default::default()
    };
    eframe::run_native(
        APP,
        options,
        Box::new(|cc| {
            let state = Arc::new(Mutex::new(State::default()));
            let (shared, ctx) = (state.clone(), cc.egui_ctx.clone());
            let worker = std::thread::spawn(move || sample(&shared, &ctx));
            Ok(Box::new(ui::Ui::new(&cc.egui_ctx, state, worker.thread().clone())))
        }),
    )
}

/// Hilo unico que habla con el driver. Si la conexion se pierde, avisa y vuelve a intentarlo.
fn sample(state: &Mutex<State>, ctx: &egui::Context) {
    loop {
        let end = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| session(state, ctx)));
        let error = end.unwrap_or_else(|_| "Fallo interno al leer el driver".into());
        let mut s = lock(state);
        s.requests.clear();
        s.error = Some(format!("{error}. Reintentando…"));
        drop(s);
        ctx.request_repaint();
        std::thread::sleep(Duration::from_secs(3));
    }
}

/// Atiende a la ventana hasta que el driver deja de responder; devuelve el motivo.
fn session(state: &Mutex<State>, ctx: &egui::Context) -> String {
    let gpu = match gpu::Gpu::open() {
        Ok(g) => g,
        Err(e) => return e,
    };
    let info = gpu.info();
    {
        let mut s = lock(state);
        (s.info, s.error) = (info, None);
    }
    let mut last_features: Option<Instant> = None;
    let mut next_metrics = Instant::now();
    let (mut answered, mut silent) = (false, 0);
    loop {
        let (requests, wanted, interval, log) = {
            let mut s = lock(state);
            let interval = if s.interval > 0.0 { s.interval } else { 1.0 };
            (std::mem::take(&mut s.requests), s.want_features, interval, s.log.as_ref().map(|l| l.0.clone()))
        };
        for (group, name, change) in requests {
            let notice = match gpu.set(&group, name, change) {
                Err(e) => Some(format!("{name}: {e}")),
                Ok(()) if name == gpu::SHADER_CACHE => Some("Caché de sombreadores borrada. Los juegos la irán creando de nuevo.".into()),
                Ok(()) => None,
            };
            // Se relee todo: el driver puede apagar otras funciones incompatibles.
            let features = gpu.features();
            let mut s = lock(state);
            (s.notice, s.features) = (notice, features);
            drop(s);
            ctx.request_repaint();
        }
        let visible = window::is_visible();
        if Instant::now() >= next_metrics && (log.is_some() || visible) {
            next_metrics = Instant::now() + Duration::from_secs_f32(interval);
            let metrics = gpu.metrics();
            if metrics.is_empty() {
                silent += 1;
                if answered && silent >= 3 {
                    return "El driver dejó de responder".into();
                }
            } else {
                (answered, silent) = (true, 0);
            }
            // Ni el driver ni el disco se tocan con el estado bloqueado: la ventana no debe esperarlos.
            let written = log.map_or(Ok(()), |file| metrics.write_csv(&mut &*file));
            let stale = last_features.is_none_or(|t| wanted && t.elapsed() > Duration::from_secs(5));
            let features = stale.then(|| gpu.features());
            let mut s = lock(state);
            if let Err(e) = written {
                (s.log, s.notice) = (None, Some(format!("Se detuvo el registro: {e}")));
            }
            // Con un cambio recien pedido, esta lectura ya es antigua.
            if let Some(f) = features
                && s.requests.is_empty()
            {
                s.features = f;
                last_features = Some(Instant::now());
            }
            if s.history.len() == HISTORY {
                s.history.pop_front();
            }
            s.history.push_back(metrics);
            drop(s);
            if visible {
                ctx.request_repaint();
            }
        }
        // La ventana despierta este hilo en cuanto se pulsa un interruptor.
        std::thread::park_timeout(Duration::from_millis(100));
    }
}

fn probe() {
    let g = match gpu::Gpu::open() {
        Ok(g) => g,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1)
        }
    };
    let i = g.info();
    println!("{} | {} MB {} | software {} | driver {} | ADLX {}", i.name, i.vram_mb, i.vram_type, i.software, i.driver, i.adlx);
    let mut group = String::new();
    for f in g.features() {
        if f.group != group {
            println!("\n[{}]", f.group);
            group = f.group.clone();
        }
        println!("  {:<30} {:<14} {}", f.name, f.status(), f.detail);
        for l in &f.levels {
            let now = l.options.iter().find(|o| o.0 == l.value).map_or(format!("{} {}", l.value, l.unit), |o| o.1.into());
            println!("    {:<28} {now}", l.label);
        }
    }
    println!("\n{:#?}", g.metrics());
    let t = Instant::now();
    g.metrics();
    let m = t.elapsed();
    g.features();
    println!("Lectura: metricas {m:?}, funciones {:?}", t.elapsed() - m);
}
