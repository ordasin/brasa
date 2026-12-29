#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod adlx;
mod gpu;
mod ui;
mod window;

use eframe::egui;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const APP: &str = "Brasa";
const HISTORY: usize = 120;

#[derive(Default)]
pub struct State {
    pub error: Option<String>,
    /// La lista de funciones solo se relee mientras se esta mirando.
    pub want_features: bool,
    /// Cambios pedidos desde la ventana y pendientes de enviar al driver.
    pub requests: Vec<(&'static str, bool)>,
    pub notice: Option<String>,
    pub info: gpu::Info,
    pub features: Vec<gpu::Feature>,
    pub history: std::collections::VecDeque<gpu::Metrics>,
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
        let on = match value.as_str() {
            "on" => true,
            "off" => false,
            _ => {
                eprintln!("Usa on u off");
                std::process::exit(2)
            }
        };
        if let Err(e) = gpu::Gpu::open().and_then(|g| g.set(name, on)) {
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
            .with_inner_size([1280.0, 800.0])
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
            std::thread::spawn(move || sample(shared, ctx));
            Ok(Box::new(ui::Ui::new(&cc.egui_ctx, state)))
        }),
    )
}

/// Hilo unico que habla con el driver. En la bandeja no consulta nada.
fn sample(state: Arc<Mutex<State>>, ctx: egui::Context) {
    let gpu = match gpu::Gpu::open() {
        Ok(g) => g,
        Err(e) => {
            state.lock().unwrap().error = Some(e);
            ctx.request_repaint();
            return;
        }
    };
    state.lock().unwrap().info = gpu.info();
    let mut last_features: Option<Instant> = None;
    let mut next_metrics = Instant::now();
    loop {
        let (requests, wanted) = {
            let mut s = state.lock().unwrap();
            (std::mem::take(&mut s.requests), s.want_features)
        };
        for (name, on) in requests {
            let notice = gpu.set(name, on).err().map(|e| format!("{name}: {e}"));
            // Se relee todo: el driver puede apagar otras funciones incompatibles.
            let features = gpu.features();
            let mut s = state.lock().unwrap();
            (s.notice, s.features) = (notice, features);
            drop(s);
            ctx.request_repaint();
        }
        if Instant::now() >= next_metrics && window::is_visible() {
            next_metrics = Instant::now() + Duration::from_secs(1);
            let metrics = gpu.metrics();
            let stale = last_features.is_none_or(|t| wanted && t.elapsed() > Duration::from_secs(5));
            let features = stale.then(|| gpu.features());
            let mut s = state.lock().unwrap();
            if let Some(f) = features {
                s.features = f;
                last_features = Some(Instant::now());
            }
            if s.history.len() == HISTORY {
                s.history.pop_front();
            }
            s.history.push_back(metrics);
            drop(s);
            ctx.request_repaint();
        }
        std::thread::sleep(Duration::from_millis(100));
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
    }
    println!("\n{:#?}", g.metrics());
    let t = Instant::now();
    g.metrics();
    let m = t.elapsed();
    g.features();
    println!("Lectura: metricas {m:?}, funciones {:?}", t.elapsed() - m);
}
