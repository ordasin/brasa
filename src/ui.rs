use crate::{
    State, profiles,
    gpu::{CSV_HEADER, Change, Feature, Level, Metrics, Tune, TuneRequest, Tuning, CUSTOM_COLOR, FAN_GAP, SHADER_CACHE, space_curve},
    window,
};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily, FontId, Painter, Pos2, Rect,
    ResizeDirection, Sense, Shape, Stroke, StrokeKind, Vec2, ViewportCommand, vec2,
};
use std::io::Write;
use std::sync::{Arc, Mutex, atomic::Ordering};

const TITLE: Color32 = Color32::from_rgb(48, 48, 48);
const BAR: Color32 = Color32::from_rgb(40, 40, 40);
const SUBBAR: Color32 = Color32::from_rgb(32, 32, 32);
const CELL: Color32 = Color32::from_rgb(40, 40, 40);
const CARD: Color32 = Color32::from_rgb(32, 32, 32);
const HOVER: Color32 = Color32::from_rgb(51, 51, 51);
const LINE: Color32 = Color32::from_rgb(64, 64, 64);
const TEXT: Color32 = Color32::from_rgb(245, 245, 245);
const DIM: Color32 = Color32::from_rgb(140, 140, 140);
const RED: Color32 = Color32::from_rgb(221, 0, 49);
const YELLOW: Color32 = Color32::from_rgb(255, 196, 37);
const GREEN: Color32 = Color32::from_rgb(92, 200, 44);
const GAP: f32 = 16.0;
/// Ancho de una columna de ajustes.
const COLUMN: f32 = 820.0;

#[derive(PartialEq, Clone, Copy)]
enum Page {
    Home,
    Games,
    Profile,
    Graphics,
    Metrics,
    Tuning,
    Smart,
    System,
    Display,
    Search,
}
use Page::*;

/// Grupos del panel de metricas que se pueden ocultar.
const GROUPS: [&str; 5] = ["FPS", "GPU", "Memoria de la GPU", "CPU", "Memoria del sistema"];

pub struct Ui {
    state: Arc<Mutex<State>>,
    page: Page,
    back: Vec<Page>,
    forward: Vec<Page>,
    query: String,
    /// Ruta del perfil que se esta editando.
    editing: String,
    /// Programas abiertos, leidos al desplegar la lista.
    programs: Vec<String>,
    shown: [bool; 5],
    /// Hilo del driver, para despertarlo al pulsar un interruptor.
    worker: std::thread::Thread,
    bench: Option<Bench>,
    tray: Option<tray_icon::TrayIcon>,
    logo: egui::TextureHandle,
}

impl Ui {
    pub fn new(ctx: &egui::Context, state: Arc<Mutex<State>>, worker: std::thread::Thread) -> Self {
        ctx.set_theme(egui::Theme::Dark);
        ctx.all_styles_mut(|s| {
            s.visuals.override_text_color = Some(TEXT);
            s.visuals.selection.bg_fill = RED;
            s.visuals.window_fill = TITLE;
        });
        // Segoe UI se lee del propio Windows; si falta, queda la fuente de egui.
        let mut fonts = FontDefinitions::default();
        for (key, file) in [("ui", "segoeui.ttf"), ("semibold", "seguisb.ttf")] {
            let mut chain = fonts.families[&FontFamily::Proportional].clone();
            if let Ok(bytes) = std::fs::read(format!("C:\\Windows\\Fonts\\{file}")) {
                fonts.font_data.insert(key.into(), Arc::new(FontData::from_owned(bytes)));
                chain.insert(0, key.into());
            }
            let family = if key == "ui" { FontFamily::Proportional } else { FontFamily::Name("semibold".into()) };
            fonts.families.insert(family, chain);
        }
        ctx.set_fonts(fonts);
        let size = 72;
        let image = egui::ColorImage::from_rgba_unmultiplied([size, size], &window::icon_rgba(size as u32));
        let logo = ctx.load_texture("logo", image, egui::TextureOptions::LINEAR);
        let page = match std::env::args().nth(1).as_deref() {
            Some("--juegos") => Games,
            Some("--graficos") => Graphics,
            Some("--rendimiento") => Metrics,
            Some("--ajuste") => Tuning,
            Some("--tecnologias") => Smart,
            Some("--pantalla") => Display,
            Some("--sistema") => System,
            _ => Home,
        };
        let tray = window::tray(ctx.clone());
        Self { state, page, back: vec![], forward: vec![], query: String::new(), editing: String::new(), programs: vec![], shown: [true; 5], worker, bench: Bench::new(), tray, logo }
    }

    fn go(&mut self, page: Page) {
        if page != self.page {
            self.back.push(std::mem::replace(&mut self.page, page));
            self.forward.clear();
        }
    }

    fn title_bar(&mut self, ui: &mut egui::Ui) {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
        ui.painter().rect_filled(r, 0.0, TITLE);
        let ctx = ui.ctx().clone();
        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let drag = ui.interact(r, ui.scope_id().with("title"), Sense::click_and_drag());
        if drag.double_clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
        } else if drag.drag_started() {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        for (k, label) in ["Cerrar", "Maximizar", "Minimizar"].into_iter().enumerate() {
            let b = Rect::from_min_size(Pos2::new(r.right() - 48.0 * (k + 1) as f32, r.top()), vec2(48.0, 32.0));
            let (clicked, color) = icon_button(ui, b, label);
            let (c, p, s) = (b.center(), ui.painter(), Stroke::new(1.6, color));
            match k {
                0 => {
                    p.line_segment([c - vec2(5.0, 5.0), c + vec2(5.0, 5.0)], s);
                    p.line_segment([c + vec2(-5.0, 5.0), c + vec2(5.0, -5.0)], s);
                }
                1 => _ = p.rect_stroke(Rect::from_center_size(c, vec2(10.0, 8.0)), 0.0, s, StrokeKind::Middle),
                _ => _ = p.line_segment([c + vec2(-6.0, 3.0), c + vec2(6.0, 3.0)], s),
            }
            if clicked {
                match k {
                    0 if self.tray.is_some() => window::hide(),
                    0 => ctx.send_viewport_cmd(ViewportCommand::Close),
                    1 => ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized)),
                    _ => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
                }
            }
        }
    }

    fn navigation(&mut self, ui: &mut egui::Ui) {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::hover());
        ui.painter().rect_filled(r, 0.0, BAR);
        let tile = Rect::from_min_size(r.min, Vec2::splat(56.0));
        ui.painter().rect_filled(tile, 0.0, Color32::from_rgb(74, 20, 12));
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        ui.painter().image(self.logo.id(), tile.shrink(10.0), uv, Color32::WHITE);
        for (k, label) in ["Atrás", "Adelante"].into_iter().enumerate() {
            let b = Rect::from_min_size(tile.right_top() + vec2(56.0 * k as f32, 0.0), Vec2::splat(56.0));
            let list = if k == 0 { &self.back } else { &self.forward };
            let enabled = !list.is_empty();
            let (clicked, color) = icon_button(ui, b, label);
            let dir = if k == 0 { -1.0 } else { 1.0 };
            let (c, s) = (b.center(), Stroke::new(2.4, if enabled { color } else { Color32::from_gray(88) }));
            ui.painter().line_segment([c - vec2(8.0, 0.0), c + vec2(8.0, 0.0)], s);
            for y in [-7.0, 7.0] {
                ui.painter().line_segment([c + vec2(8.0 * dir, 0.0), c + vec2(1.0 * dir, y)], s);
            }
            if clicked && enabled {
                let (from, to) = if k == 0 { (&mut self.back, &mut self.forward) } else { (&mut self.forward, &mut self.back) };
                if let Some(p) = from.pop() {
                    to.push(std::mem::replace(&mut self.page, p));
                }
            }
        }
        let mut x = r.left() + 168.0;
        let page = self.page;
        for (to, label, active) in [
            (Home, "Inicio", page == Home),
            (Games, "Juegos", matches!(page, Games | Profile | Graphics)),
            (Metrics, "Rendimiento", matches!(page, Metrics | Tuning)),
            (Smart, "Tecnologías", page == Smart),
        ] {
            if tab(ui, &mut x, r, label, 19.0, active) && !active {
                self.go(to);
            }
        }
        let gear = Rect::from_min_size(r.right_top() - vec2(56.0, 0.0), Vec2::splat(56.0));
        let settings = matches!(page, System | Display);
        let (clicked, color) = icon_button(ui, gear, "Configuración");
        draw_gear(ui.painter(), gear.center(), if settings { TEXT } else { color });
        if settings {
            let u = Rect::from_min_max(gear.left_bottom() + vec2(12.0, -4.0), gear.right_bottom() - vec2(12.0, 0.0));
            ui.painter().rect_filled(u, 0.0, RED);
        } else if clicked {
            self.go(System);
        }
        let search = Rect::from_min_size(Pos2::new(gear.left() - 186.0, r.top() + 10.0), vec2(170.0, 36.0));
        if search.left() > x + 8.0 {
            ui.painter().rect_stroke(search, 2.0, Stroke::new(2.0, LINE), StrokeKind::Inside);
            let edit = egui::TextEdit::singleline(&mut self.query)
                .hint_text(egui::RichText::new("Buscar").color(DIM))
                .font(regular(13.0))
                .frame(egui::Frame::NONE);
            let area = Rect::from_min_max(search.min + vec2(14.0, 9.0), search.max - vec2(36.0, 4.0));
            // Un hijo aparte: `put` moveria el cursor y la barra siguiente taparia esta.
            let changed = ui.new_child(egui::UiBuilder::new().max_rect(area)).add(edit).changed();
            let c = search.right_center() - vec2(20.0, 1.0);
            ui.painter().circle_stroke(c, 5.5, Stroke::new(2.0, DIM));
            ui.painter().line_segment([c + vec2(4.0, 4.0), c + vec2(9.0, 9.0)], Stroke::new(2.4, DIM));
            if changed && !self.query.trim().is_empty() {
                self.go(Search);
            }
        }
        let sub: &[(Page, &str)] = match self.page {
            Games | Profile | Graphics => &[(Games, "Juegos"), (Graphics, "Gráficos")],
            Metrics | Tuning => &[(Metrics, "Métricas"), (Tuning, "Ajuste")],
            System | Display => &[(System, "Sistema"), (Display, "Pantalla")],
            _ => &[],
        };
        if !sub.is_empty() {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::hover());
            ui.painter().rect_filled(r, 0.0, SUBBAR);
            ui.painter().hline(r.x_range(), r.top(), Stroke::new(2.0, Color32::from_gray(20)));
            let mut x = r.left();
            for (to, label) in sub {
                if tab(ui, &mut x, r, label, 17.0, self.page == *to || self.page == Profile && *to == Games) {
                    self.go(*to);
                }
            }
        }
    }
}

/// Medidor de fluidez: `BRASA_BENCH=1` recorre las paginas sin parar, escribe los tiempos y sale.
struct Bench {
    last: std::time::Instant,
    gaps: Vec<f32>,
    work: Vec<f32>,
}
impl Bench {
    fn new() -> Option<Self> {
        std::env::var_os("BRASA_BENCH").map(|_| Self { last: std::time::Instant::now(), gaps: vec![], work: vec![] })
    }
    fn frame(&mut self, cpu: Option<f32>) -> Page {
        let pages = [Home, Graphics, Metrics, Tuning, Smart, System, Display];
        self.gaps.push(self.last.elapsed().as_secs_f32() * 1000.0);
        self.last = std::time::Instant::now();
        self.work.extend(cpu.map(|s| s * 1000.0));
        if self.gaps.len() == 2400 {
            window::attach_console();
            for (name, v) in [("Entre fotogramas", &mut self.gaps), ("Trabajo de CPU", &mut self.work)] {
                // Los primeros incluyen el arranque y la carga de letras.
                let mut v = v.split_off(v.len().min(120));
                v.sort_by(f32::total_cmp);
                let at = |q: f32| v[((v.len() - 1) as f32 * q) as usize];
                println!("{name} (ms): mediana {:.2}, 99 % {:.2}, máximo {:.2}", at(0.5), at(0.99), at(1.0));
            }
            // Sale por el camino normal, asi tambien se prueba el cierre.
            window::QUIT.store(true, Ordering::Relaxed);
            self.gaps.clear();
        }
        pages[self.gaps.len() / 60 % pages.len()]
    }
}

/// Sin marco de Windows, los bordes para cambiar el tamano corren por nuestra cuenta.
fn resize_edges(ctx: &egui::Context) {
    let r = ctx.content_rect();
    let (pos, pressed, maximized) =
        ctx.input(|i| (i.pointer.hover_pos(), i.pointer.primary_pressed(), i.viewport().maximized.unwrap_or(false)));
    let Some(p) = pos.filter(|_| !maximized) else { return };
    let (w, e, n, s) = (p.x < r.left() + 5.0, p.x > r.right() - 5.0, p.y < r.top() + 5.0, p.y > r.bottom() - 5.0);
    let (dir, icon) = match (n, s, w, e) {
        (true, _, true, _) => (ResizeDirection::NorthWest, CursorIcon::ResizeNwSe),
        (true, _, _, true) => (ResizeDirection::NorthEast, CursorIcon::ResizeNeSw),
        (_, true, true, _) => (ResizeDirection::SouthWest, CursorIcon::ResizeNeSw),
        (_, true, _, true) => (ResizeDirection::SouthEast, CursorIcon::ResizeNwSe),
        (true, ..) => (ResizeDirection::North, CursorIcon::ResizeVertical),
        (_, true, ..) => (ResizeDirection::South, CursorIcon::ResizeVertical),
        (_, _, true, _) => (ResizeDirection::West, CursorIcon::ResizeHorizontal),
        (_, _, _, true) => (ResizeDirection::East, CursorIcon::ResizeHorizontal),
        _ => return,
    };
    ctx.set_cursor_icon(icon);
    if pressed {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
    }
}

/// Fondo oscuro con un tinte rojizo en el centro.
fn background(p: &Painter, r: Rect) {
    let mut m = egui::Mesh::default();
    let rows = [(0.0, [26, 23, 22], [28, 22, 21]), (0.5, [30, 22, 21], [29, 22, 22]), (1.0, [26, 22, 25], [25, 23, 26])];
    for (y, a, b) in rows {
        for (x, c) in [(r.left(), a), (r.right(), b)] {
            m.colored_vertex(Pos2::new(x, r.top() + r.height() * y), Color32::from_rgb(c[0], c[1], c[2]));
        }
    }
    for i in [0, 2] {
        m.add_triangle(i, i + 1, i + 2);
        m.add_triangle(i + 1, i + 2, i + 3);
    }
    p.add(Shape::mesh(m));
}

impl eframe::App for Ui {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if window::QUIT.load(Ordering::Relaxed) {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        } else if ctx.input(|i| i.viewport().close_requested()) && self.tray.is_some() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            window::hide();
        }
        if let Some(b) = &mut self.bench {
            self.page = b.frame(frame.info().cpu_usage);
            ctx.request_repaint();
        }
        background(ui.painter(), ui.max_rect());
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        self.title_bar(ui);
        self.navigation(ui);
        let state = self.state.clone();
        let mut s = crate::lock(&state);
        s.want_features = self.page != Metrics;
        egui::Frame::new().inner_margin(GAP).show(ui, |ui| {
            if let Some(e) = &s.error {
                let r = block(ui, 90.0);
                put(ui.painter(), r.min + vec2(16.0, 16.0), "No se puede leer la gráfica", 18.0, TEXT, true);
                put(ui.painter(), r.min + vec2(16.0, 48.0), e, 14.0, DIM, false);
                return;
            }
            if let Some(n) = s.notice.clone() {
                let r = block(ui, 44.0);
                ui.painter().rect_filled(Rect::from_min_size(r.min, vec2(4.0, r.height())), 0.0, RED);
                ui.painter().text(r.left_center() + vec2(18.0, 0.0), Align2::LEFT_CENTER, n, regular(14.0), TEXT);
                if ui.interact(r, ui.scope_id().with("notice"), Sense::click()).clicked() {
                    s.notice = None;
                }
                ui.add_space(GAP);
            }
            if self.page == Metrics {
                metrics_page(ui, &mut s, &mut self.shown);
                return;
            }
            if matches!(self.page, Games | Profile) {
                let page = self.page;
                let next = egui::ScrollArea::vertical().id_salt(page as u8).auto_shrink(false).show(ui, |ui| match page {
                    Games => games(ui, &mut s, &mut self.editing, &mut self.programs),
                    _ => profile_page(ui, &mut s, &self.editing),
                });
                if let Some(p) = next.inner {
                    self.go(p);
                }
                return;
            }
            egui::ScrollArea::vertical().id_salt(self.page as u8).auto_shrink(false).show(ui, |ui| match self.page {
                Home => home(ui, &s),
                System => system(ui, &s),
                Graphics => graphics(ui, &mut s),
                Tuning => tuning(ui, &mut s),
                Display => displays(ui, &mut s),
                Smart => smart(ui, &mut s),
                _ => search(ui, &mut s, &self.query),
            });
        });
        if !s.requests.is_empty() || s.save_profiles || s.tune.is_some() {
            self.worker.unpark();
        }
        drop(s);
        resize_edges(&ctx);
    }
}

fn icon_button(ui: &egui::Ui, r: Rect, label: &str) -> (bool, Color32) {
    let resp = ui.interact(r, ui.scope_id().with(("icon", label)), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    if resp.hovered() || resp.has_focus() {
        ui.painter().rect_filled(r, 0.0, if label == "Cerrar" { RED } else { HOVER });
        return (resp.clicked(), TEXT);
    }
    (resp.clicked(), Color32::from_gray(170))
}
fn draw_gear(p: &Painter, c: Pos2, color: Color32) {
    for k in 0..4 {
        let a = std::f32::consts::FRAC_PI_4 * k as f32;
        let d = vec2(a.cos(), a.sin()) * 11.0;
        p.line_segment([c - d, c + d], Stroke::new(5.0, color));
    }
    p.circle_filled(c, 8.5, color);
    p.circle_filled(c, 3.6, BAR);
}
fn chevron(p: &Painter, c: Pos2, down: bool, color: Color32) {
    let q = if down { [vec2(-5.0, -3.0), vec2(0.0, 3.0), vec2(5.0, -3.0)] } else { [vec2(-3.0, -5.0), vec2(3.0, 0.0), vec2(-3.0, 5.0)] };
    p.add(Shape::line(q.iter().map(|d| c + *d).collect(), Stroke::new(2.0, color)));
}

fn regular(size: f32) -> FontId {
    FontId::proportional(size)
}
fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}
fn put(p: &Painter, at: Pos2, text: &str, size: f32, color: Color32, strong: bool) -> Rect {
    p.text(at, Align2::LEFT_TOP, text, if strong { semibold(size) } else { regular(size) }, color)
}
/// Texto en una linea que termina en puntos suspensivos si no cabe.
fn clipped(ui: &egui::Ui, at: Pos2, width: f32, text: &str, size: f32, color: Color32) {
    let mut job = egui::text::LayoutJob::simple_singleline(text.into(), regular(size), color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(0.0));
    let g = ui.painter().layout_job(job);
    ui.painter().galley(at, g, color);
}
fn block(ui: &mut egui::Ui, h: f32) -> Rect {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    ui.painter().rect_filled(r, 3.0, CARD);
    r
}

fn tab(ui: &mut egui::Ui, x: &mut f32, bar: Rect, label: &str, size: f32, active: bool) -> bool {
    let font = if active { semibold(size) } else { regular(size) };
    let w = ui.painter().layout_no_wrap(label.into(), font.clone(), TEXT).size().x;
    let r = Rect::from_min_size(Pos2::new(*x, bar.top()), vec2(w + 32.0, bar.height()));
    *x = r.right();
    let resp = ui.interact(r, ui.scope_id().with(("tab", bar.top() as i32, label)), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, active, label));
    if resp.hovered() || resp.has_focus() {
        ui.painter().rect_filled(r, 0.0, HOVER);
    }
    ui.painter().text(r.center(), Align2::CENTER_CENTER, label, font, if active || resp.hovered() { TEXT } else { DIM });
    if active {
        let line = Rect::from_min_max(Pos2::new(r.left() + 16.0, r.bottom() - 4.0), Pos2::new(r.right() - 16.0, r.bottom()));
        ui.painter().rect_filled(line, 0.0, RED);
    }
    resp.clicked()
}

struct Metric {
    name: &'static str,
    unit: &'static str,
    max: f32,
    read: fn(&Metrics) -> Option<f64>,
}
const fn metric(name: &'static str, unit: &'static str, max: f32, read: fn(&Metrics) -> Option<f64>) -> Metric {
    Metric { name, unit, max, read }
}

fn metric_row(ui: &mut egui::Ui, s: &State, m: &Metric, color: Color32) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 96.0), Sense::hover());
    let p = ui.painter_at(r);
    p.rect_filled(r, 0.0, CARD);
    let cell = Rect::from_min_size(r.min, vec2(208.0, r.height()));
    p.rect_filled(cell, 0.0, CELL);
    put(&p, cell.min + vec2(16.0, 10.0), m.name, 13.5, DIM, true);
    let values: Vec<Option<f32>> = s.history.iter().map(|x| (m.read)(x).map(|v| v as f32)).collect();
    let now = values.last().copied().flatten();
    gauge(&p, cell.min + vec2(40.0, 64.0), 20.0, now.map_or(0.0, |v| v / m.max), color);
    let text = now.map_or("N/D".into(), |v| format!("{v:.0}"));
    let t = p.text(cell.min + vec2(74.0, 64.0), Align2::LEFT_CENTER, text, regular(36.0), TEXT);
    p.text(Pos2::new(t.right() + 8.0, cell.top() + 65.0), Align2::LEFT_CENTER, m.unit, semibold(12.0), DIM);
    let plot = Rect::from_min_max(cell.right_top() + vec2(16.0, 16.0), r.max - vec2(16.0, 16.0));
    chart(&p, plot, m.max, &values, color);
}

fn gauge(p: &Painter, c: Pos2, radius: f32, part: f32, color: Color32) {
    let arc = |to: f32| -> Vec<Pos2> {
        (0..=32)
            .map(|i| {
                let a = (135.0 + 270.0 * to * i as f32 / 32.0).to_radians();
                c + radius * vec2(a.cos(), a.sin())
            })
            .collect()
    };
    p.add(Shape::line(arc(1.0), Stroke::new(4.0, Color32::from_gray(62))));
    if part > 0.005 {
        p.add(Shape::line(arc(part.min(1.0)), Stroke::new(4.0, color)));
    }
}

fn chart(p: &Painter, r: Rect, max: f32, values: &[Option<f32>], color: Color32) {
    p.rect_filled(r, 0.0, CELL);
    let top = values.iter().flatten().fold(max, |a, &b| a.max(b));
    let step = r.width() / (crate::HISTORY - 1) as f32;
    let at = |i: usize, v: f32| Pos2::new(r.left() + step * i as f32, r.bottom() - r.height() * (v.max(0.0) / top));
    // Los huecos sin dato cortan la grafica en vez de dibujarse como cero.
    let mut fill = egui::Mesh::default();
    for (i, pair) in values.windows(2).enumerate() {
        if let [Some(a), Some(b)] = pair {
            let (a, b, n) = (at(i, *a), at(i + 1, *b), fill.vertices.len() as u32);
            for q in [a, b, Pos2::new(b.x, r.bottom()), Pos2::new(a.x, r.bottom())] {
                fill.colored_vertex(q, color.gamma_multiply(0.45));
            }
            fill.add_triangle(n, n + 1, n + 2);
            fill.add_triangle(n, n + 2, n + 3);
            p.line_segment([a, b], Stroke::new(1.5, color));
        }
    }
    p.add(Shape::mesh(fill));
}

fn describe(name: &str) -> &'static str {
    match name {
        "Anti-Lag" => "Acorta el tiempo entre el ratón y la pantalla",
        "Chill" => "Baja los FPS cuando no hay movimiento para gastar menos",
        "Boost" => "Reduce la resolución en movimientos rápidos",
        "Nitidez de imagen (RIS)" => "Realza los detalles de la imagen",
        "Super Resolution (RSR)" => "Escala juegos a pantalla completa desde menor resolución",
        "Fluid Motion Frames (AFMF)" => "Genera fotogramas intermedios",
        "Enhanced Sync" => "Reduce los cortes de imagen con poca latencia",
        "Límite de FPS (FRTC)" => "Fija un máximo de fotogramas por segundo",
        "Sincronización vertical" => "Ajusta los fotogramas al refresco del monitor",
        "Antialiasing" => "Suaviza los bordes dentados",
        "Antialiasing morfológico" => "Suavizado de bordes por posprocesado",
        "Filtrado anisótropo" => "Mejora las texturas vistas en ángulo",
        "Teselación" => "Nivel de detalle de la geometría",
        "FSR forzado por el driver" => "Usa una versión más reciente de FSR en juegos compatibles",
        SHADER_CACHE => "Útil si un juego va a tirones o se ve mal",
        "Modo de escalado" => "Cómo se llena la pantalla con otra resolución",
        "Profundidad de color" => "La pantalla parpadea un instante al cambiarla",
        "Formato de píxel" => "La pantalla parpadea un instante al cambiarlo",
        CUSTOM_COLOR => "Colores de toda la pantalla, no solo de los juegos",
        "HDCP" => "Protección de contenido en vídeo comercial",
        "Vari-Bright" => "Ajusta el brillo para ahorrar batería",
        "Escalado por GPU" => "La gráfica adapta la imagen al monitor",
        "Escalado por enteros" => "Amplía sin suavizar los píxeles",
        "Nitidez en el escritorio" => "Realza también el escritorio y las aplicaciones",
        "Escalado de vídeo" => "Mejora vídeos de baja resolución",
        "Superresolución de vídeo" => "Reduce artefactos en vídeos comprimidos",
        "FreeSync" => "Refresco variable del monitor",
        "Superresolución virtual (VSR)" => "Dibuja por encima de la resolución nativa",
        "Smart Access Memory" => "La CPU accede a toda la memoria de vídeo",
        "Curva de ventilador" => "Velocidad según la temperatura",
        "Límite de potencia" => "Margen de consumo sobre el valor de fábrica",
        _ => "",
    }
}

fn fact(ui: &egui::Ui, center: Pos2, label: &str, value: &str, note: &str) {
    let p = ui.painter();
    p.text(center - vec2(0.0, 22.0), Align2::CENTER_CENTER, label, regular(13.0), DIM);
    p.text(center, Align2::CENTER_CENTER, value, regular(16.0), TEXT);
    p.text(center + vec2(0.0, 21.0), Align2::CENTER_CENTER, note, regular(12.0), DIM);
}

/// Fila de ajuste: nombre y descripcion a la izquierda, estado e interruptor a la derecha.
fn feature_row(ui: &mut egui::Ui, f: &Feature, first: bool, last: bool) -> Option<Change> {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::hover());
    let (t, b) = (if first { 3 } else { 0 }, if last { 3 } else { 0 });
    let split = r.left() + (r.width() / 2.0).round();
    let left = Rect::from_min_max(r.min, Pos2::new(split - 1.0, r.bottom()));
    let right = Rect::from_min_max(Pos2::new(split + 1.0, r.top()), r.max);
    ui.painter().rect_filled(r, CornerRadius { nw: t, ne: t, sw: b, se: b }, Color32::from_gray(24));
    ui.painter().rect_filled(left, CornerRadius { nw: t, sw: b, ne: 0, se: 0 }, CELL);
    ui.painter().rect_filled(right, CornerRadius { ne: t, se: b, nw: 0, sw: 0 }, CARD);
    let about = describe(f.name);
    let y = if about.is_empty() { 28.0 } else { 19.0 };
    let title = if f.supported { TEXT } else { Color32::from_gray(190) };
    let name = ui.painter().text(left.min + vec2(16.0, y), Align2::LEFT_CENTER, f.name, regular(14.0), title);
    if !about.is_empty() {
        clipped(ui, left.min + vec2(16.0, 34.0), left.width() - 28.0, about, 12.0, DIM);
        let c = Pos2::new(name.right() + 20.0, name.center().y + 1.5);
        if c.x < left.right() - 14.0 {
            ui.painter().circle_stroke(c, 8.0, Stroke::new(1.6, DIM));
            ui.painter().text(c, Align2::CENTER_CENTER, "?", semibold(12.0), DIM);
            let id = ui.scope_id().with(("help", &f.group, f.name));
            ui.interact(Rect::from_center_size(c, Vec2::splat(18.0)), id, Sense::hover()).on_hover_text(about);
        }
    }
    let id = ui.scope_id().with(("main", &f.group, f.name));
    if let Some(l) = f.main_choice() {
        return dropdown(ui, right, l, id).map(|v| Change::Level(0, v));
    }
    if f.supported && matches!(f.name, SHADER_CACHE | CUSTOM_COLOR) {
        let (label, again) = if f.name == SHADER_CACHE { ("Borrar", "Pulsa otra vez para borrar") } else { ("Restablecer", "Pulsa otra vez") };
        return confirm_button(ui, right, id, label, again).then_some(Change::Run);
    }
    let status = match (f.supported, f.enabled, f.detail.is_empty()) {
        (false, ..) => "No compatible".into(),
        (_, _, true) => f.status().to_string(),
        // Los niveles ya se ven en sus propias filas.
        (_, Some(true), _) if !f.levels.is_empty() => f.status().to_string(),
        (_, Some(_), _) => format!("{} · {}", f.status(), f.detail),
        _ => f.detail.clone(),
    };
    let room = right.width() - if f.enabled.is_some() { 72.0 } else { 28.0 };
    clipped(ui, Pos2::new(right.left() + 16.0, r.top() + 18.0), room, &status, 14.0, DIM);
    let on = f.enabled.filter(|_| f.writable())?;
    let sw = Rect::from_center_size(Pos2::new(r.right() - 32.0, r.center().y), vec2(32.0, 12.0));
    let resp = ui.interact(sw.expand(8.0), ui.scope_id().with(("switch", &f.group, f.name)), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, on, f.name));
    ui.painter().rect_filled(sw, 6.0, if on { RED } else { Color32::from_gray(128) });
    let knob = Pos2::new(if on { sw.right() - 8.0 } else { sw.left() + 8.0 }, sw.center().y);
    if resp.hovered() || resp.has_focus() {
        ui.painter().circle_filled(knob, 12.0, Color32::from_white_alpha(28));
    }
    ui.painter().circle_filled(knob, 8.0, Color32::WHITE);
    resp.on_hover_cursor(CursorIcon::PointingHand).clicked().then_some(Change::On(!on))
}

/// Texto y flecha; al pulsar se abre la lista de opciones.
fn dropdown(ui: &mut egui::Ui, r: Rect, l: &Level, id: egui::Id) -> Option<i32> {
    let resp = ui.interact(r, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let active = resp.hovered() || resp.has_focus();
    let color = if active { TEXT } else { DIM };
    let now = l.options.iter().find(|o| o.0 == l.value).map_or("Otro valor", |o| o.1);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, now));
    if active {
        ui.painter().rect_filled(r, 3.0, HOVER);
    }
    clipped(ui, r.left_top() + vec2(16.0, 18.0), r.width() - 64.0, now, 14.0, color);
    chevron(ui.painter(), r.right_center() - vec2(28.0, 0.0), true, color);
    let mut picked = None;
    let frame = egui::Frame::new().fill(TITLE).stroke(Stroke::new(1.0, LINE)).corner_radius(3);
    egui::Popup::menu(&resp).frame(frame).show(|ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        for (v, text) in &l.options {
            let (o, resp) = ui.allocate_exact_size(vec2(r.width() - 2.0, 38.0), Sense::click());
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, *v == l.value, *text));
            if *v == l.value {
                ui.painter().rect_filled(o, 0.0, RED);
            } else if resp.hovered() || resp.has_focus() {
                ui.painter().rect_filled(o, 0.0, LINE);
            }
            ui.painter().text(o.left_center() + vec2(16.0, 0.0), Align2::LEFT_CENTER, *text, regular(14.0), TEXT);
            if resp.clicked() {
                picked = Some(*v).filter(|v| *v != l.value);
            }
        }
    });
    picked
}

/// Boton que pide una segunda pulsacion durante cuatro segundos.
fn confirm_button(ui: &mut egui::Ui, r: Rect, id: egui::Id, label: &str, again: &str) -> bool {
    let now = ui.input(|i| i.time);
    let armed = ui.data(|d| d.get_temp::<f64>(id)).is_some_and(|t| now < t);
    let b = Rect::from_min_size(r.left_center() + vec2(12.0, -18.0), vec2((r.width() - 24.0).min(240.0), 36.0));
    let resp = ui.interact(b, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let label = if armed { again } else { label };
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    if armed {
        ui.painter().rect_filled(b, 3.0, RED);
        ui.ctx().request_repaint_after_secs(1.0);
    } else {
        let line = if resp.hovered() || resp.has_focus() { DIM } else { LINE };
        ui.painter().rect_stroke(b, 3.0, Stroke::new(2.0, line), StrokeKind::Inside);
    }
    ui.painter().text(b.center(), Align2::CENTER_CENTER, label, regular(14.0), TEXT);
    if !resp.clicked() {
        return false;
    }
    // Un plazo ya vencido equivale a no haber pulsado.
    let until = if armed { 0.0 } else { now + 4.0 };
    ui.data_mut(|d| d.insert_temp(id, until));
    armed
}


/// Fila con deslizador. Devuelve el valor al soltarlo, no durante el arrastre: asi el driver recibe un solo cambio.
fn level_row(ui: &mut egui::Ui, l: &Level, id: egui::Id, last: bool) -> Option<i32> {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::hover());
    let b = if last { 3 } else { 0 };
    let split = r.left() + (r.width() / 2.0).round();
    let left = Rect::from_min_max(r.min, Pos2::new(split - 1.0, r.bottom()));
    let right = Rect::from_min_max(Pos2::new(split + 1.0, r.top()), r.max);
    ui.painter().rect_filled(r, CornerRadius { nw: 0, ne: 0, sw: b, se: b }, Color32::from_gray(24));
    ui.painter().rect_filled(left, CornerRadius { nw: 0, sw: b, ne: 0, se: 0 }, CELL);
    ui.painter().rect_filled(right, CornerRadius { ne: 0, se: b, nw: 0, sw: 0 }, CARD);
    ui.painter().text(left.left_center() + vec2(16.0, 0.0), Align2::LEFT_CENTER, l.label, regular(14.0), TEXT);
    if !l.options.is_empty() {
        return dropdown(ui, right, l, id);
    }

    let track = Rect::from_min_max(Pos2::new(right.left() + 112.0, r.center().y - 2.0), Pos2::new(r.right() - 24.0, r.center().y + 2.0));
    let resp = ui.interact(track.expand2(vec2(10.0, 16.0)), id, Sense::click_and_drag());
    if resp.clicked() || resp.drag_started() {
        resp.request_focus();
    }
    let mut value = ui.data(|d| d.get_temp::<i32>(id)).unwrap_or(l.value);
    if let Some(p) = resp.interact_pointer_pos() {
        let t = ((p.x - track.left()) / track.width()).clamp(0.0, 1.0);
        value = l.snap(l.min + (t * (l.max - l.min) as f32).round() as i32);
        ui.data_mut(|d| d.insert_temp(id, value));
    }
    let mut done = resp.clicked() || resp.drag_stopped();
    if resp.has_focus() {
        // Las flechas afinan de uno en uno en vez de saltar a otro control.
        let filter = egui::EventFilter { horizontal_arrows: true, ..Default::default() };
        ui.memory_mut(|m| m.set_focus_lock_filter(id, filter));
        let count = |k| ui.input(|i| i.num_presses(k)) as i32;
        let moved = count(egui::Key::ArrowRight) - count(egui::Key::ArrowLeft);
        if moved != 0 {
            value = l.snap(value + moved * l.step.max(1));
            done = true;
        }
    }
    resp.widget_info(|| egui::WidgetInfo::slider(true, value as f64, l.label));
    let x = track.left() + track.width() * (value - l.min) as f32 / (l.max - l.min).max(1) as f32;
    // El numero tambien se puede escribir o arrastrar: el limite de FPS llega a 1000.
    let area = Rect::from_min_size(right.left_center() + vec2(12.0, -14.0), vec2(74.0, 28.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area).id_salt(id));
    let look = &mut child.visuals_mut().widgets;
    for w in [&mut look.inactive, &mut look.hovered, &mut look.active] {
        (w.weak_bg_fill, w.bg_fill, w.bg_stroke) = (CARD, CARD, Stroke::new(1.0, LINE));
    }
    look.hovered.bg_stroke.color = DIM;
    let mut typed = value;
    let number = egui::DragValue::new(&mut typed)
        .range(l.min..=l.max)
        .speed(0.2 * l.step.max(1) as f64)
        .suffix(if l.unit.is_empty() { String::new() } else { format!(" {}", l.unit) })
        .update_while_editing(false);
    let field = child.add_sized(area.size(), number);
    if field.changed() {
        value = l.snap(typed);
        ui.data_mut(|d| d.insert_temp(id, value));
        done |= !field.dragged();
    }
    done |= field.drag_stopped();
    ui.painter().rect_filled(track, 2.0, LINE);
    ui.painter().rect_filled(Rect::from_min_max(track.min, Pos2::new(x, track.bottom())), 2.0, RED);
    if resp.hovered() || resp.dragged() || resp.has_focus() {
        ui.painter().circle_filled(Pos2::new(x, r.center().y), 14.0, Color32::from_white_alpha(28));
    }
    ui.painter().rect_filled(Rect::from_center_size(Pos2::new(x, r.center().y), vec2(11.0, 20.0)), 2.0, Color32::WHITE);
    resp.on_hover_cursor(CursorIcon::PointingHand);
    if done {
        ui.data_mut(|d| d.remove::<i32>(id));
    }
    (done && value != l.value).then_some(value)
}

/// Bloques de filas; las que van juntas comparten bloque, como el escalado o el color.
fn blocks(ui: &mut egui::Ui, s: &mut State, group: &str, names: &[&[&str]]) {
    ui.scope(|ui| {
        ui.set_max_width(COLUMN.min(ui.available_width()));
        for block in names {
            let list: Vec<Feature> =
                block.iter().filter_map(|n| s.features.iter().find(|f| f.group == group && f.name == *n).cloned()).collect();
            for (i, f) in list.iter().enumerate() {
                if i > 0 {
                    ui.add_space(2.0);
                }
                // Como en Adrenalin, los niveles aparecen al activar la funcion.
                let skip = f.main_choice().is_some() as usize;
                let levels: Vec<usize> = (skip..f.levels.len()).filter(|k| f.supported && f.shows(*k)).collect();
                let last = i + 1 == list.len();
                let mut change = feature_row(ui, f, i == 0, last && levels.is_empty());
                for k in &levels {
                    ui.add_space(2.0);
                    let id = ui.scope_id().with(("level", &f.group, f.name, k));
                    if let Some(v) = level_row(ui, &f.levels[*k], id, last && Some(k) == levels.last()) {
                        change = Some(Change::Level(*k, v));
                    }
                }
                if let Some(change) = change {
                    s.requests.push((f.group.clone(), f.name, change));
                    // Respuesta inmediata; el driver confirma o corrige enseguida.
                    if let Some(own) = s.features.iter_mut().find(|o| o.group == f.group && o.name == f.name) {
                        own.apply(change);
                    }
                }
            }
            if !list.is_empty() {
                ui.add_space(GAP);
            }
        }
    });
}
fn heading(ui: &mut egui::Ui, text: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 62.0), Sense::hover());
    ui.painter().text(r.left_top() + vec2(0.0, 30.0), Align2::LEFT_CENTER, text, semibold(17.0), DIM);
}
fn gpu_label(ui: &mut egui::Ui, s: &State) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::hover());
    ui.painter().text(r.left_center(), Align2::LEFT_CENTER, &s.info.name, regular(14.0), TEXT);
}
/// Dos columnas si caben; si no, una debajo de otra.
fn pair(ui: &mut egui::Ui, s: &mut State, mut add: impl FnMut(&mut egui::Ui, &mut State, usize)) {
    let gap = 32.0;
    if ui.available_width() < 1000.0 {
        add(ui, s, 0);
        add(ui, s, 1);
        return;
    }
    let w = (ui.available_width() - gap) / 2.0;
    ui.horizontal_top(|ui| {
        for i in 0..2 {
            ui.vertical(|ui| {
                ui.set_width(w);
                add(ui, s, i);
            });
            if i == 0 {
                ui.add_space(gap);
            }
        }
    });
}

/// Boton con borde. Relleno en rojo si es la accion principal.
fn button(ui: &egui::Ui, r: Rect, id: impl std::hash::Hash + std::fmt::Debug, label: &str, main: bool) -> egui::Response {
    let resp = ui.interact(r, ui.scope_id().with(id), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let active = resp.hovered() || resp.has_focus();
    if main {
        ui.painter().rect_filled(r, 3.0, if active { Color32::from_rgb(240, 20, 68) } else { RED });
    } else {
        ui.painter().rect_stroke(r, 3.0, Stroke::new(2.0, if active { DIM } else { LINE }), StrokeKind::Inside);
    }
    ui.painter().text(r.center(), Align2::CENTER_CENTER, label, regular(14.0), TEXT);
    resp
}

/// Lista de juegos con perfil.
fn games(ui: &mut egui::Ui, s: &mut State, editing: &mut String, programs: &mut Vec<String>) -> Option<Page> {
    let mut next = None;
    heading(ui, "Perfiles por juego");
    let text = "Al abrir el juego, Brasa pone sus ajustes. Al cerrarlo, devuelve los tuyos.";
    put(ui.painter(), ui.cursor().min, text, 14.0, DIM, false);
    ui.add_space(36.0);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
    let ready = s.dir.is_some() && !s.features.is_empty();
    let mut added = None;
    if ready {
        let b = Rect::from_min_size(r.min, vec2(230.0, 40.0));
        let resp = button(ui, b, "open", "Agregar programa abierto", true);
        if resp.clicked() {
            *programs = window::open_programs();
        }
        let frame = egui::Frame::new().fill(TITLE).stroke(Stroke::new(1.0, LINE)).corner_radius(3);
        egui::Popup::menu(&resp).frame(frame).show(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            egui::ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
                if programs.is_empty() {
                    let (o, _) = ui.allocate_exact_size(vec2(420.0, 38.0), Sense::hover());
                    put(ui.painter(), o.min + vec2(16.0, 10.0), "No hay programas abiertos", 14.0, DIM, false);
                }
                for p in programs.iter() {
                    let (o, resp) = ui.allocate_exact_size(vec2(420.0, 52.0), Sense::click());
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, profiles::name(p)));
                    if resp.hovered() || resp.has_focus() {
                        ui.painter().rect_filled(o, 0.0, LINE);
                    }
                    clipped(ui, o.min + vec2(16.0, 7.0), 388.0, profiles::name(p), 14.0, TEXT);
                    clipped(ui, o.min + vec2(16.0, 28.0), 388.0, p, 12.0, DIM);
                    if resp.clicked() {
                        added = Some(p.clone());
                    }
                }
            });
        });
        let b = Rect::from_min_size(r.min + vec2(246.0, 0.0), vec2(160.0, 40.0));
        if button(ui, b, "browse", "Buscar archivo…", false).clicked() {
            // El dialogo de Windows bloquea: va en su hilo y deja el resultado para el siguiente fotograma.
            let ctx = ui.ctx().clone();
            std::thread::spawn(move || {
                if let Some(p) = window::pick_program() {
                    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("picked"), p));
                    ctx.request_repaint();
                }
            });
        }
    } else {
        put(ui.painter(), r.min, "Esperando al driver…", 14.0, DIM, false);
    }
    added = added.or_else(|| ui.data_mut(|d| d.remove_temp::<String>(egui::Id::unique("picked"))));
    if let Some(path) = added.filter(|_| ready) {
        match s.profiles.iter().find(|p| p.path.eq_ignore_ascii_case(&path)) {
            Some(p) => *editing = p.path.clone(),
            None => {
                *editing = path.clone();
                s.profiles.push(profiles::Profile { path, values: profiles::profile_values(&s.features) });
                s.save_profiles = true;
            }
        }
        next = Some(Profile);
    }
    ui.add_space(GAP);
    if s.profiles.is_empty() {
        put(ui.painter(), ui.cursor().min, "Todavía no tienes ningún perfil.", 14.0, DIM, false);
    }
    let mut gone = None;
    for p in &s.profiles {
        let r = {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width().min(COLUMN * 1.4), 72.0), Sense::hover());
            ui.painter().rect_filled(r, 3.0, CARD);
            r
        };
        let playing = s.playing.as_ref() == Some(&p.path);
        if playing {
            ui.painter().rect_filled(Rect::from_min_size(r.min, vec2(4.0, r.height())), 0.0, RED);
        }
        let room = r.width() - 440.0;
        clipped(ui, r.min + vec2(20.0, 14.0), room, p.name(), 16.0, TEXT);
        clipped(ui, r.min + vec2(20.0, 42.0), room, &p.path, 12.0, DIM);
        let at = Pos2::new(r.right() - 400.0, r.center().y);
        let (state, color) = if playing { ("En uso", TEXT) } else { ("En espera", DIM) };
        ui.painter().text(at, Align2::LEFT_CENTER, state, regular(14.0), color);
        let edit = Rect::from_min_size(Pos2::new(r.right() - 300.0, r.center().y - 18.0), vec2(110.0, 36.0));
        if button(ui, edit, ("edit", &p.path), "Editar", false).clicked() {
            *editing = p.path.clone();
            next = Some(Profile);
        }
        let area = Rect::from_min_max(Pos2::new(edit.right() + 4.0, r.top()), r.max);
        if confirm_button(ui, area, ui.scope_id().with(("remove", &p.path)), "Quitar", "Pulsa otra vez") {
            gone = Some(p.path.clone());
        }
        ui.add_space(8.0);
    }
    if let Some(path) = gone {
        s.profiles.retain(|p| p.path != path);
        s.save_profiles = true;
    }
    next
}

/// Los mismos controles que en Gráficos, pero guardan en el perfil en vez de cambiar el driver.
fn profile_page(ui: &mut egui::Ui, s: &mut State, path: &str) -> Option<Page> {
    let Some(i) = s.profiles.iter().position(|p| p.path == path) else { return Some(Games) };
    heading(ui, &format!("Perfil de {}", s.profiles[i].name()));
    let playing = s.playing.as_deref() == Some(path);
    let text = if playing { "En uso: los cambios se aplican al momento." } else { "Se aplicará al abrir el juego. Aquí no cambias tus ajustes generales." };
    put(ui.painter(), ui.cursor().min, text, 14.0, DIM, false);
    ui.add_space(22.0);
    put(ui.painter(), ui.cursor().min, "RSR no se puede elegir por juego: se cambia en Gráficos.", 14.0, DIM, false);
    ui.add_space(24.0);
    let mut own = State { features: profiles::overlay(&s.features, &s.profiles[i].values), ..Default::default() };
    graphics_rows(ui, &mut own);
    if !own.requests.is_empty() {
        for (_, name, change) in &own.requests {
            if *change == Change::On(true) {
                profiles::drop_rivals(&mut own.features, name);
            }
        }
        s.profiles[i].values.extend(profiles::values(&own.features));
        s.save_profiles = true;
    }
    None
}

fn graphics(ui: &mut egui::Ui, s: &mut State) {
    gpu_label(ui, s);
    if let Some(p) = &s.playing {
        let text = format!("Perfil de {} en uso. Lo que cambies aquí se queda; el resto vuelve al cerrar el juego.", profiles::name(p));
        put(ui.painter(), ui.cursor().min + vec2(0.0, 4.0), &text, 14.0, YELLOW, false);
        ui.add_space(28.0);
    }
    graphics_rows(ui, s);
}
fn graphics_rows(ui: &mut egui::Ui, s: &mut State) {
    pair(ui, s, |ui, s, i| {
        if i == 0 {
            heading(ui, "Opciones de gráficos");
            blocks(ui, s, "Gráficos", &[
                &["Super Resolution (RSR)"], &["Fluid Motion Frames (AFMF)"], &["FSR forzado por el driver"], &["Anti-Lag"],
                &["Boost"], &["Chill"], &["Nitidez de imagen (RIS)"], &["Enhanced Sync"], &["Sincronización vertical"],
            ]);
        } else {
            heading(ui, "Avanzado");
            blocks(ui, s, "Gráficos", &[
                &["Límite de FPS (FRTC)"], &["Antialiasing", "Antialiasing morfológico"], &["Filtrado anisótropo"],
                &["Teselación"], &["Nitidez en el escritorio"], &["Borrar caché de sombreadores"],
            ]);
        }
    });
}
fn displays(ui: &mut egui::Ui, s: &mut State) {
    let mut groups: Vec<String> = vec![];
    for f in &s.features {
        if f.group.starts_with("Pantalla") && !groups.contains(&f.group) {
            groups.push(f.group.clone());
        }
    }
    for g in groups {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::hover());
        ui.painter().text(r.left_center(), Align2::LEFT_CENTER, &g, regular(14.0), TEXT);
        pair(ui, s, |ui, s, i| {
            if i == 0 {
                heading(ui, "Opciones de pantalla");
                blocks(ui, s, &g, &[
                    &["FreeSync"], &["Superresolución virtual (VSR)"],
                    &["Escalado por GPU", "Modo de escalado", "Escalado por enteros"],
                    &["Profundidad de color", "Formato de píxel"],
                ]);
            } else {
                heading(ui, "Color y resolución");
                blocks(ui, s, &g, &[&["Color personalizado"], &["Resoluciones personalizadas"], &["HDCP"], &["Vari-Bright"]]);
            }
        });
    }
}
fn smart(ui: &mut egui::Ui, s: &mut State) {
    heading(ui, "Tecnologías");
    blocks(ui, s, "Ajuste de GPU", &[&["Smart Access Memory"]]);
    blocks(ui, s, "Vídeo", &[&["Escalado de vídeo"], &["Superresolución de vídeo"]]);
}
fn search(ui: &mut egui::Ui, s: &mut State, query: &str) {
    heading(ui, &format!("Resultados de «{}»", query.trim()));
    let q = query.trim().to_lowercase();
    let hits: Vec<(String, &'static str)> = s
        .features
        .iter()
        .filter(|f| f.name.to_lowercase().contains(&q) || describe(f.name).to_lowercase().contains(&q))
        .map(|f| (f.group.clone(), f.name))
        .collect();
    if hits.is_empty() {
        put(ui.painter(), ui.cursor().min, "Nada coincide con la búsqueda.", 14.0, DIM, false);
    }
    for (group, name) in hits {
        blocks(ui, s, &group, &[&[name]]);
    }
}

/// Potencia, Zero RPM y los botones. Nada llega al driver hasta pulsar «Aplicar» dos veces.
fn tuning_controls(ui: &mut egui::Ui, s: &mut State, t: &Tuning, draft: &mut Tune) {
    heading(ui, "Potencia y ventilador");
    let id = ui.scope_id().with("tuning");
    if let Some(v) = draft.power {
        let l = Level { label: "Límite de potencia", unit: "%", value: v, min: t.powers.0, max: t.powers.1, step: 1, options: vec![] };
        if let Some(v) = level_row(ui, &l, id.with("power"), draft.zero_rpm.is_none()) {
            draft.power = Some(v);
        }
        ui.add_space(2.0);
    }
    if let Some(on) = draft.zero_rpm {
        let options = vec![(1, "Parado con la gráfica fría"), (0, "Siempre girando")];
        let l = Level { label: "Zero RPM", unit: "", value: on as i32, min: 0, max: 0, step: 1, options };
        if let Some(v) = level_row(ui, &l, id.with("zero"), true) {
            draft.zero_rpm = Some(v == 1);
        }
    }
    ui.add_space(GAP);
    let changes = tuning_changes(&t.now, draft);
    let hot = draft.power > t.now.power;
    let r = block(ui, 84.0 + 22.0 * (changes.len().max(1) + hot as usize) as f32);
    let mut at = r.min + vec2(16.0, 14.0);
    if changes.is_empty() {
        put(ui.painter(), at, "Sin cambios pendientes", 14.0, DIM, false);
        at.y += 22.0;
    }
    for c in &changes {
        clipped(ui, at, r.width() - 32.0, c, 14.0, TEXT);
        at.y += 22.0;
    }
    if hot {
        clipped(ui, at, r.width() - 32.0, "Más potencia es más calor, ruido y consumo.", 14.0, YELLOW);
    }
    let row = Rect::from_min_max(Pos2::new(r.left() + 4.0, r.bottom() - 58.0), Pos2::new(r.right() - 4.0, r.bottom() - 6.0));
    let third = row.width() / 3.0;
    let area = |k: usize| Rect::from_min_size(row.min + vec2(third * k as f32, 0.0), vec2(third, row.height()));
    if !changes.is_empty() {
        // El identificador incluye los valores: si cambian entre las dos pulsaciones, hay que empezar otra vez.
        if confirm_button(ui, area(0), id.with(("apply", format!("{draft:?}"))), "Aplicar", "Pulsa otra vez") {
            s.tune = Some(TuneRequest::Apply(draft.clone()));
        }
        let b = Rect::from_min_size(area(1).left_center() + vec2(12.0, -18.0), vec2(third - 24.0, 36.0));
        if button(ui, b, "discard", "Descartar", false).clicked() {
            *draft = t.now.clone();
        }
    }
    if !t.factory && confirm_button(ui, area(2), id.with("reset"), "Valores de fábrica", "Pulsa otra vez") {
        s.tune = Some(TuneRequest::Reset);
    }
}

fn tuning_changes(now: &Tune, draft: &Tune) -> Vec<String> {
    let mut out = vec![];
    if let (Some(a), Some(b)) = (now.power, draft.power)
        && a != b
    {
        out.push(format!("Límite de potencia: de {a} % a {b} %"));
    }
    if now.zero_rpm != draft.zero_rpm {
        let text = if draft.zero_rpm == Some(true) { "El ventilador se parará con la gráfica fría" } else { "El ventilador girará siempre" };
        out.push(text.into());
    }
    for (a, b) in now.curve.iter().zip(&draft.curve).filter(|(a, b)| a != b) {
        out.push(format!("Ventilador: de {} % a {} °C a {} % a {} °C", a.1, a.0, b.1, b.0));
    }
    out
}

/// Curva con puntos que se arrastran o se mueven con las flechas. Un punto nunca pasa a sus vecinos.
fn fan_curve(ui: &mut egui::Ui, t: &Tuning, draft: &mut Tune, temp: Option<f64>) {
    if draft.curve.is_empty() {
        return;
    }
    heading(ui, "Curva del ventilador");
    let r = block(ui, 300.0);
    let plot = Rect::from_min_max(r.min + vec2(56.0, 20.0), r.max - vec2(24.0, 40.0));
    let (tr, sr) = (t.temps, (0, 100));
    let part = |v: f32, (a, b): (i32, i32)| (v - a as f32) / (b - a).max(1) as f32;
    let at = |c: f32, s: f32| Pos2::new(plot.left() + plot.width() * part(c, tr), plot.bottom() - plot.height() * part(s, sr));
    for s in [0, 25, 50, 75, 100] {
        let y = at(tr.0 as f32, s as f32).y;
        ui.painter().hline(plot.x_range(), y, Stroke::new(1.0, LINE));
        ui.painter().text(Pos2::new(plot.left() - 10.0, y), Align2::RIGHT_CENTER, format!("{s} %"), regular(12.0), DIM);
    }
    for c in (tr.0..=tr.1).filter(|c| c % 25 == 0) {
        let x = at(c as f32, 0.0).x;
        ui.painter().vline(x, plot.y_range(), Stroke::new(1.0, LINE));
        ui.painter().text(Pos2::new(x, plot.bottom() + 8.0), Align2::CENTER_TOP, format!("{c} °C"), regular(12.0), DIM);
    }
    if let Some(c) = temp.map(|c| c as f32).filter(|c| (tr.0 as f32..=tr.1 as f32).contains(c)) {
        ui.painter().vline(at(c, 0.0).x, plot.y_range(), Stroke::new(2.0, YELLOW.gamma_multiply(0.6)));
        ui.painter().text(at(c, 100.0) + vec2(6.0, 2.0), Align2::LEFT_TOP, format!("Ahora {c:.0} °C"), regular(12.0), YELLOW);
    }
    let mut label = None;
    for i in 0..draft.curve.len() {
        let id = ui.scope_id().with(("fan", i));
        let (c, s) = draft.curve[i];
        let resp = ui.interact(Rect::from_center_size(at(c as f32, s as f32), Vec2::splat(28.0)), id, Sense::click_and_drag());
        let resp = resp.on_hover_cursor(CursorIcon::Grab);
        if resp.clicked() || resp.drag_started() {
            resp.request_focus();
        }
        let mut want = (c, s);
        if resp.dragged()
            && let Some(p) = resp.interact_pointer_pos()
        {
            let pick = |t: f32, (a, b): (i32, i32)| (a as f32 + t * (b - a) as f32).round() as i32;
            want = (pick((p.x - plot.left()) / plot.width(), tr), pick((plot.bottom() - p.y) / plot.height(), sr));
        }
        if resp.has_focus() {
            let filter = egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
            ui.memory_mut(|m| m.set_focus_lock_filter(id, filter));
            let count = |k| ui.input(|i| i.num_presses(k)) as i32;
            want.0 += count(egui::Key::ArrowRight) - count(egui::Key::ArrowLeft);
            want.1 += count(egui::Key::ArrowUp) - count(egui::Key::ArrowDown);
        }
        if want != (c, s) {
            space_curve(&mut draft.curve, tr.0);
            draft.curve[i] = keep_between(&draft.curve, i, want, t);
        }
        let name = format!("Punto {}: {} % a {} °C", i + 1, draft.curve[i].1, draft.curve[i].0);
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Slider, true, &name));
        if resp.hovered() || resp.dragged() || resp.has_focus() {
            label = Some((i, format!("{} % a {} °C", draft.curve[i].1, draft.curve[i].0)));
        }
    }
    let line = |c: &[(i32, i32)]| {
        let mut v: Vec<Pos2> = c.iter().map(|p| at(p.0 as f32, p.1 as f32)).collect();
        // Fuera de los puntos la velocidad se mantiene.
        v.insert(0, Pos2::new(plot.left(), v[0].y));
        v.push(Pos2::new(plot.right(), v[v.len() - 1].y));
        v
    };
    if draft.curve != t.now.curve {
        ui.painter().add(Shape::line(line(&t.now.curve), Stroke::new(2.0, DIM.gamma_multiply(0.5))));
    }
    ui.painter().add(Shape::line(line(&draft.curve), Stroke::new(2.0, RED)));
    for (i, p) in draft.curve.iter().enumerate() {
        let p = at(p.0 as f32, p.1 as f32);
        let active = label.as_ref().is_some_and(|l| l.0 == i);
        ui.painter().circle(p, if active { 8.0 } else { 6.0 }, RED, Stroke::new(2.0, TEXT));
    }
    if let Some((i, text)) = label {
        let p = at(draft.curve[i].0 as f32, draft.curve[i].1 as f32);
        // Abajo a la derecha del punto la curva no lo tapa, salvo junto al borde.
        let (d, align) = if p.x > plot.right() - 120.0 { (vec2(-14.0, 10.0), Align2::RIGHT_TOP) } else { (vec2(14.0, 10.0), Align2::LEFT_TOP) };
        ui.painter().text(p + d, align, text, semibold(14.0), TEXT);
    }
}

/// Temperatura siempre creciente, con la separacion que pide el driver, y velocidad que nunca baja.
fn keep_between(curve: &[(i32, i32)], i: usize, want: (i32, i32), t: &Tuning) -> (i32, i32) {
    let low = i.checked_sub(1).map_or((t.temps.0, t.speeds.0), |k| (curve[k].0 + FAN_GAP, curve[k].1));
    let high = curve.get(i + 1).map_or((t.temps.1, t.speeds.1), |n| (n.0 - FAN_GAP, n.1));
    (want.0.min(high.0).max(low.0), want.1.min(high.1).max(low.1))
}

fn tuning(ui: &mut egui::Ui, s: &mut State) {
    let m = s.history.back().copied().unwrap_or_default();
    let factory = s.features.iter().find(|f| f.name == "Valores de fábrica").map(|f| f.detail == "Sin modificar");
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 50.0), Sense::hover());
    let t = ui.painter().text(r.left_center() + vec2(8.0, -4.0), Align2::LEFT_CENTER, "GPU", regular(17.0), TEXT);
    ui.painter().text(t.right_center() + vec2(28.0, 0.0), Align2::LEFT_CENTER, &s.info.name, regular(17.0), DIM);
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 48.0), Sense::hover());
    ui.painter().rect_filled(r, CornerRadius { nw: 3, ne: 3, sw: 0, se: 0 }, CELL);
    ui.painter().text(r.left_center() + vec2(16.0, 0.0), Align2::LEFT_CENTER, "Control de ajuste", semibold(14.0), TEXT);
    ui.add_space(2.0);
    let (r, _) = ui.allocate_exact_size(vec2(w, 104.0), Sense::hover());
    ui.painter().rect_filled(r, 0.0, CELL);
    put(ui.painter(), r.min + vec2(16.0, 17.0), "Estado actual", 12.0, DIM, false);
    for (k, (label, on)) in [("Predeterminado", factory == Some(true)), ("Personalizado", factory == Some(false))].into_iter().enumerate() {
        let b = Rect::from_min_size(r.min + vec2(16.0 + 204.0 * k as f32, 48.0), vec2(198.0, 40.0));
        if on {
            ui.painter().rect_filled(b, 3.0, RED);
            let c = b.right_center() - vec2(20.0, 0.0);
            let tick = vec![c + vec2(-6.0, 0.0), c + vec2(-2.0, 4.0), c + vec2(6.0, -5.0)];
            ui.painter().add(Shape::line(tick, Stroke::new(2.0, TEXT)));
        } else {
            ui.painter().rect_stroke(b, 3.0, Stroke::new(2.0, LINE), StrokeKind::Inside);
        }
        ui.painter().text(b.left_center() + vec2(16.0, 0.0), Align2::LEFT_CENTER, label, regular(14.0), if on { TEXT } else { DIM });
    }
    let meters = [
        ("Velocidad del reloj de GPU", m.clock.map(f64::from), "MHz", 2900.0, RED),
        ("Velocidad de reloj de VRAM", m.vram_clock.map(f64::from), "MHz", 1900.0, YELLOW),
        ("Voltaje", m.voltage.map(f64::from), "mV", 1150.0, RED),
        ("Consumo de energía", m.power, "W", 150.0, RED),
        ("Velocidad del ventilador", m.fan.map(f64::from), "RPM", 3500.0, RED),
        ("Temperatura de GPU", m.temp, "°C", 110.0, RED),
        ("Punto caliente", m.hotspot, "°C", 110.0, RED),
        ("Utilización", m.usage, "%", 100.0, RED),
    ];
    let cols = if w > 900.0 { 4 } else { 2 };
    for row in meters.chunks(cols) {
        ui.add_space(2.0);
        let (r, _) = ui.allocate_exact_size(vec2(w, 82.0), Sense::hover());
        for (k, (label, v, unit, max, color)) in row.iter().enumerate() {
            let cw = w / cols as f32;
            let c = Rect::from_min_size(r.min + vec2(cw * k as f32, 0.0), vec2(cw - if k + 1 < cols { 2.0 } else { 0.0 }, 82.0));
            ui.painter().rect_filled(c, 0.0, CARD);
            put(ui.painter(), c.min + vec2(16.0, 10.0), label, 14.0, DIM, false);
            gauge(ui.painter(), c.min + vec2(32.0, 54.0), 15.0, v.unwrap_or(0.0) as f32 / max, *color);
            let text = v.map_or("N/D".into(), |v| format!("{v:.0}"));
            let t = ui.painter().text(c.min + vec2(57.0, 55.0), Align2::LEFT_CENTER, text, regular(27.0), TEXT);
            ui.painter().text(Pos2::new(t.right() + 7.0, c.top() + 55.0), Align2::LEFT_CENTER, unit, regular(17.0), Color32::from_gray(98));
        }
    }
    ui.add_space(GAP);
    if let Some(t) = s.tuning.clone() {
        let mut draft = s.draft.clone().unwrap_or_else(|| t.now.clone());
        pair(ui, s, |ui, s, i| if i == 0 { tuning_controls(ui, s, &t, &mut draft) } else { fan_curve(ui, &t, &mut draft, m.temp) });
        // Con un ajuste en marcha manda lo que diga el driver al terminar.
        s.draft = Some(draft).filter(|d| *d != t.now && s.tune.is_none());
        ui.add_space(GAP);
    }
    pair(ui, s, |ui, s, i| {
        let left: &[&[&str]] = &[&["Frecuencia y voltaje"], &["Memoria de vídeo"]];
        let right: &[&[&str]] = &[&["Ajuste automático", "Perfiles predefinidos"], &["Smart Access Memory"]];
        blocks(ui, s, "Ajuste de GPU", if i == 0 { left } else { right });
    });
}

fn metrics_page(ui: &mut egui::Ui, s: &mut State, shown: &mut [bool; 5]) {
    let full = ui.available_rect_before_wrap();
    let side = if full.width() > 1050.0 { 380.0 } else { 0.0 };
    let main = Rect::from_min_max(full.min, Pos2::new(full.right() - if side > 0.0 { side + GAP } else { 0.0 }, full.bottom()));
    ui.scope_builder(egui::UiBuilder::new().max_rect(main), |ui| {
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| metrics(ui, s, shown));
    });
    if side > 0.0 {
        let r = Rect::from_min_max(Pos2::new(full.right() - side, full.top()), full.max);
        ui.scope_builder(egui::UiBuilder::new().max_rect(r), |ui| tracking(ui, s, shown));
    }
}

fn metrics(ui: &mut egui::Ui, s: &State, shown: &[bool; 5]) {
    let (vram, ram) = (s.info.vram_mb.max(1) as f32, s.info.ram_mb.max(1) as f32);
    let groups: [(&str, Color32, Vec<Metric>); 5] = [
        ("", RED, vec![metric("Tasa de cuadros", "FPS", 165.0, |m| m.fps.map(f64::from))]),
        (
            &s.info.name,
            RED,
            vec![
                metric("Utilización", "%", 100.0, |m| m.usage),
                metric("Velocidad del reloj", "MHz", 2900.0, |m| m.clock.map(f64::from)),
                metric("Consumo de energía", "W", 150.0, |m| m.power),
                metric("Temperatura", "°C", 110.0, |m| m.temp),
                metric("Punto caliente", "°C", 110.0, |m| m.hotspot),
                metric("Ventilador", "RPM", 3500.0, |m| m.fan.map(f64::from)),
                metric("Voltaje", "mV", 1200.0, |m| m.voltage.map(f64::from)),
            ],
        ),
        (
            &s.info.vram_type,
            YELLOW,
            vec![
                metric("Utilización", "MB", vram, |m| m.vram_used.map(f64::from)),
                metric("Velocidad del reloj", "MHz", 2000.0, |m| m.vram_clock.map(f64::from)),
            ],
        ),
        (&s.info.cpu, GREEN, vec![metric("Utilización", "%", 100.0, |m| m.cpu)]),
        ("", GREEN, vec![metric("Utilización", "MB", ram, |m| m.ram_mb.map(f64::from))]),
    ];
    let two = ui.available_width() > 860.0;
    let w = if two { (ui.available_width() - GAP) / 2.0 } else { ui.available_width() };
    ui.horizontal_top(|ui| {
        for col in 0..if two { 2 } else { 1 } {
            if col > 0 {
                ui.add_space(GAP);
            }
            ui.vertical(|ui| {
                ui.set_width(w);
                for (g, (sub, color, list)) in groups.iter().enumerate() {
                    if !shown[g] || (two && (g > 1) as usize != col) {
                        continue;
                    }
                    let (r, _) = ui.allocate_exact_size(vec2(w, 48.0), Sense::hover());
                    ui.painter().rect_filled(r, CornerRadius { nw: 3, ne: 3, sw: 0, se: 0 }, CELL);
                    let at = r.left_center() + vec2(16.0, 0.0);
                    let t = ui.painter().text(at, Align2::LEFT_CENTER, GROUPS[g], semibold(14.0), TEXT);
                    let at = Pos2::new(t.right() + 16.0, r.center().y);
                    ui.painter().text(at, Align2::LEFT_CENTER, sub, semibold(14.0), DIM);
                    for m in list {
                        ui.add_space(2.0);
                        metric_row(ui, s, m, *color);
                    }
                    ui.add_space(GAP);
                }
            });
        }
    });
}

fn start_log(home: &std::path::Path) -> std::io::Result<(Arc<std::fs::File>, std::path::PathBuf)> {
    let dir = home.join("Documents").join("Brasa");
    std::fs::create_dir_all(&dir)?;
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let path = dir.join(format!("metricas-{secs}.csv"));
    let mut file = std::fs::File::create_new(&path)?;
    writeln!(file, "{CSV_HEADER}")?;
    Ok((Arc::new(file), path))
}

fn tracking(ui: &mut egui::Ui, s: &mut State, shown: &mut [bool; 5]) {
    let full = ui.max_rect();
    let p = ui.painter().clone();
    p.rect_filled(full, 3.0, CARD);
    let head = Rect::from_min_size(full.min, vec2(full.width(), 54.0));
    p.rect_filled(head, CornerRadius { nw: 3, ne: 3, sw: 0, se: 0 }, CELL);
    p.text(head.center(), Align2::CENTER_CENTER, "Seguimiento", semibold(17.0), TEXT);
    p.rect_filled(Rect::from_min_max(head.left_bottom() - vec2(0.0, 4.0), head.right_bottom()), 0.0, RED);
    let b = Rect::from_min_size(head.left_bottom() + vec2(16.0, 10.0), vec2(full.width() - 32.0, 40.0));
    let label = if s.log.is_some() { "Detener registro" } else { "Comenzar a registrar" };
    let resp = ui.interact(b, ui.scope_id().with("log"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    p.rect_filled(b, 3.0, if resp.hovered() { Color32::from_rgb(240, 20, 68) } else { RED });
    p.text(b.center(), Align2::CENTER_CENTER, label, regular(14.0), TEXT);
    if resp.clicked() {
        s.notice = Some(match s.log.take() {
            Some((_, path)) => format!("Registro guardado en {}", path.display()),
            None => match start_log(std::path::Path::new(&std::env::var_os("USERPROFILE").unwrap_or_default())) {
                Ok(l) => {
                    let n = format!("Registrando en {}", l.1.display());
                    s.log = Some(l);
                    n
                }
                Err(e) => format!("No se pudo empezar el registro: {e}"),
            },
        });
    }
    let row = |k: usize| Rect::from_min_size(b.left_bottom() + vec2(-16.0, 12.0 + 58.0 * k as f32), vec2(full.width(), 56.0));
    let r = row(0);
    p.rect_filled(r, 0.0, CELL);
    put(&p, r.min + vec2(16.0, 9.0), "Intervalo de muestreo (s)", 14.0, TEXT, false);
    put(&p, r.min + vec2(16.0, 32.0), "Métricas del hardware", 12.0, DIM, false);
    let track = Rect::from_center_size(Pos2::new(r.right() - 116.0, r.center().y), vec2(96.0, 4.0));
    let resp = ui.interact(track.expand2(vec2(8.0, 14.0)), ui.scope_id().with("interval"), Sense::click_and_drag());
    let (lo, hi) = (0.5, 5.0);
    if let Some(q) = resp.interact_pointer_pos() {
        s.interval = ((lo + (hi - lo) * ((q.x - track.left()) / track.width()).clamp(0.0, 1.0)) * 2.0).round() / 2.0;
    }
    let now = if s.interval > 0.0 { s.interval } else { 1.0 };
    resp.widget_info(|| egui::WidgetInfo::slider(true, now as f64, "Intervalo de muestreo"));
    let x = track.left() + track.width() * (now - lo) / (hi - lo);
    p.rect_filled(track, 2.0, LINE);
    p.rect_filled(Rect::from_min_max(track.min, Pos2::new(x, track.bottom())), 2.0, RED);
    p.rect_filled(Rect::from_center_size(Pos2::new(x, track.center().y), vec2(11.0, 20.0)), 2.0, Color32::WHITE);
    let v = Rect::from_center_size(Pos2::new(r.right() - 34.0, r.center().y), vec2(44.0, 28.0));
    p.rect_stroke(v, 2.0, Stroke::new(2.0, LINE), StrokeKind::Inside);
    p.text(v.center(), Align2::CENTER_CENTER, format!("{now}"), regular(13.0), DIM);
    for (k, on) in shown.iter_mut().enumerate() {
        let r = row(k + 1);
        if r.bottom() > full.bottom() {
            break;
        }
        let resp = ui.interact(r, ui.scope_id().with(("eye", k)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, *on, GROUPS[k]));
        p.rect_filled(r, 0.0, if resp.hovered() { HOVER } else { CELL });
        chevron(&p, r.left_center() + vec2(20.0, 0.0), *on, TEXT);
        p.text(r.left_center() + vec2(44.0, 0.0), Align2::LEFT_CENTER, GROUPS[k], regular(14.0), TEXT);
        eye(&p, r.right_center() - vec2(32.0, 0.0), *on);
        if resp.clicked() {
            *on = !*on;
        }
    }
}
fn eye(p: &Painter, c: Pos2, on: bool) {
    let color = if on { RED } else { DIM };
    let lid = |sign: f32| -> Vec<Pos2> {
        (0..=16).map(|i| i as f32 / 16.0).map(|t| c + vec2(-10.0 + 20.0 * t, sign * 6.5 * (std::f32::consts::PI * t).sin())).collect()
    };
    p.add(Shape::line(lid(1.0), Stroke::new(2.0, color)));
    p.add(Shape::line(lid(-1.0), Stroke::new(2.0, color)));
    p.circle_filled(c, 3.4, color);
    if !on {
        p.line_segment([c - vec2(8.0, 8.0), c + vec2(8.0, 8.0)], Stroke::new(2.0, color));
    }
}

fn home(ui: &mut egui::Ui, s: &State) {
    let now = s.history.back().copied().unwrap_or_default();
    let active: Vec<&Feature> = s.features.iter().filter(|f| f.supported && f.enabled == Some(true)).collect();
    let w = ui.available_width();
    let side = if w > 1000.0 { 332.0 } else { (w - 2.0 * GAP) / 3.0 };
    let height = 388.0;
    let (r, _) = ui.allocate_exact_size(vec2(w, height), Sense::hover());
    let card = |x: f32, y: f32, w: f32, h: f32, title: &str| {
        let r = Rect::from_min_size(r.min + vec2(x, y), vec2(w, h));
        ui.painter().rect_filled(r, 3.0, CARD);
        let head = Rect::from_min_size(r.min, vec2(w, 32.0));
        ui.painter().rect_filled(head, CornerRadius { nw: 3, ne: 3, sw: 0, se: 0 }, Color32::BLACK);
        ui.painter().text(head.left_center() + vec2(16.0, 0.0), Align2::LEFT_CENTER, title, semibold(12.0), TEXT);
        Rect::from_min_max(head.left_bottom(), r.max)
    };
    let a = card(0.0, 0.0, side, height, "FUNCIONES ACTIVAS");
    if active.is_empty() {
        put(ui.painter(), a.min + vec2(16.0, 16.0), "Ninguna", 14.0, DIM, false);
    }
    for (k, f) in active.iter().take(8).enumerate() {
        let y = a.top() + 28.0 + 40.0 * k as f32;
        ui.painter().circle_filled(Pos2::new(a.left() + 21.0, y), 4.0, RED);
        ui.painter().text(Pos2::new(a.left() + 36.0, y), Align2::LEFT_CENTER, f.name, regular(14.0), TEXT);
    }
    let mid = w - 2.0 * (side + GAP);
    let m = card(side + GAP, 0.0, mid, height, "RENDIMIENTO");
    let items = [
        ("Utilización", now.usage, "%", 100.0, RED),
        ("Temperatura", now.temp, "°C", 110.0, RED),
        ("Consumo", now.power, "W", 150.0, RED),
        ("CPU", now.cpu, "%", 100.0, GREEN),
    ];
    for (k, (label, v, unit, max, color)) in items.into_iter().enumerate() {
        let c = Pos2::new(m.left() + m.width() * (k as f32 + 0.5) / 4.0, m.top() + 84.0);
        gauge(ui.painter(), c, (mid / 12.0).clamp(24.0, 46.0), v.unwrap_or(0.0) as f32 / max, color);
        let t = v.map_or("N/D".into(), |v| format!("{v:.0}{unit}"));
        ui.painter().text(c, Align2::CENTER_CENTER, t, regular(19.0), TEXT);
        ui.painter().text(c + vec2(0.0, 62.0), Align2::CENTER_CENTER, label, regular(13.0), DIM);
    }
    let usage: Vec<Option<f32>> = s.history.iter().map(|m| m.usage.map(|v| v as f32)).collect();
    let plot = Rect::from_min_max(Pos2::new(m.left() + 16.0, m.top() + 200.0), m.max - vec2(16.0, 16.0));
    put(ui.painter(), plot.left_top() - vec2(0.0, 24.0), "Uso de la GPU", 13.0, DIM, false);
    chart(ui.painter(), plot, 100.0, &usage, RED);
    let x = w - side;
    let c = card(x, 0.0, side, 186.0, "CONTROLADOR Y SOFTWARE");
    fact(ui, c.center(), "Versión instalada", &s.info.software, &format!("ADLX {}", s.info.adlx));
    let g = card(x, 202.0, side, 186.0, "TU GRÁFICA");
    let gb = format!("{:.0} GB {}", s.info.vram_mb as f32 / 1024.0, s.info.vram_type);
    fact(ui, g.center(), "GPU", &s.info.name, &gb);
    ui.add_space(GAP);
    let (r, _) = ui.allocate_exact_size(vec2(w, ui.available_height().clamp(140.0, 388.0)), Sense::hover());
    embers(&ui.painter_at(r), r);
}
/// Portada propia: rayos de brasa que salen de la esquina inferior derecha.
fn embers(p: &Painter, r: Rect) {
    p.rect_filled(r, 3.0, Color32::from_rgb(20, 8, 8));
    let origin = r.right_bottom() + vec2(r.width() * 0.12, r.height() * 0.15);
    let far = r.width() * 1.3;
    let mut m = egui::Mesh::default();
    for k in 0..46 {
        let t = k as f32 / 46.0;
        let a = std::f32::consts::PI * (1.0 + 0.02 + 0.30 * t);
        let wide = 0.002 + 0.007 * ((k * 37 % 11) as f32 / 11.0);
        let heat = (k * 53 % 17) as f32 / 17.0;
        let near = Color32::from_rgba_unmultiplied(255, (70.0 + 130.0 * heat) as u8, 40, (60.0 + 120.0 * heat) as u8);
        let n = m.vertices.len() as u32;
        m.colored_vertex(origin, near);
        for d in [-wide, wide] {
            m.colored_vertex(origin + far * vec2((a + d).cos(), (a + d).sin()), Color32::from_rgba_unmultiplied(120, 10, 20, 12));
        }
        m.add_triangle(n, n + 1, n + 2);
    }
    p.add(Shape::mesh(m));
    let c = r.left_center() + vec2(40.0, 0.0);
    p.text(c - vec2(0.0, 14.0), Align2::LEFT_CENTER, crate::APP, semibold(44.0), TEXT);
    p.text(c + vec2(2.0, 26.0), Align2::LEFT_CENTER, "Panel libre y ligero para tu gráfica", regular(16.0), Color32::from_gray(200));
}

fn system(ui: &mut egui::Ui, s: &State) {
    let mut dummy = State::default();
    pair(ui, &mut dummy, |ui, _, i| {
        heading(ui, if i == 0 { "Brasa" } else { "Hardware y controladores" });
        let cells: &[[(&str, String, String); 2]] = &if i == 0 {
            vec![[
                ("Versión de Brasa", env!("CARGO_PKG_VERSION").into(), "Experimental".into()),
                ("Controlador de AMD", s.info.software.clone(), format!("ADLX {}", s.info.adlx)),
            ]]
        } else {
            vec![
                [
                    ("GPU", s.info.name.clone(), String::new()),
                    ("VRAM", format!("{} MB", s.info.vram_mb), s.info.vram_type.clone()),
                ],
                [
                    ("CPU", s.info.cpu.clone(), String::new()),
                    ("RAM", format!("{:.0} GB", s.info.ram_mb as f32 / 1024.0), String::new()),
                ],
            ]
        };
        for row in cells {
            let r = block(ui, 140.0);
            ui.painter().rect_filled(r, 3.0, CELL);
            ui.painter().vline(r.center().x, r.y_range(), Stroke::new(2.0, Color32::from_gray(24)));
            for (k, (label, value, note)) in row.iter().enumerate() {
                let c = r.center() + vec2(r.width() / 4.0 * if k == 0 { -1.0 } else { 1.0 }, 0.0);
                fact(ui, c, label, value, note);
            }
            ui.add_space(GAP);
        }
        if i == 0 {
            let r = block(ui, 56.0);
            clipped(ui, r.min + vec2(16.0, 19.0), r.width() - 32.0, &format!("Driver: {}", s.info.driver), 14.0, DIM);
            ui.add_space(GAP);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, PointerButton, RawInput};
    use std::time::Duration;

    /// Pulsa con el raton el interruptor de una funcion, en una ventana simulada.
    fn click(ctx: &egui::Context, state: &Mutex<State>, name: &str) {
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(COLUMN, 200.0));
        let pos = Pos2::new(COLUMN - 32.0, 28.0);
        let button = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Default::default() };
        for events in [vec![], vec![Event::PointerMoved(pos)], vec![button(true)], vec![button(false)], vec![]] {
            let input = RawInput { screen_rect: Some(screen), events, ..Default::default() };
            draw(&ctx, input, |ui| blocks(ui, &mut crate::lock(state), "Gráficos", &[&[name]]));
        }
    }
    fn context() -> egui::Context {
        let ctx = egui::Context::default();
        let mut fonts = FontDefinitions::default();
        fonts.families.insert(FontFamily::Name("semibold".into()), fonts.families[&FontFamily::Proportional].clone());
        ctx.set_fonts(fonts);
        ctx
    }
    fn enabled(state: &Mutex<State>, name: &str) -> Option<bool> {
        crate::lock(state).features.iter().find(|f| f.name == name).and_then(|f| f.enabled)
    }

    #[test]
    fn log_is_a_readable_csv() {
        let home = std::env::temp_dir().join(format!("brasa-prueba-{}", std::process::id()));
        let (file, path) = start_log(&home).unwrap();
        crate::gpu::Metrics { fps: Some(144), ..Default::default() }.write_csv(&mut &*file).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_dir_all(&home).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!((lines.len(), lines[0]), (2, CSV_HEADER));
        assert!(lines[1].ends_with(";144.0"));
    }

    #[test]
    fn click_asks_for_one_change() {
        let f = Feature { group: "Gráficos".into(), name: "Boost", supported: true, enabled: Some(false), detail: String::new(), levels: vec![] };
        let state = Mutex::new(State { features: vec![f], ..Default::default() });
        click(&context(), &state, "Boost");
        assert_eq!(crate::lock(&state).requests, [("Gráficos".to_owned(), "Boost", Change::On(true))]);
        assert_eq!(enabled(&state, "Boost"), Some(true));
    }

    #[test]
    fn dragging_a_level_asks_once_on_release() {
        let level = Level { label: "Resolución mínima", unit: "%", value: 50, min: 50, max: 80, step: 1, options: vec![] };
        let f = Feature { group: "Gráficos".into(), name: "Boost", supported: true, enabled: Some(true), detail: String::new(), levels: vec![level] };
        let state = Mutex::new(State { features: vec![f], ..Default::default() });
        let ctx = context();
        let frame = |events| {
            let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(COLUMN, 200.0))), events, ..Default::default() };
            draw(&ctx, input, |ui| blocks(ui, &mut crate::lock(&state), "Gráficos", &[&["Boost"]]));
            crate::lock(&state).requests.len()
        };
        let at = |x| Pos2::new(x, 86.0);
        let button = |x, pressed| Event::PointerButton { pos: at(x), button: PointerButton::Primary, pressed, modifiers: Default::default() };
        frame(vec![]);
        frame(vec![Event::PointerMoved(at(520.0))]);
        frame(vec![button(520.0, true)]);
        for x in [560.0, 600.0, 700.0, COLUMN] {
            assert_eq!(frame(vec![Event::PointerMoved(at(x))]), 0);
        }
        assert_eq!(frame(vec![button(COLUMN, false)]), 1);
        let left = Event::Key { key: egui::Key::ArrowLeft, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() };
        frame(vec![left]);
        let asked: Vec<Change> = crate::lock(&state).requests.iter().map(|r| r.2).collect();
        assert_eq!(asked, [Change::Level(0, 80), Change::Level(0, 79)]);
        // Escribir el numero: clic en el campo, texto e Intro.
        frame(vec![Event::PointerMoved(at(450.0))]);
        frame(vec![button(450.0, true)]);
        frame(vec![button(450.0, false)]);
        frame(vec![]);
        frame(vec![Event::Text("63".into())]);
        let enter = Event::Key { key: egui::Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() };
        frame(vec![enter]);
        frame(vec![]);
        assert_eq!(crate::lock(&state).requests.last().unwrap().2, Change::Level(0, 63));
        assert_eq!(crate::lock(&state).requests.len(), 3);
    }

    /// La cache solo se borra con dos pulsaciones, y una lista envia lo elegido.
    #[test]
    fn cache_needs_two_clicks() {
        let f = Feature { group: "Gráficos".into(), name: SHADER_CACHE, supported: true, enabled: None, detail: String::new(), levels: vec![] };
        let state = Mutex::new(State { features: vec![f], ..Default::default() });
        let ctx = context();
        let press = || {
            let pos = Pos2::new(COLUMN / 2.0 + 60.0, 28.0);
            let button = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Default::default() };
            for events in [vec![Event::PointerMoved(pos)], vec![button(true)], vec![button(false)], vec![]] {
                let screen = Rect::from_min_size(Pos2::ZERO, vec2(COLUMN, 200.0));
                let input = RawInput { screen_rect: Some(screen), events, ..Default::default() };
                draw(&ctx, input, |ui| blocks(ui, &mut crate::lock(&state), "Gráficos", &[&[SHADER_CACHE]]));
            }
            crate::lock(&state).requests.len()
        };
        assert_eq!(press(), 0);
        assert_eq!(press(), 1);
        assert_eq!(crate::lock(&state).requests[0].2, Change::Run);
    }

    #[test]
    fn list_sends_the_picked_option() {
        let options = vec![(0, "Uno"), (1, "Dos"), (2, "Tres")];
        let level = Level { label: "Modo", unit: "", value: 0, min: 0, max: 0, step: 1, options };
        let name = "Sincronización vertical";
        let f = Feature { group: "Gráficos".into(), name, supported: true, enabled: None, detail: String::new(), levels: vec![level] };
        let state = Mutex::new(State { features: vec![f], ..Default::default() });
        let ctx = context();
        // Dibuja, pulsa donde este el texto y devuelve si lo encontro.
        let frame = |events| {
            let screen = Rect::from_min_size(Pos2::ZERO, vec2(COLUMN, 400.0));
            let input = RawInput { screen_rect: Some(screen), events, ..Default::default() };
            draw(&ctx, input, |ui| blocks(ui, &mut crate::lock(&state), "Gráficos", &[&[name]]))
        };
        let click = |text: &str| {
            frame(vec![]);
            let found = frame(vec![]).into_iter().find_map(|s| match s.shape {
                Shape::Text(t) if t.galley.text() == text => Some(t.visual_bounding_rect().center()),
                _ => None,
            });
            let pos = found.unwrap_or_else(|| panic!("no se ve «{text}»"));
            let button = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Default::default() };
            for events in [vec![Event::PointerMoved(pos)], vec![button(true)], vec![button(false)], vec![]] {
                frame(events);
            }
        };
        click("Uno");
        assert!(crate::lock(&state).requests.is_empty());
        click("Dos");
        assert_eq!(crate::lock(&state).requests.iter().map(|r| r.2).collect::<Vec<_>>(), [Change::Level(0, 1)]);
    }

    /// Con un programa de Windows haciendo de juego: aplica, respeta un cambio a mano y restaura.
    #[test]
    #[ignore]
    fn profile_follows_the_game() {
        let dir = std::env::temp_dir().join(format!("brasa-juego-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("juego de prueba.exe");
        std::fs::copy("C:\\Windows\\System32\\PING.EXE", &exe).unwrap();
        let play = || std::process::Command::new(&exe).args(["-n", "60", "127.0.0.1"]).stdout(std::process::Stdio::null()).spawn().unwrap();
        let before = profiles::values(&crate::gpu::Gpu::open().unwrap().features());
        let key = |f: &str, l: &str| (f.to_owned(), l.to_owned());
        let mut wanted = before.clone();
        wanted.insert(key("Enhanced Sync", ""), 1 - before[&key("Enhanced Sync", "")]);
        for (f, l, v) in [("Anti-Lag", "", 0), ("Chill", "", 1), ("Chill", "FPS mínimos", 90), ("Chill", "FPS máximos", 140), ("Antialiasing", "Modo", 2), ("Antialiasing", "Nivel", 8)] {
            wanted.insert(key(f, l), v);
        }
        let profile = profiles::Profile { path: exe.to_string_lossy().into(), values: wanted.clone() };
        let state = Arc::new(Mutex::new(State { dir: Some(dir.clone()), profiles: vec![profile], ..Default::default() }));
        let start = || {
            lock_quit(&state, false);
            let (shared, ctx) = (state.clone(), context());
            std::thread::spawn(move || crate::sample(&shared, &ctx))
        };
        let wait = || std::thread::sleep(Duration::from_millis(2500));
        let now = || profiles::values(&crate::lock(&state).features);
        let diff = |a: &profiles::Values, b: &profiles::Values| a.iter().filter(|(k, v)| b.get(*k) != Some(*v)).map(|(k, v)| format!("{k:?} {v}")).collect::<Vec<_>>();
        let mut seen = vec![];

        let worker = start();
        let mut game = play();
        wait();
        seen.push(("aplicado", diff(&wanted, &now())));
        seen.push(("copia en disco", if profiles::load_active(&dir).is_some() { vec![] } else { vec!["falta".into()] }));
        game.kill().unwrap();
        game.wait().unwrap();
        wait();
        seen.push(("restaurado al cerrar", diff(&before, &now())));

        // Salir de Brasa con el juego abierto tambien restaura.
        let mut game = play();
        wait();
        seen.push(("aplicado otra vez", diff(&wanted, &now())));
        lock_quit(&state, true);
        let clock = std::time::Instant::now();
        worker.join().unwrap();
        println!("salir con el juego abierto: {:?}", clock.elapsed());
        let after = profiles::values(&crate::gpu::Gpu::open().unwrap().features());
        seen.push(("restaurado al salir", diff(&before, &after)));

        // Cierre a la fuerza: queda la copia, el juego ya no esta y Brasa arranca de nuevo.
        {
            let gpu = crate::gpu::Gpu::open().unwrap();
            let p = crate::lock(&state).profiles[0].clone();
            let (active, _) = profiles::apply(&gpu, &p, before.clone());
            profiles::save_active(&dir, Some(&active)).unwrap();
        }
        game.kill().unwrap();
        game.wait().unwrap();
        let worker = start();
        wait();
        seen.push(("restaurado tras un corte", diff(&before, &now())));
        lock_quit(&state, true);
        worker.join().unwrap();
        let left = profiles::load_active(&dir).is_some();
        std::fs::remove_dir_all(&dir).unwrap();
        println!("{seen:#?}\naviso: {:?}", crate::lock(&state).notice);
        assert!(!left && seen.iter().all(|s| s.1.is_empty()));
    }
    /// Editar un perfil no toca el driver, y encender Chill apaga Anti-Lag.
    #[test]
    fn editing_a_profile_leaves_the_driver_alone() {
        let f = |name, on| Feature { group: "Gráficos".into(), name, supported: true, enabled: Some(on), detail: String::new(), levels: vec![] };
        let features = vec![f("Anti-Lag", true), f("Chill", false)];
        let profile = profiles::Profile { path: "C:\\juego.exe".into(), values: profiles::values(&features) };
        let mut state = State { features, profiles: vec![profile], ..Default::default() };
        let ctx = context();
        let mut frame = |events| {
            let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1400.0, 1200.0))), events, ..Default::default() };
            draw(&ctx, input, |ui| assert!(profile_page(ui, &mut state, "C:\\juego.exe").is_none()))
        };
        frame(vec![]);
        // El boton del interruptor de Chill es el circulo a la altura de su nombre.
        let shapes: Vec<Shape> = frame(vec![]).into_iter().map(|s| s.shape).collect();
        let row = shapes.iter().find_map(|s| match s {
            Shape::Text(t) if t.galley.text() == "Chill" => Some(t.visual_bounding_rect().center().y),
            _ => None,
        });
        let row = row.expect("no se ve Chill");
        let knob = shapes.iter().find_map(|s| match s {
            Shape::Circle(c) if c.radius == 8.0 && c.fill == Color32::WHITE && (c.center.y - row).abs() < 28.0 => Some(c.center),
            _ => None,
        });
        let pos = knob.expect("no se ve el interruptor");
        let button = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Default::default() };
        for events in [vec![Event::PointerMoved(pos)], vec![button(true)], vec![button(false)]] {
            frame(events);
        }
        assert!(state.requests.is_empty() && state.save_profiles);
        assert_eq!(state.features[1].enabled, Some(false));
        assert_eq!(state.profiles[0].values.values().copied().collect::<Vec<_>>(), [0, 1]);
    }

    /// Arrastrar un punto o pulsar una vez no cambia nada; la segunda pulsacion lo pide todo junto.
    #[test]
    fn tuning_needs_two_clicks() {
        let now = Tune { curve: vec![(30, 30), (50, 44), (65, 100)], zero_rpm: Some(true), power: Some(0) };
        let t = Tuning { now: now.clone(), temps: (25, 100), speeds: (30, 100), powers: (-6, 20), factory: true };
        let mut state = State { tuning: Some(t.clone()), ..Default::default() };
        let ctx = context();
        let frame = |events, state: &mut State| {
            let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1400.0, 1400.0))), events, ..Default::default() };
            draw(&ctx, input, |ui| tuning(ui, state))
        };
        let press = |pos, pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Default::default() };
        frame(vec![], &mut state);
        let shapes = frame(vec![], &mut state);
        let points: Vec<Pos2> = shapes.iter().filter_map(|s| match &s.shape { Shape::Circle(c) if c.radius == 6.0 => Some(c.center), _ => None }).collect();
        assert_eq!(points.len(), 3);
        // El punto central se lleva muy a la derecha y abajo: se para junto a sus vecinos.
        let far = points[1] + vec2(900.0, 900.0);
        for e in [Event::PointerMoved(points[1]), press(points[1], true), Event::PointerMoved(points[1] + vec2(20.0, 5.0)), Event::PointerMoved(far), press(far, false)] {
            frame(vec![e], &mut state);
        }
        let draft = state.draft.clone().expect("no hay cambios");
        assert_eq!(draft.curve, [(30, 30), (60, 30), (65, 100)]);
        assert!(t.check(&draft).is_ok() && state.tune.is_none());
        let click = |text: &str, state: &mut State| {
            let shapes = frame(vec![], state);
            let pos = shapes.into_iter().find_map(|s| match s.shape { Shape::Text(t) if t.galley.text() == text => Some(t.visual_bounding_rect().center()), _ => None });
            let pos = pos.unwrap_or_else(|| panic!("no se ve «{text}»"));
            for e in [Event::PointerMoved(pos), press(pos, true), press(pos, false)] {
                frame(vec![e], state);
            }
        };
        click("Aplicar", &mut state);
        assert!(state.tune.is_none());
        click("Pulsa otra vez", &mut state);
        assert_eq!(state.tune.take(), Some(TuneRequest::Apply(draft.clone())));
        state.draft = Some(draft);
        click("Descartar", &mut state);
        assert!(state.draft.is_none() && state.tune.is_none());
    }

    /// Dibuja un fotograma. Las texturas no se usan y egui exige descartarlas a proposito.
    fn draw(ctx: &egui::Context, input: RawInput, f: impl FnMut(&mut egui::Ui)) -> Vec<egui::epaint::ClippedShape> {
        let mut out = ctx.run_ui(input, f);
        out.textures_delta.clear();
        out.shapes
    }
    /// El camino completo de los botones: aplicar, seguir puesto tras salir de Brasa y volver a fabrica.
    #[test]
    #[ignore]
    fn tuning_follows_the_buttons() {
        let before = crate::gpu::Gpu::open().unwrap().read_tuning().unwrap();
        assert!(before.factory, "hay ajustes propios: no se tocan");
        let state = Arc::new(Mutex::new(State::default()));
        let (shared, ctx) = (state.clone(), context());
        let worker = std::thread::spawn(move || crate::sample(&shared, &ctx));
        let send = |r| {
            crate::lock(&state).tune = Some(r);
            std::thread::sleep(Duration::from_millis(1500));
            let mut s = crate::lock(&state);
            println!("{:?} {:?}", s.notice, s.tuning.as_ref().map(|t| (&t.now, t.factory)));
            (s.notice.take(), s.tuning.clone().unwrap())
        };
        let mut want = Tune { power: Some(2), ..before.now.clone() };
        want.curve[1].1 += 2;
        space_curve(&mut want.curve, before.temps.0);
        let (_, applied) = send(TuneRequest::Apply(want.clone()));
        lock_quit(&state, true);
        worker.join().unwrap();
        lock_quit(&state, false);
        let kept = crate::gpu::Gpu::open().unwrap().read_tuning().unwrap();
        let (shared, ctx) = (state.clone(), context());
        let worker = std::thread::spawn(move || crate::sample(&shared, &ctx));
        let (_, reset) = send(TuneRequest::Reset);
        lock_quit(&state, true);
        worker.join().unwrap();
        assert_eq!(reset, before);
        assert!(applied.now == want && kept.now == want);
    }
    fn lock_quit(state: &Mutex<State>, quit: bool) {
        crate::lock(state).quit = quit;
    }

    /// Cambia Enhanced Sync de verdad y lo deja como estaba.
    #[test]
    #[ignore]
    fn click_reaches_the_driver() {
        const NAME: &str = "Enhanced Sync";
        let state = Arc::new(Mutex::new(State::default()));
        let (shared, ctx) = (state.clone(), context());
        // El driver solo admite una conexion por proceso: se abre, se lee y se cierra antes del hilo.
        crate::lock(&state).features = crate::gpu::Gpu::open().unwrap().features();
        let before = enabled(&state, NAME);
        let other = ctx.clone();
        std::thread::spawn(move || crate::sample(&shared, &other));
        let press = || {
            click(&ctx, &state, NAME);
            // Sin lo que anticipa la interfaz, lo que aparezca viene del driver.
            crate::lock(&state).features.clear();
            std::thread::sleep(Duration::from_secs(1));
            let read = enabled(&state, NAME);
            if read.is_none() {
                crate::lock(&state).requests.push(("Gráficos".into(), NAME, Change::On(before.unwrap())));
                std::thread::sleep(Duration::from_secs(1));
            }
            read
        };
        let changed = press();
        let restored = changed.and_then(|_| press());
        assert_eq!(changed, before.map(|on| !on));
        assert_eq!(restored, before);
        assert_eq!(crate::lock(&state).notice, None);
    }
}
