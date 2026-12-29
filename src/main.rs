#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod adlx;
mod gpu;
mod profiles;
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
    /// Carpeta de los perfiles; vacia si no se puede usar.
    pub dir: Option<std::path::PathBuf>,
    pub profiles: Vec<profiles::Profile>,
    /// Los perfiles han cambiado y hay que guardarlos.
    pub save_profiles: bool,
    /// Ventilador y potencia segun el driver.
    pub tuning: Option<gpu::Tuning>,
    /// Cambios preparados en pantalla y aun sin aplicar.
    pub draft: Option<gpu::Tune>,
    /// Lo que el usuario ha confirmado.
    pub tune: Option<gpu::TuneRequest>,
    /// Ruta del juego cuyo perfil esta puesto.
    pub playing: Option<String>,
    pub quit: bool,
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
    let mut start = State::default();
    if let Some(dir) = std::env::var_os("APPDATA").map(|d| std::path::Path::new(&d).join(APP)) {
        match profiles::load(&dir) {
            Ok(p) => (start.profiles, start.dir) = (p, Some(dir)),
            // Sin poder leerlos tampoco se guardan: se perderian los que ya hay.
            Err(e) => start.notice = Some(format!("No se pueden leer tus perfiles: {e}")),
        }
    }
    let state = Arc::new(Mutex::new(start));
    let worker = Arc::new(Mutex::new(None));
    let (shared, handle) = (state.clone(), worker.clone());
    let result = eframe::run_native(
        APP,
        options,
        Box::new(move |cc| {
            let (state, ctx) = (shared.clone(), cc.egui_ctx.clone());
            let thread = std::thread::spawn(move || sample(&state, &ctx));
            let ui = ui::Ui::new(&cc.egui_ctx, shared, thread.thread().clone());
            *handle.lock().unwrap_or_else(PoisonError::into_inner) = Some(thread);
            Ok(Box::new(ui))
        }),
    );
    // Al salir con un juego abierto hay que devolver los ajustes antes de terminar.
    lock(&state).quit = true;
    if let Some(thread) = worker.lock().unwrap_or_else(PoisonError::into_inner).take() {
        thread.thread().unpark();
        let limit = Instant::now() + Duration::from_secs(5);
        while !thread.is_finished() && Instant::now() < limit {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    result
}

/// Hilo unico que habla con el driver. Si la conexion se pierde, avisa y vuelve a intentarlo.
fn sample(state: &Mutex<State>, ctx: &egui::Context) {
    loop {
        let end = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| session(state, ctx)));
        let Some(error) = end.unwrap_or_else(|_| Some("Fallo interno al leer el driver".into())) else { return };
        let mut s = lock(state);
        if s.quit {
            return;
        }
        s.requests.clear();
        s.error = Some(format!("{error}. Reintentando…"));
        drop(s);
        ctx.request_repaint();
        std::thread::sleep(Duration::from_secs(3));
    }
}

/// Atiende a la ventana hasta que el driver deja de responder y devuelve el motivo, o `None` si hay que salir.
fn session(state: &Mutex<State>, ctx: &egui::Context) -> Option<String> {
    let gpu = match gpu::Gpu::open() {
        Ok(g) => g,
        Err(e) => return Some(e),
    };
    let info = gpu.info();
    {
        let mut s = lock(state);
        (s.info, s.error) = (info, None);
    }
    let mut last_features: Option<Instant> = None;
    let mut next_metrics = Instant::now();
    let (mut answered, mut silent) = (false, 0);
    // Si Brasa se cerro a la fuerza con un juego abierto, aqui se retoma y se deshace.
    let dir = lock(state).dir.clone();
    let mut active = dir.as_deref().and_then(profiles::load_active);
    let mut next_games = Instant::now();
    loop {
        if let Some(dir) = &dir {
            let quit = lock(state).quit;
            if quit || Instant::now() >= next_games {
                next_games = Instant::now() + Duration::from_secs(1);
                if games(state, dir, &gpu, &mut active, quit) {
                    let features = gpu.features();
                    lock(state).features = features;
                    ctx.request_repaint();
                }
            }
        }
        if lock(state).quit {
            return None;
        }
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
        let tune = lock(state).tune.take();
        if let Some(t) = tune {
            let notice = match (gpu.tune(&t), &t) {
                (Err(e), _) => e,
                (Ok(()), gpu::TuneRequest::Reset) => "La gráfica está en valores de fábrica".into(),
                (Ok(()), _) => "Ajuste aplicado".into(),
            };
            let (tuning, features) = (gpu.read_tuning(), gpu.features());
            let mut s = lock(state);
            (s.notice, s.tuning, s.features, s.draft) = (Some(notice), tuning, features, None);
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
                    return Some("El driver dejó de responder".into());
                }
            } else {
                (answered, silent) = (true, 0);
            }
            // Ni el driver ni el disco se tocan con el estado bloqueado: la ventana no debe esperarlos.
            let written = log.map_or(Ok(()), |file| metrics.write_csv(&mut &*file));
            let stale = last_features.is_none_or(|t| wanted && t.elapsed() > Duration::from_secs(5));
            let features = stale.then(|| (gpu.features(), gpu.read_tuning()));
            let mut s = lock(state);
            if let Err(e) = written {
                (s.log, s.notice) = (None, Some(format!("Se detuvo el registro: {e}")));
            }
            // Con un cambio recien pedido, esta lectura ya es antigua.
            if let Some((f, t)) = features
                && s.requests.is_empty()
            {
                (s.features, s.tuning) = (f, t);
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

/// Guarda los perfiles y pone o quita el del juego abierto. Devuelve si cambio algo en el driver.
fn games(state: &Mutex<State>, dir: &std::path::Path, gpu: &gpu::Gpu, active: &mut Option<profiles::Active>, quit: bool) -> bool {
    let (list, save) = {
        let mut s = lock(state);
        (s.profiles.clone(), std::mem::take(&mut s.save_profiles))
    };
    let tell = |text: String| lock(state).notice = Some(text);
    if save && let Err(e) = profiles::save(dir, &list) {
        tell(format!("No se pudieron guardar los perfiles: {e}"));
    }
    let mut paths: Vec<String> = list.iter().map(|p| p.path.clone()).collect();
    paths.extend(active.iter().map(|a| a.profile.path.clone()));
    if paths.is_empty() {
        return false;
    }
    // Sin la lista de procesos no se sabe nada: mejor no tocar.
    let open = match window::running(&paths) {
        Some(o) => o,
        None if quit => vec![],
        None => return false,
    };
    let mut changed = false;
    if let Some(a) = active {
        let now = list.iter().find(|p| p.path == a.profile.path).filter(|_| !quit && open.contains(&a.profile.path));
        match now {
            Some(p) if p.values != a.profile.values => {
                // Se edito el perfil jugando: se cambia sin perder los ajustes de antes.
                let (next, errors) = profiles::apply(gpu, p, a.before.clone());
                if !errors.is_empty() {
                    tell(format!("{}: {}", p.name(), errors.join("; ")));
                }
                if let Err(e) = profiles::save_active(dir, Some(&next)) {
                    tell(format!("No se pudo guardar la copia de tus ajustes: {e}"));
                }
                *active = Some(next);
                changed = true;
            }
            Some(_) => {}
            None => {
                let errors = profiles::restore(gpu, a);
                changed = true;
                if errors.is_empty() {
                    if let Err(e) = profiles::save_active(dir, None) {
                        tell(format!("No se pudo borrar la copia de tus ajustes: {e}"));
                    }
                } else {
                    tell(format!("No se pudo restaurar todo: {}", errors.join("; ")));
                }
                *active = None;
            }
        }
    }
    if active.is_none()
        && !quit
        && let Some(p) = list.iter().find(|p| open.contains(&p.path))
    {
        let before = profiles::values(&gpu.graphics_only());
        // La copia va primero. Sin ella no se cambia nada, porque no se podria deshacer tras un corte.
        let copy = profiles::Active { profile: p.clone(), before: before.clone(), applied: expected(&before, &p.values) };
        match profiles::save_active(dir, Some(&copy)) {
            Err(e) => tell(format!("No se aplicó el perfil de {}: no se pueden guardar tus ajustes ({e})", p.name())),
            Ok(()) => {
                let (next, errors) = profiles::apply(gpu, p, before);
                if !errors.is_empty() {
                    tell(format!("{}: {}", p.name(), errors.join("; ")));
                }
                let _ = profiles::save_active(dir, Some(&next));
                *active = Some(next);
                changed = true;
            }
        }
    }
    lock(state).playing = active.as_ref().map(|a| a.profile.path.clone());
    changed
}

/// Lo que deberia quedar puesto, por si hay un corte justo mientras se aplica.
fn expected(before: &profiles::Values, wanted: &profiles::Values) -> profiles::Values {
    before.iter().map(|(k, v)| (k.clone(), *wanted.get(k).unwrap_or(v))).collect()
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
