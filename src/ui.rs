use crate::{State, gpu::Metrics, window};
use eframe::egui::{self, Align, Align2, Color32, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use std::sync::{Arc, Mutex, atomic::Ordering};

const BG: Color32 = Color32::from_rgb(20, 21, 24);
const SIDE: Color32 = Color32::from_rgb(26, 27, 31);
const CARD: Color32 = Color32::from_rgb(32, 34, 39);
const DIM: Color32 = Color32::from_rgb(154, 158, 168);
const TEXT: Color32 = Color32::from_rgb(232, 233, 237);
const EMBER: Color32 = Color32::from_rgb(240, 106, 46);
const GREEN: Color32 = Color32::from_rgb(104, 196, 132);

#[derive(PartialEq, Clone, Copy)]
enum Page {
    Monitor,
    Features,
}

pub struct Ui {
    state: Arc<Mutex<State>>,
    page: Page,
    tray: Option<tray_icon::TrayIcon>,
}

impl Ui {
    pub fn new(ctx: &egui::Context, state: Arc<Mutex<State>>) -> Self {
        ctx.set_theme(egui::Theme::Dark);
        let mut v = egui::Visuals::dark();
        v.panel_fill = BG;
        v.override_text_color = Some(TEXT);
        v.selection.bg_fill = EMBER;
        ctx.set_visuals(v);
        let page = if std::env::args().any(|a| a == "--funciones") { Page::Features } else { Page::Monitor };
        Self { state, page, tray: window::tray(ctx.clone()) }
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
        let state = self.state.clone();
        let mut s = state.lock().unwrap();
        s.want_features = self.page == Page::Features;
        egui::Panel::left("nav")
            .exact_size(190.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(SIDE).inner_margin(14.0))
            .show(ui, |ui| {
                ui.label(RichText::new(crate::APP).size(22.0).strong().color(EMBER));
                ui.add_space(16.0);
                for (p, label) in [(Page::Monitor, "Rendimiento"), (Page::Features, "Funciones")] {
                    let b = egui::Button::selectable(self.page == p, RichText::new(label).size(15.0));
                    if ui.add_sized([162.0, 34.0], b).clicked() {
                        self.page = p;
                    }
                }
                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                    ui.label(RichText::new("Experimental: solo lectura").size(11.5).color(DIM));
                    if !s.info.software.is_empty() {
                        ui.label(RichText::new(format!("Driver {}", s.info.software)).size(11.5).color(DIM));
                    }
                });
            });
        egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(20.0)).show(ui, |ui| {
            if let Some(e) = &s.error {
                ui.heading("No se puede leer la gráfica");
                ui.label(RichText::new(e).color(DIM));
                return;
            }
            ui.label(RichText::new(if s.info.name.is_empty() { "Conectando…" } else { &s.info.name }).size(20.0).strong());
            if s.info.vram_mb > 0 {
                let gb = s.info.vram_mb as f32 / 1024.0;
                ui.label(RichText::new(format!("{gb:.0} GB {}", s.info.vram_type)).color(DIM));
            }
            ui.add_space(12.0);
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| match self.page {
                Page::Monitor => monitor(ui, &s),
                Page::Features => features(ui, &s),
            });
        });
    }
}

fn monitor(ui: &mut egui::Ui, s: &State) {
    let vram = s.info.vram_mb.max(1) as f32;
    type Read = fn(&Metrics) -> Option<f64>;
    // Nombre, unidad, maximo de la escala (se amplia si hace falta) y lectura.
    let cards: [(&str, &str, f32, Read); 12] = [
        ("Uso de GPU", "%", 100.0, |m| m.usage),
        ("Temperatura", "°C", 100.0, |m| m.temp),
        ("Punto caliente", "°C", 110.0, |m| m.hotspot),
        ("Consumo", "W", 150.0, |m| m.power),
        ("Frecuencia", "MHz", 2900.0, |m| m.clock.map(f64::from)),
        ("Memoria usada", "MB", vram, |m| m.vram_used.map(f64::from)),
        ("Frecuencia de memoria", "MHz", 2000.0, |m| m.vram_clock.map(f64::from)),
        ("Ventilador", "RPM", 3500.0, |m| m.fan.map(f64::from)),
        ("Voltaje", "mV", 1200.0, |m| m.voltage.map(f64::from)),
        ("Uso de CPU", "%", 100.0, |m| m.cpu),
        ("RAM usada", "MB", 16384.0, |m| m.ram_mb.map(f64::from)),
        ("FPS", "", 165.0, |m| m.fps.map(f64::from)),
    ];
    let gap = 12.0;
    let cols = ((ui.available_width() + gap) / 232.0).floor().max(1.0) as usize;
    let w = (ui.available_width() - gap * (cols - 1) as f32) / cols as f32;
    ui.spacing_mut().item_spacing = Vec2::splat(gap);
    for row in cards.chunks(cols) {
        ui.horizontal(|ui| {
            for (name, unit, max, read) in row {
                let values: Vec<Option<f32>> = s.history.iter().map(|m| read(m).map(|v| v as f32)).collect();
                card(ui, Vec2::new(w, 122.0), name, unit, *max, &values);
            }
        });
    }
}

fn card(ui: &mut egui::Ui, size: Vec2, name: &str, unit: &str, max: f32, values: &[Option<f32>]) {
    let (r, _) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter_at(r);
    p.rect_filled(r, 10.0, CARD);
    p.text(r.min + Vec2::new(14.0, 12.0), Align2::LEFT_TOP, name, FontId::proportional(13.0), DIM);
    let Some(now) = values.last().copied().flatten() else {
        p.text(r.min + Vec2::new(14.0, 32.0), Align2::LEFT_TOP, "Sin datos", FontId::proportional(18.0), DIM);
        return;
    };
    let t = p.text(r.min + Vec2::new(14.0, 28.0), Align2::LEFT_TOP, format!("{now:.0}"), FontId::proportional(28.0), TEXT);
    p.text(t.right_bottom() + Vec2::new(5.0, -4.0), Align2::LEFT_BOTTOM, unit, FontId::proportional(13.0), DIM);
    let plot = Rect::from_min_max(Pos2::new(r.left() + 14.0, r.top() + 70.0), r.max - Vec2::splat(14.0));
    let top = values.iter().flatten().fold(max, |a, &b| a.max(b));
    let step = plot.width() / (crate::HISTORY - 1) as f32;
    let first = plot.right() - step * (values.len() - 1) as f32;
    p.hline(plot.x_range(), plot.bottom(), Stroke::new(1.0, Color32::from_gray(58)));
    // Los huecos sin dato cortan la linea en vez de dibujarse como cero.
    let at = |i: usize, v: f32| Pos2::new(first + step * i as f32, plot.bottom() - plot.height() * (v.max(0.0) / top));
    for (i, pair) in values.windows(2).enumerate() {
        if let [Some(a), Some(b)] = pair {
            p.line_segment([at(i, *a), at(i + 1, *b)], Stroke::new(1.8, EMBER));
        }
    }
}

fn features(ui: &mut egui::Ui, s: &State) {
    ui.spacing_mut().item_spacing.y = 4.0;
    let mut group = "";
    for f in &s.features {
        if f.group != group {
            ui.add_space(if group.is_empty() { 0.0 } else { 14.0 });
            ui.label(RichText::new(&f.group).size(15.0).strong());
            group = &f.group;
        }
        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::hover());
        let p = ui.painter_at(r);
        p.rect_filled(r, 6.0, CARD);
        let y = r.center().y;
        let font = FontId::proportional(14.0);
        let (name, status) = match (f.supported, f.enabled) {
            (false, _) => (DIM, DIM),
            (_, Some(true)) => (TEXT, GREEN),
            _ => (TEXT, DIM),
        };
        p.text(Pos2::new(r.left() + 12.0, y), Align2::LEFT_CENTER, f.name, font.clone(), name);
        p.text(Pos2::new(r.left() + 235.0, y), Align2::LEFT_CENTER, &f.detail, FontId::proportional(12.5), DIM);
        p.text(Pos2::new(r.right() - 12.0, y), Align2::RIGHT_CENTER, f.status(), font, status);
    }
}
