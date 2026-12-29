use crate::{
    State,
    gpu::{Feature, Metrics},
    window,
};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Painter, Pos2, Rect, Sense, Shape,
    Stroke, Vec2, vec2,
};
use std::sync::{Arc, Mutex, atomic::Ordering};

const BODY: Color32 = Color32::from_rgb(27, 23, 23);
const BAR: Color32 = Color32::from_rgb(40, 40, 40);
const SUBBAR: Color32 = Color32::from_rgb(32, 32, 32);
const CELL: Color32 = Color32::from_rgb(42, 42, 42);
const CARD: Color32 = Color32::from_rgb(33, 33, 33);
const TEXT: Color32 = Color32::from_rgb(240, 240, 240);
const DIM: Color32 = Color32::from_rgb(150, 150, 150);
const RED: Color32 = Color32::from_rgb(222, 0, 48);
const GREEN: Color32 = Color32::from_rgb(92, 190, 50);
const BLUE: Color32 = Color32::from_rgb(58, 140, 230);
const GAP: f32 = 16.0;

#[derive(PartialEq, Clone, Copy)]
enum Page {
    Home,
    Graphics,
    Metrics,
    Tuning,
    Display,
    System,
}
use Page::*;
const TABS: [(Page, &str); 5] =
    [(Home, "Inicio"), (Graphics, "Gráficos"), (Metrics, "Rendimiento"), (Display, "Pantalla"), (System, "Sistema")];

pub struct Ui {
    state: Arc<Mutex<State>>,
    page: Page,
    tray: Option<tray_icon::TrayIcon>,
    logo: egui::TextureHandle,
}

impl Ui {
    pub fn new(ctx: &egui::Context, state: Arc<Mutex<State>>) -> Self {
        ctx.set_theme(egui::Theme::Dark);
        ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(egui::SystemTheme::Dark));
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
            Some("--graficos") => Graphics,
            Some("--rendimiento") => Metrics,
            Some("--ajuste") => Tuning,
            Some("--pantalla") => Display,
            Some("--sistema") => System,
            _ => Home,
        };
        Self { state, page, tray: window::tray(ctx.clone()), logo }
    }

    fn navigation(&mut self, ui: &mut egui::Ui) {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::hover());
        let p = ui.painter().clone();
        p.rect_filled(r, 0.0, BAR);
        let tile = Rect::from_min_size(r.min, Vec2::splat(56.0));
        p.rect_filled(tile, 0.0, Color32::from_rgb(58, 22, 14));
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        p.image(self.logo.id(), tile.shrink(10.0), uv, Color32::WHITE);
        let mut x = tile.right() + 12.0;
        for (page, label) in TABS {
            let active = self.page == page || (page == Metrics && self.page == Tuning);
            if tab(ui, &mut x, r, label, 19.0, active) {
                self.page = page;
            }
        }
        if matches!(self.page, Metrics | Tuning) {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::hover());
            ui.painter().rect_filled(r, 0.0, SUBBAR);
            let mut x = r.left();
            for (page, label) in [(Metrics, "Métricas"), (Tuning, "Ajuste")] {
                if tab(ui, &mut x, r, label, 17.0, self.page == page) {
                    self.page = page;
                }
            }
        }
    }
}

impl eframe::App for Ui {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if window::QUIT.load(Ordering::Relaxed) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if ctx.input(|i| i.viewport().close_requested()) && self.tray.is_some() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            window::hide();
        }
        ui.painter().rect_filled(ui.max_rect(), 0.0, BODY);
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        self.navigation(ui);
        let state = self.state.clone();
        let mut s = state.lock().unwrap();
        s.want_features = self.page != Metrics;
        egui::Frame::new().inner_margin(GAP).show(ui, |ui| {
            if let Some(e) = &s.error {
                let r = block(ui, 90.0);
                put(ui.painter(), r.min + vec2(16.0, 16.0), "No se puede leer la gráfica", 18.0, TEXT, true);
                put(ui.painter(), r.min + vec2(16.0, 48.0), e, 14.0, DIM, false);
                return;
            }
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                if let Some(n) = &s.notice {
                    let r = block(ui, 44.0);
                    ui.painter().rect_filled(Rect::from_min_size(r.min, vec2(4.0, r.height())), 0.0, RED);
                    ui.painter().text(r.left_center() + vec2(18.0, 0.0), Align2::LEFT_CENTER, n, regular(14.0), TEXT);
                    ui.add_space(GAP);
                }
                match self.page {
                    Home => home(ui, &s),
                    Metrics => metrics(ui, &s),
                    System => system(ui, &s),
                    Graphics => rows(ui, &mut s, |f| f.group == "Gráficos" || f.group == "Vídeo"),
                    Tuning => rows(ui, &mut s, |f| f.group == "Ajuste de GPU"),
                    Display => rows(ui, &mut s, |f| f.group.starts_with("Pantalla")),
                }
            });
        });
    }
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
    ui.painter().rect_filled(r, 4.0, CARD);
    r
}

fn tab(ui: &mut egui::Ui, x: &mut f32, bar: Rect, label: &str, size: f32, active: bool) -> bool {
    let font = if active { semibold(size) } else { regular(size) };
    let w = ui.painter().layout_no_wrap(label.into(), font.clone(), TEXT).size().x;
    let r = Rect::from_min_size(Pos2::new(*x, bar.top()), vec2(w + 32.0, bar.height()));
    *x = r.right();
    let resp = ui.interact(r, ui.scope_id().with(("tab", label)), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, active, label));
    if resp.hovered() || resp.has_focus() {
        ui.painter().rect_filled(r, 0.0, Color32::from_gray(54));
    }
    ui.painter().text(r.center(), Align2::CENTER_CENTER, label, font, if active || resp.hovered() { TEXT } else { DIM });
    if active {
        let line = Rect::from_min_max(Pos2::new(r.left() + 16.0, r.bottom() - 4.0), Pos2::new(r.right() - 16.0, r.bottom()));
        ui.painter().rect_filled(line, 0.0, RED);
    }
    resp.clicked()
}

/// Reparte el ancho en columnas iguales.
fn columns(ui: &mut egui::Ui, min: f32, max: usize, mut add: impl FnMut(&mut egui::Ui, usize, usize)) {
    let n = ((ui.available_width() / min) as usize).clamp(1, max);
    let w = (ui.available_width() - GAP * (n - 1) as f32) / n as f32;
    ui.horizontal_top(|ui| {
        for i in 0..n {
            if i > 0 {
                ui.add_space(GAP);
            }
            ui.vertical(|ui| {
                ui.set_width(w);
                add(ui, i, n);
            });
        }
    });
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

fn metrics(ui: &mut egui::Ui, s: &State) {
    let vram = s.info.vram_mb.max(1) as f32;
    let groups: [(&str, &str, Color32, Vec<Metric>); 5] = [
        (
            "GPU",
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
        ("FPS", "", RED, vec![metric("Tasa de cuadros", "FPS", 165.0, |m| m.fps.map(f64::from))]),
        (
            "Memoria de la GPU",
            &s.info.vram_type,
            BLUE,
            vec![
                metric("Utilización", "MB", vram, |m| m.vram_used.map(f64::from)),
                metric("Velocidad del reloj", "MHz", 2000.0, |m| m.vram_clock.map(f64::from)),
            ],
        ),
        ("CPU", "", GREEN, vec![metric("Utilización", "%", 100.0, |m| m.cpu)]),
        ("Memoria del sistema", "", GREEN, vec![metric("Utilización", "MB", 16384.0, |m| m.ram_mb.map(f64::from))]),
    ];
    columns(ui, 420.0, 2, |ui, i, n| {
        for (g, (title, sub, color, list)) in groups.iter().enumerate() {
            if n == 2 && (g > 0) as usize != i {
                continue;
            }
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::hover());
            ui.painter().rect_filled(r, CornerRadius { nw: 4, ne: 4, sw: 0, se: 0 }, CELL);
            let t = ui.painter().text(r.left_center() + vec2(16.0, 0.0), Align2::LEFT_CENTER, title, semibold(14.0), TEXT);
            ui.painter().text(Pos2::new(t.right() + 16.0, r.center().y), Align2::LEFT_CENTER, sub, semibold(14.0), DIM);
            for m in list {
                ui.add_space(2.0);
                metric_row(ui, s, m, *color);
            }
            ui.add_space(GAP);
        }
    });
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
    p.add(Shape::line(arc(1.0), Stroke::new(4.0, Color32::from_gray(66))));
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
        "FreeSync" => "Refresco variable del monitor",
        "Superresolución virtual (VSR)" => "Dibuja por encima de la resolución nativa",
        "Smart Access Memory" => "La CPU accede a toda la memoria de vídeo",
        "Curva de ventilador" => "Velocidad según la temperatura",
        "Límite de potencia" => "Margen de consumo sobre el valor de fábrica",
        _ => "",
    }
}

fn rows(ui: &mut egui::Ui, s: &mut State, keep: impl Fn(&Feature) -> bool) {
    let list: Vec<Feature> = s.features.iter().filter(|f| keep(f)).cloned().collect();
    let mut start = 0;
    while start < list.len() {
        let end = start + list[start..].iter().take_while(|f| f.group == list[start].group).count();
        let group = &list[start..end];
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
        put(ui.painter(), r.min + vec2(0.0, 4.0), &group[0].group, 17.0, Color32::from_gray(180), true);
        columns(ui, 520.0, 2, |ui, i, n| {
            for f in group.iter().skip(i).step_by(n) {
                if let Some(on) = feature_row(ui, f) {
                    s.requests.push((f.name, on));
                }
                ui.add_space(GAP);
            }
        });
        start = end;
    }
}

fn feature_row(ui: &mut egui::Ui, f: &Feature) -> Option<bool> {
    let r = block(ui, 56.0);
    let left = Rect::from_min_size(r.min, vec2(r.width() / 2.0, r.height()));
    ui.painter().rect_filled(left, CornerRadius { nw: 4, sw: 4, ne: 0, se: 0 }, CELL);
    let title = if f.supported { TEXT } else { DIM };
    let about = describe(f.name);
    let y = if about.is_empty() { 19.0 } else { 9.0 };
    clipped(ui, left.min + vec2(16.0, y), left.width() - 28.0, f.name, 14.0, title);
    clipped(ui, left.min + vec2(16.0, 32.0), left.width() - 28.0, about, 11.5, DIM);
    let status = if f.detail.is_empty() {
        f.status().to_string()
    } else if f.enabled.is_some() {
        format!("{} · {}", f.status(), f.detail)
    } else {
        f.detail.clone()
    };
    let room = r.width() / 2.0 - if f.enabled.is_some() { 80.0 } else { 28.0 };
    clipped(ui, Pos2::new(left.right() + 16.0, r.top() + 18.0), room, &status, 14.0, DIM);
    let on = f.enabled.filter(|_| f.supported)?;
    let sw = Rect::from_center_size(Pos2::new(r.right() - 32.0, r.center().y), vec2(32.0, 14.0));
    let mut clicked = false;
    if f.writable() {
        let resp = ui.interact(sw.expand(8.0), ui.scope_id().with(("switch", f.name)), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, on, f.name));
        clicked = resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
    }
    // Los que aun no se pueden cambiar desde aqui se ven atenuados.
    let fade = if f.writable() { 1.0 } else { 0.4 };
    ui.painter().rect_filled(sw.shrink2(vec2(0.0, 1.0)), 6.0, if on { RED } else { Color32::from_gray(118) }.gamma_multiply(fade));
    let knob = Pos2::new(if on { sw.right() - 7.0 } else { sw.left() + 7.0 }, sw.center().y);
    ui.painter().circle_filled(knob, 8.0, Color32::WHITE.gamma_multiply(fade.max(0.55)));
    clicked.then_some(!on)
}

fn titled(ui: &mut egui::Ui, title: &str, h: f32) -> Rect {
    let r = block(ui, h);
    let head = Rect::from_min_size(r.min, vec2(r.width(), 32.0));
    ui.painter().rect_filled(head, CornerRadius { nw: 4, ne: 4, sw: 0, se: 0 }, Color32::BLACK);
    ui.painter().text(head.left_center() + vec2(16.0, 0.0), Align2::LEFT_CENTER, title, semibold(12.0), TEXT);
    Rect::from_min_max(head.left_bottom(), r.max)
}
fn fact(ui: &egui::Ui, center: Pos2, label: &str, value: &str, note: &str) {
    let p = ui.painter();
    p.text(center - vec2(0.0, 22.0), Align2::CENTER_CENTER, label, regular(13.0), DIM);
    p.text(center, Align2::CENTER_CENTER, value, regular(17.0), TEXT);
    p.text(center + vec2(0.0, 21.0), Align2::CENTER_CENTER, note, regular(12.0), DIM);
}

fn home(ui: &mut egui::Ui, s: &State) {
    let now = s.history.back().copied().unwrap_or_default();
    let active: Vec<&Feature> = s.features.iter().filter(|f| f.supported && f.enabled == Some(true)).collect();
    columns(ui, 320.0, 3, |ui, i, n| {
        if i == 0 {
            let r = titled(ui, "TU GRÁFICA", 180.0);
            let gb = format!("{:.0} GB {}", s.info.vram_mb as f32 / 1024.0, s.info.vram_type);
            fact(ui, r.center(), "GPU", &s.info.name, &gb);
            ui.add_space(GAP);
        }
        if i == 1 % n {
            let r = titled(ui, "ESTADO", 180.0);
            let items = [
                ("Uso", now.usage, "%", 100.0),
                ("Temperatura", now.temp, "°C", 110.0),
                ("Consumo", now.power, "W", 150.0),
            ];
            for (k, (label, v, unit, max)) in items.into_iter().enumerate() {
                let c = Pos2::new(r.left() + r.width() * (k as f32 + 0.5) / 3.0, r.center().y - 10.0);
                gauge(ui.painter(), c, 32.0, v.unwrap_or(0.0) as f32 / max, RED);
                let t = v.map_or("N/D".into(), |v| format!("{v:.0}{unit}"));
                ui.painter().text(c, Align2::CENTER_CENTER, t, regular(16.0), TEXT);
                ui.painter().text(c + vec2(0.0, 48.0), Align2::CENTER_CENTER, label, regular(12.5), DIM);
            }
            ui.add_space(GAP);
        }
        if i == 2 % n {
            let r = titled(ui, "CONTROLADOR", 180.0);
            fact(ui, r.center(), "Versión instalada", &s.info.software, &format!("ADLX {}", s.info.adlx));
            ui.add_space(GAP);
        }
    });
    let r = titled(ui, "FUNCIONES ACTIVAS", 56.0 + 28.0 * active.len().max(1) as f32);
    if active.is_empty() {
        put(ui.painter(), r.min + vec2(16.0, 12.0), "Ninguna", 14.0, DIM, false);
    }
    for (k, f) in active.iter().enumerate() {
        let y = r.top() + 24.0 + 28.0 * k as f32;
        ui.painter().circle_filled(Pos2::new(r.left() + 21.0, y), 4.0, RED);
        ui.painter().text(Pos2::new(r.left() + 36.0, y), Align2::LEFT_CENTER, f.name, regular(14.0), TEXT);
        ui.painter().text(Pos2::new(r.left() + 270.0, y), Align2::LEFT_CENTER, &f.group, regular(12.5), DIM);
    }
}

fn system(ui: &mut egui::Ui, s: &State) {
    columns(ui, 420.0, 2, |ui, i, n| {
        if i == 0 {
            let r = titled(ui, "GRÁFICA", 172.0);
            fact(ui, r.center() - vec2(r.width() / 4.0, 0.0), "GPU", &s.info.name, "");
            fact(ui, r.center() + vec2(r.width() / 4.0, 0.0), "VRAM", &format!("{} MB", s.info.vram_mb), &s.info.vram_type);
            ui.add_space(GAP);
        }
        if i == 1 % n {
            let r = titled(ui, "SOFTWARE", 172.0);
            fact(ui, r.center() - vec2(r.width() / 4.0, 0.0), "Controlador de AMD", &s.info.software, "");
            fact(ui, r.center() + vec2(r.width() / 4.0, 0.0), crate::APP, env!("CARGO_PKG_VERSION"), "Experimental");
            ui.add_space(GAP);
        }
    });
    let r = block(ui, 48.0);
    clipped(ui, r.min + vec2(16.0, 15.0), r.width() - 32.0, &format!("Driver: {}", s.info.driver), 13.0, DIM);
}
