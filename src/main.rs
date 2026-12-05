#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod astro;

use astro::*;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Vec2};

fn col(h: u32) -> Color32 {
    Color32::from_rgb((h >> 16) as u8, (h >> 8) as u8, h as u8)
}
fn col_a(h: u32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied((h >> 16) as u8, (h >> 8) as u8, h as u8, a)
}

const COMET_COL: u32 = 0x8ee6b0;
const INTERSTELLAR_COL: u32 = 0xff8fb5;
const PROBE_COL: u32 = 0xffb347;
const SKY: Color32 = Color32::from_rgb(11, 16, 32);

const SPEEDS: [(&str, f64); 8] = [
    ("1 hodina / s", 1.0 / 24.0),
    ("6 hodin / s", 0.25),
    ("1 den / s", 1.0),
    ("1 týden / s", 7.0),
    ("1 měsíc / s", 30.0),
    ("1 čtvrtletí / s", 91.3),
    ("1 rok / s", 365.25),
    ("10 let / s", 3652.5),
];

#[derive(Clone, Copy, PartialEq)]
enum Scale {
    Inner,
    Sqrt,
    Lin,
    Log,
}

impl Scale {
    fn label(self) -> &'static str {
        match self {
            Scale::Inner => "Vnitřní planety (do Marsu)",
            Scale::Sqrt => "Celá soustava (zhuštěně)",
            Scale::Lin => "Celá soustava (lineárně)",
            Scale::Log => "Až k sondám (logaritmicky, 250 AU)",
        }
    }
    fn radial(self, r: f64) -> f64 {
        match self {
            Scale::Inner => r / 1.8,
            Scale::Sqrt => (r / 32.0).sqrt() * 0.97,
            Scale::Lin => r / 32.0,
            Scale::Log => (1.0_f64 + r / 0.5).ln() / (1.0_f64 + 250.0 / 0.5).ln(),
        }
    }
    fn rings(self) -> &'static [f64] {
        match self {
            Scale::Inner => &[0.5, 1.0, 1.5],
            Scale::Sqrt => &[1.0, 5.0, 10.0, 20.0, 30.0],
            Scale::Lin => &[5.0, 10.0, 20.0, 30.0],
            Scale::Log => &[1.0, 5.0, 30.0, 100.0, 200.0],
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum View {
    System,
    /// Detail planety s měsíci (index planety)
    Detail(usize),
}

impl View {
    fn label(self) -> String {
        match self {
            View::System => "Sluneční soustava".into(),
            View::Detail(2) => "Detail: Země a Měsíc".into(),
            View::Detail(i) => format!("Detail: {}", PLANETS[i].name),
        }
    }
}

#[derive(Clone, Copy)]
struct ViewState {
    zoom: f32,
    pan: Vec2,
}
impl Default for ViewState {
    fn default() -> Self {
        Self { zoom: 1.0, pan: Vec2::ZERO }
    }
}

struct App {
    jd: f64,
    playing: bool,
    speed_idx: usize,
    view: View,
    scale: Scale,
    show_comets: bool,
    show_probes: bool,
    sys: ViewState,
    det: ViewState,
    comet_orbits: Vec<Vec<V3>>,
    hits: Vec<(usize, Pos2)>,
}

impl App {
    fn new() -> Self {
        #[allow(unused_mut)]
        let mut app = Self {
            jd: now_jd(),
            playing: false,
            speed_idx: 4,
            view: View::System,
            scale: Scale::Sqrt,
            show_comets: true,
            show_probes: true,
            sys: ViewState::default(),
            det: ViewState::default(),
            comet_orbits: COMETS.iter().map(|c| c.conic.orbit_samples(300.0, 300)).collect(),
            hits: Vec::new(),
        };
        // Pouze pro ladění (ladicí sestavení): PLANETY_TEST="detail=5" nebo "scale=log"
        #[cfg(debug_assertions)]
        if let Ok(t) = std::env::var("PLANETY_TEST") {
            for part in t.split(',') {
                match part.split_once('=') {
                    Some(("detail", n)) => app.set_view(View::Detail(n.parse().unwrap_or(2))),
                    Some(("scale", "log")) => app.scale = Scale::Log,
                    Some(("scale", "inner")) => app.scale = Scale::Inner,
                    Some(("speed", n)) => app.speed_idx = n.parse().unwrap_or(4),
                    _ => {}
                }
            }
        }
        app
    }

    fn set_view(&mut self, v: View) {
        self.view = v;
        self.det = ViewState::default();
        if matches!(v, View::Detail(_)) && SPEEDS[self.speed_idx].1 >= 30.0 {
            self.speed_idx = 2; // v detailu je vhodnější 1 den / s
        }
    }

    // ------------------------------------------------------------------ ovládání
    fn controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            let (mut y, mut mo, mut d, mut h, mut mi) = ymd_hm_from_jd(self.jd);
            let mut changed = false;
            ui.label("Datum (UT):");
            changed |= ui.add(egui::DragValue::new(&mut d).range(1..=31).suffix(".")).changed();
            changed |= ui.add(egui::DragValue::new(&mut mo).range(1..=12).suffix(".")).changed();
            changed |= ui.add(egui::DragValue::new(&mut y).range(-4000..=9999)).changed();
            ui.label("  Čas:");
            changed |= ui.add(egui::DragValue::new(&mut h).range(0..=23).custom_formatter(|v, _| format!("{:02}", v as i64))).changed();
            ui.label(":");
            changed |= ui.add(egui::DragValue::new(&mut mi).range(0..=59).custom_formatter(|v, _| format!("{:02}", v as i64))).changed();
            if changed {
                d = d.min(days_in_month(y, mo));
                self.jd = jd_from_ymd_hm(y, mo, d, h, mi);
            }
            if ui.button("Dnes").clicked() {
                self.jd = now_jd();
            }
            let label = if self.playing { "Pozastavit" } else { "Přehrát" };
            if ui.selectable_label(self.playing, label).clicked() {
                self.playing = !self.playing;
            }
            egui::ComboBox::from_label("Rychlost").selected_text(SPEEDS[self.speed_idx].0).show_ui(ui, |ui| {
                for (i, (name, _)) in SPEEDS.iter().enumerate() {
                    ui.selectable_value(&mut self.speed_idx, i, *name);
                }
            });
        });
        ui.horizontal_wrapped(|ui| {
            for (label, days) in [("-10 let", -3652.5), ("-1 rok", -365.25), ("-1 měsíc", -30.4375), ("-1 den", -1.0), ("+1 den", 1.0), ("+1 měsíc", 30.4375), ("+1 rok", 365.25), ("+10 let", 3652.5)] {
                if ui.small_button(label).clicked() {
                    self.jd += days;
                }
            }
            ui.separator();
            let mut view = self.view;
            egui::ComboBox::from_label("Zobrazení").selected_text(view.label()).show_ui(ui, |ui| {
                for v in [View::System, View::Detail(2), View::Detail(4), View::Detail(5), View::Detail(6), View::Detail(7)] {
                    ui.selectable_value(&mut view, v, v.label());
                }
            });
            if view != self.view {
                self.set_view(view);
            }
            ui.add_enabled_ui(self.view == View::System, |ui| {
                egui::ComboBox::from_label("Měřítko").selected_text(self.scale.label()).show_ui(ui, |ui| {
                    for s in [Scale::Inner, Scale::Sqrt, Scale::Lin, Scale::Log] {
                        if ui.selectable_value(&mut self.scale, s, s.label()).clicked() {
                            self.sys = ViewState::default();
                        }
                    }
                });
            });
            ui.checkbox(&mut self.show_comets, "Komety");
            ui.checkbox(&mut self.show_probes, "Sondy");
        });
    }

    // ------------------------------------------------------------------ postranní panel
    fn side_panel(&self, ui: &mut egui::Ui) {
        let (y, mo, d, h, mi) = ymd_hm_from_jd(self.jd);
        ui.heading(format!("{}. {}. {}  {:02}:{:02} UT", d, mo, y, h, mi));
        ui.label(egui::RichText::new(format!("JD {:.3}", self.jd)).weak());
        if !(1800..=2050).contains(&y) {
            ui.colored_label(Color32::from_rgb(220, 90, 70), "Mimo rozsah 1800–2050 – přesnost klesá (hlavně u vnějších planet).");
        }
        ui.add_space(6.0);
        let pos = planet_positions(self.jd);
        let earth = pos[2];

        egui::Grid::new("planety").striped(true).num_columns(4).show(ui, |ui| {
            for h in ["Planeta", "Helioc. délka", "Od Slunce (AU)", "Od Země (AU)"] {
                ui.label(egui::RichText::new(h).weak().small());
            }
            ui.end_row();
            for (i, p) in PLANETS.iter().enumerate() {
                dot_label(ui, p.color, p.name, true);
                ui.label(format!("{:.1}°", heliocentric_longitude_deg(pos[i])));
                ui.label(format!("{:.3}", norm(pos[i])));
                ui.label(if i == 2 { "–".to_string() } else { format!("{:.3}", norm(sub(pos[i], earth))) });
                ui.end_row();
            }
        });
        ui.label(egui::RichText::new("Heliocentrická délka se měří v rovině ekliptiky od směru jarního bodu.").weak().small());

        ui.add_space(10.0);
        ui.strong("Komety a sondy");
        egui::Grid::new("male").striped(true).num_columns(4).show(ui, |ui| {
            for h in ["Těleso", "Od Slunce (AU)", "Od Země (AU)", "Světlo letí"] {
                ui.label(egui::RichText::new(h).weak().small());
            }
            ui.end_row();
            if self.show_probes {
                for p in PROBES.iter() {
                    match p.position(self.jd) {
                        Some(v) => {
                            let dd = norm(sub(v, earth));
                            dot_label(ui, PROBE_COL, p.name, false);
                            ui.label(fmt_au(norm(v)));
                            ui.label(fmt_au(dd));
                            ui.label(fmt_light(dd));
                        }
                        None => {
                            dot_label(ui, PROBE_COL, p.name, false);
                            ui.label(egui::RichText::new(format!("start {}", p.legs[0].start.0)).weak());
                            ui.label("");
                            ui.label("");
                        }
                    }
                    ui.end_row();
                }
            }
            if self.show_comets {
                for c in COMETS.iter() {
                    let v = c.conic.position(self.jd);
                    dot_label(ui, if c.interstellar { INTERSTELLAR_COL } else { COMET_COL }, c.name, true);
                    ui.label(fmt_au(norm(v)));
                    ui.label(fmt_au(norm(sub(v, earth))));
                    ui.label("–");
                    ui.end_row();
                }
            }
        });
        ui.label(
            egui::RichText::new(
                "Dráhy komet jsou z oskulačních elementů JPL SBDB (nejpřesnější kolem epochy elementů, s odstupem desítek let přesnost klesá). Dráhy sond jsou složené z úseků mezi startem a průlety kolem planet (elementy JPL Horizons); uvnitř úseku se poloha mezi dvěma epochami prolíná. Odchylky jsou řádu 0,1 AU, těsně u průletů větší.",
            )
            .weak()
            .small(),
        );

        if let View::Detail(pi) = self.view {
            ui.add_space(10.0);
            ui.strong(format!("Měsíce – {}", PLANETS[pi].name));
            egui::Grid::new("mesice").striped(true).num_columns(3).show(ui, |ui| {
                for h in ["Měsíc", "Vzdál. (tis. km)", "Doba oběhu (d)"] {
                    ui.label(egui::RichText::new(h).weak().small());
                }
                ui.end_row();
                for m in moons_of(pi) {
                    dot_label(ui, m.color, m.name, true);
                    ui.label(format!("{:.0}", m.a_km / 1000.0));
                    ui.label(format!("{:.3}", m.period));
                    ui.end_row();
                }
            });
            ui.label(
                egui::RichText::new(
                    "Měsíc Země je počítaný zkrácenou řadou (přesnost zlomky stupně). Ostatní měsíce jsou zjednodušené: kruhové dráhy bez precese, fáze z elementů JPL pro epochu J2000, takže přesnost polohy se vzdáleností od roku 2000 postupně klesá. Pro přesné polohy je vhodnější JPL Horizons.",
                )
                .weak()
                .small(),
            );
        }
    }

    // ------------------------------------------------------------------ plátno
    fn canvas(&mut self, ui: &mut egui::Ui) {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
        let rect = resp.rect;
        let center = rect.center();
        painter.rect_filled(rect, 0.0, SKY);

        // zoom a posun
        let in_system = self.view == View::System;
        let vs = if in_system { &mut self.sys } else { &mut self.det };
        if resp.hovered() {
            let (scroll, pinch) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
            let factor = (scroll * 0.0015).exp() * pinch;
            if (factor - 1.0).abs() > 1e-4 {
                if let Some(mp) = resp.hover_pos() {
                    let (lo, hi) = if in_system { (1.0, 400.0) } else { (0.4, 1000.0) };
                    let z2 = (vs.zoom * factor).clamp(lo, hi);
                    let k = z2 / vs.zoom;
                    let m = mp - center;
                    vs.pan = m - (m - vs.pan) * k;
                    vs.zoom = z2;
                    if in_system && z2 <= 1.0 {
                        vs.pan = Vec2::ZERO;
                    }
                }
            }
        }
        if resp.dragged() {
            vs.pan += resp.drag_delta();
        }
        if resp.double_clicked() {
            *vs = ViewState::default();
        }
        let vs = *vs;

        let pos = planet_positions(self.jd);
        match self.view {
            View::System => self.draw_system(&painter, rect, vs, &pos),
            View::Detail(pi) => self.draw_detail(&painter, rect, vs, &pos, pi),
        }

        // kliknutí na planetu s měsíci otevře detail
        if resp.clicked() && in_system {
            if let Some(cp) = resp.interact_pointer_pos() {
                let mut best: Option<(usize, f32)> = None;
                for &(i, p) in &self.hits {
                    let dd = p.distance(cp);
                    if dd < 16.0 && (i == 2 || !moons_of(i).is_empty()) && best.map_or(true, |(_, b)| dd < b) {
                        best = Some((i, dd));
                    }
                }
                if let Some((i, _)) = best {
                    self.set_view(View::Detail(i));
                }
            }
        }
    }

    fn draw_system(&mut self, p: &egui::Painter, rect: Rect, vs: ViewState, pos: &[V3; 8]) {
        let center = rect.center();
        let r_px = rect.width().min(rect.height()) / 2.0 - 18.0;
        let origin = center + vs.pan;
        let z = vs.zoom;
        let scale = self.scale;
        let sc = |v: V3| -> Pos2 {
            let r = (v[0] * v[0] + v[1] * v[1]).sqrt();
            if r == 0.0 {
                return origin;
            }
            let k = scale.radial(r) * r_px as f64 / r * z as f64;
            Pos2::new(origin.x + (v[0] * k) as f32, origin.y - (v[1] * k) as f32)
        };
        let font = FontId::proportional(12.0);
        let small = FontId::proportional(11.0);

        // pomocné kruhy a směr jarního bodu
        for &a in scale.rings() {
            let rr = scale.radial(a) as f32 * r_px * z;
            p.circle_stroke(origin, rr, Stroke::new(1.0, Color32::from_white_alpha(18)));
            p.text(Pos2::new(origin.x + rr + 3.0, origin.y - 3.0), Align2::LEFT_BOTTOM, format!("{} AU", a), small.clone(), Color32::from_white_alpha(90));
        }
        p.extend(Shape::dashed_line(&[origin, Pos2::new(origin.x + r_px * z, origin.y)], Stroke::new(1.0, Color32::from_white_alpha(45)), 4.0, 4.0));
        p.text(
            Pos2::new((origin.x + r_px * z - 92.0).min(rect.right() - 110.0), origin.y - 6.0),
            Align2::LEFT_BOTTOM,
            "jarní bod (0°)",
            small.clone(),
            Color32::from_white_alpha(115),
        );

        // dráhy planet
        for (i, pl) in PLANETS.iter().enumerate() {
            let pts: Vec<Pos2> = orbit_points(i, self.jd, 180).into_iter().map(&sc).collect();
            p.add(Shape::line(pts, Stroke::new(1.0, col_a(pl.color, 100))));
        }

        // Slunce
        p.circle_filled(origin, 16.0, Color32::from_rgba_unmultiplied(255, 190, 0, 40));
        p.circle_filled(origin, 10.0, Color32::from_rgba_unmultiplied(255, 210, 74, 110));
        p.circle_filled(origin, 5.0, col(0xffd24a));
        p.line_segment([origin, sc(pos[2])], Stroke::new(1.0, Color32::from_rgba_unmultiplied(79, 157, 255, 64)));

        // komety
        if self.show_comets {
            for (i, c) in COMETS.iter().enumerate() {
                let color = if c.interstellar { INTERSTELLAR_COL } else { COMET_COL };
                let pts: Vec<Pos2> = self.comet_orbits[i].iter().map(|&v| sc(v)).collect();
                p.extend(Shape::dashed_line(&pts, Stroke::new(1.0, col_a(color, 85)), 3.0, 3.0));
                let v = c.conic.position(self.jd);
                if scale == Scale::Inner && scale.radial(norm(v)) > 1.1 {
                    continue;
                }
                let q = sc(v);
                p.add(Shape::convex_polygon(
                    vec![q + Vec2::new(0.0, -4.0), q + Vec2::new(4.0, 0.0), q + Vec2::new(0.0, 4.0), q + Vec2::new(-4.0, 0.0)],
                    col(color),
                    Stroke::NONE,
                ));
                p.text(q + Vec2::new(7.0, 0.0), Align2::LEFT_CENTER, c.short, small.clone(), col(color));
            }
        }

        // sondy
        if self.show_probes {
            for pr in PROBES.iter() {
                let Some(v) = pr.position(self.jd) else { continue };
                let past: Vec<Pos2> = pr.path(pr.start_jd(), self.jd).into_iter().map(&sc).collect();
                p.add(Shape::line(past, Stroke::new(1.2, col_a(PROBE_COL, 170))));
                let future: Vec<Pos2> = pr.path(self.jd, self.jd + 60.0 * 365.25).into_iter().map(&sc).collect();
                p.extend(Shape::dashed_line(&future, Stroke::new(1.0, col_a(PROBE_COL, 85)), 2.0, 4.0));
                if scale == Scale::Inner && scale.radial(norm(v)) > 1.1 {
                    continue;
                }
                let q = sc(v);
                p.rect_filled(Rect::from_center_size(q, Vec2::splat(6.0)), 0.0, col(PROBE_COL));
                p.text(q + Vec2::new(7.0, 0.0), Align2::LEFT_CENTER, pr.name, small.clone(), col(PROBE_COL));
            }
        }

        // planety
        self.hits.clear();
        for (i, pl) in PLANETS.iter().enumerate() {
            if scale == Scale::Inner && i > 3 && z <= 1.0 {
                continue;
            }
            let q = sc(pos[i]);
            self.hits.push((i, q));
            p.circle_filled(q, pl.marker, col(pl.color));
            if pl.name == "Saturn" {
                let ring: Vec<Pos2> = (0..=40)
                    .map(|k| {
                        let a = k as f32 / 40.0 * std::f32::consts::TAU;
                        let (x, y) = ((pl.marker + 4.0) * a.cos(), pl.marker * 0.4 * a.sin());
                        q + Vec2::new(x * 0.955 + y * 0.296, -x * 0.296 + y * 0.955)
                    })
                    .collect();
                p.add(Shape::line(ring, Stroke::new(1.0, col(pl.color))));
            }
            let mark = if i == 2 || !moons_of(i).is_empty() { " (klik = detail)" } else { "" };
            p.text(q + Vec2::new(pl.marker + 4.0, 0.0), Align2::LEFT_CENTER, format!("{}{}", pl.name, mark), font.clone(), Color32::from_gray(235));
        }

        p.text(
            rect.left_bottom() + Vec2::new(10.0, -8.0),
            Align2::LEFT_BOTTOM,
            format!("zoom ×{:.1} · kolečko = zoom, tažení = posun, dvojklik = původní pohled", z),
            small,
            Color32::from_white_alpha(130),
        );
    }

    fn draw_detail(&mut self, p: &egui::Painter, rect: Rect, vs: ViewState, pos: &[V3; 8], pi: usize) {
        let center = rect.center();
        let r_px = rect.width().min(rect.height()) / 2.0 - 18.0;
        let origin = center + vs.pan;
        let px_au = 0.92 * r_px as f64 / (moons_extent_km(pi) / AU_KM) * vs.zoom as f64;
        let pt = |v: V3| Pos2::new(origin.x + (v[0] * px_au) as f32, origin.y - (v[1] * px_au) as f32);
        let moons = moons_of(pi);
        let offs = moon_offsets(pi, &moons, self.jd);
        let font = FontId::proportional(12.0);
        let pl = &PLANETS[pi];

        // oběžné dráhy měsíců
        if pi == 2 {
            let pts: Vec<Pos2> = (0..=120)
                .map(|k| {
                    let a = k as f64 / 120.0 * std::f64::consts::TAU;
                    let r = 384_400.0 / AU_KM;
                    pt([r * a.cos(), r * a.sin(), 0.0])
                })
                .collect();
            p.add(Shape::line(pts, Stroke::new(1.0, Color32::from_white_alpha(50))));
        } else {
            for m in &moons {
                let pts: Vec<Pos2> = (0..=120).map(|k| pt(moon_orbit_vec(m, k as f64 / 120.0 * std::f64::consts::TAU))).collect();
                p.add(Shape::line(pts, Stroke::new(1.0, Color32::from_white_alpha(40))));
            }
        }

        // planeta ve skutečné velikosti (nejméně 3 px)
        let rpx = (pl.radius_km / AU_KM * px_au) as f32;
        p.circle_filled(origin, rpx.max(3.0), col(pl.color));
        if pi == 5 {
            // prstence Saturnu (74 500–140 220 km)
            let ring = Moon { name: "", a_km: 0.0, u0: 0.0, incl: 0.0, node: 0.0, period: 1.0, pole: [40.589, 83.537], color: 0 };
            for k in 0..=14 {
                let rk = 74_500.0 + (140_220.0 - 74_500.0) * k as f64 / 14.0;
                let m = Moon { a_km: rk, ..ring.clone() };
                let pts: Vec<Pos2> = (0..=120).map(|j| pt(moon_orbit_vec(&m, j as f64 / 120.0 * std::f64::consts::TAU))).collect();
                p.add(Shape::line(pts, Stroke::new(2.0, col_a(0xead9a0, 45))));
            }
        }
        p.text(origin + Vec2::new(rpx.max(3.0) + 5.0, -6.0), Align2::LEFT_CENTER, pl.name, font.clone(), Color32::from_gray(235));

        // měsíce
        for (m, o) in moons.iter().zip(&offs) {
            let q = pt(*o);
            p.circle_filled(q, 3.2, col(m.color));
            p.text(q + Vec2::new(6.0, 0.0), Align2::LEFT_CENTER, m.name, font.clone(), Color32::from_white_alpha(215));
        }

        // směr ke Slunci
        let v = pos[pi];
        let l = (v[0] * v[0] + v[1] * v[1]).sqrt();
        let (ux, uy) = ((-v[0] / l) as f32, (-v[1] / l) as f32);
        let sun = center + Vec2::new(ux, -uy) * r_px * 0.93;
        p.line_segment([center + Vec2::new(ux, -uy) * r_px * 0.8, sun], Stroke::new(1.0, col_a(0xffd24a, 130)));
        p.circle_filled(sun, 6.0, col(0xffd24a));
        let (al, off) = if ux > 0.3 { (Align2::RIGHT_CENTER, -10.0) } else { (Align2::LEFT_CENTER, 10.0) };
        p.text(sun + Vec2::new(off, if uy > 0.3 { 14.0 } else { -8.0 }), al, "Slunce", font.clone(), col_a(0xffd24a, 230));

        // měřítko
        let km_per_px = AU_KM / px_au;
        let target = km_per_px * 110.0;
        let pw = 10f64.powf(target.log10().floor());
        let mut best = pw;
        for f in [1.0, 2.0, 5.0, 10.0] {
            if f * pw <= target * 1.2 {
                best = f * pw;
            }
        }
        let len = (best / km_per_px) as f32;
        let y = rect.bottom() - 30.0;
        let x0 = rect.left() + 14.0;
        let st = Stroke::new(2.0, Color32::from_white_alpha(190));
        p.line_segment([Pos2::new(x0, y), Pos2::new(x0 + len, y)], st);
        p.line_segment([Pos2::new(x0, y - 5.0), Pos2::new(x0, y + 5.0)], st);
        p.line_segment([Pos2::new(x0 + len, y - 5.0), Pos2::new(x0 + len, y + 5.0)], st);
        let label = if best >= 1e6 { format!("{} mil. km", best / 1e6) } else { format!("{} km", best as i64) };
        p.text(Pos2::new(x0, y - 10.0), Align2::LEFT_BOTTOM, label, font, Color32::from_white_alpha(200));
        p.text(
            rect.left_bottom() + Vec2::new(10.0, -8.0),
            Align2::LEFT_BOTTOM,
            format!("zoom ×{:.1} · planeta ve skutečné velikosti, vzdálenosti v měřítku", vs.zoom),
            FontId::proportional(11.0),
            Color32::from_white_alpha(130),
        );
    }
}

fn dot_label(ui: &mut egui::Ui, color: u32, text: &str, round: bool) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
        if round {
            ui.painter().circle_filled(r.center(), 4.5, col(color));
        } else {
            ui.painter().rect_filled(r.shrink(1.5), 0.0, col(color));
        }
        ui.label(text);
    });
}

fn fmt_au(r: f64) -> String {
    if r < 10.0 { format!("{:.3}", r) } else { format!("{:.1}", r) }
}

fn fmt_light(d_au: f64) -> String {
    let s = d_au * 499.004784;
    if s < 5400.0 { format!("{:.0} min", s / 60.0) } else { format!("{:.1} h", s / 3600.0) }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if self.playing {
            let dt = ctx.input(|i| i.stable_dt) as f64;
            self.jd += dt * SPEEDS[self.speed_idx].1;
            ctx.request_repaint();
        }
        egui::Panel::top("ovladani").show(ui, |ui| self.controls(ui));
        egui::Panel::right("info").default_size(400.0).show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| self.side_panel(ui));
        });
        egui::CentralPanel::default().frame(egui::Frame::new().fill(SKY)).show(ui, |ui| self.canvas(ui));
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1280.0, 800.0]).with_min_inner_size([800.0, 500.0]).with_title("Poloha planet sluneční soustavy podle data"),
        ..Default::default()
    };
    eframe::run_native(
        "Poloha planet sluneční soustavy podle data",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(App::new()))
        }),
    )
}
