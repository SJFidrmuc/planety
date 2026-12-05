#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{self, Align2, Color32, FontFamily, FontId, Pos2, Sense, Shape, Stroke};
use planety::astro::{D2R, now_jd};
use planety::cas::*;
use planety::export::*;
use planety::horoskop::*;
use planety::mista::{MISTA, ZONY};
use planety::texty::*;
use planety::vyklad::*;
use std::sync::Arc;

const POZADI: Color32 = Color32::from_rgb(12, 16, 30);
const ZIVLY_BARVY: [Color32; 4] = [
    Color32::from_rgba_premultiplied(70, 28, 20, 70),
    Color32::from_rgba_premultiplied(24, 56, 28, 70),
    Color32::from_rgba_premultiplied(60, 54, 18, 70),
    Color32::from_rgba_premultiplied(20, 36, 76, 70),
];
const PLANETY_BARVY: [Color32; 11] = [
    Color32::from_rgb(255, 214, 90),
    Color32::from_rgb(220, 226, 240),
    Color32::from_rgb(190, 190, 200),
    Color32::from_rgb(255, 160, 200),
    Color32::from_rgb(240, 100, 80),
    Color32::from_rgb(240, 180, 110),
    Color32::from_rgb(200, 190, 140),
    Color32::from_rgb(120, 220, 230),
    Color32::from_rgb(120, 140, 255),
    Color32::from_rgb(190, 130, 220),
    Color32::from_rgb(160, 200, 160),
];

/// Z textu typu „50.0755, 14.4378“ (jak ho kopírují mapy) vyčte šířku a délku.
fn cti_souradnice(s: &str) -> Option<(f64, f64)> {
    let mut t: Vec<String> = s.replace('°', " ").replace(';', " ").split_whitespace().map(|x| x.to_string()).collect();
    if t.len() == 1 && t[0].contains(',') {
        let (a, b) = t[0].split_once(',').unwrap();
        t = vec![a.to_string(), b.to_string()];
    }
    if t.len() != 2 {
        return None;
    }
    let mut v = [0.0; 2];
    for (i, x) in t.iter().enumerate() {
        let x = x.trim_end_matches(',');
        let (num, zna) = match x.chars().last() {
            Some(c) if c.is_alphabetic() => (&x[..x.len() - c.len_utf8()], if matches!(c, 'S' | 's' | 'W' | 'w') { -1.0 } else { 1.0 }),
            _ => (x, 1.0),
        };
        v[i] = num.replace(',', ".").parse::<f64>().ok()? * zna;
    }
    if v[0].abs() <= 90.0 && v[1].abs() <= 180.0 { Some((v[0], v[1])) } else { None }
}

struct App {
    rok: i32,
    mes: u32,
    den: u32,
    hod: u32,
    min: u32,
    cas_znamy: bool,
    misto: usize,
    filtr: String,
    lat: f64,
    lon: f64,
    vlozeno: String,
    zona: usize,
    pevne: bool,
    posun_h: f64,
    soustava: usize,
    zalozka: usize,
    pozadavek: Option<u8>,
    stav: String,
}

fn uloz(nazev: &str, obsah: &str) -> Result<std::path::PathBuf, String> {
    let base = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(std::path::PathBuf::from).ok_or("nenalezena domovská složka")?;
    let docs = base.join("Documents");
    let dir = if docs.is_dir() { docs } else { base }.join("Horoskopy");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let cesta = dir.join(nazev);
    std::fs::write(&cesta, obsah).map_err(|e| e.to_string())?;
    Ok(cesta)
}

fn otevri(cesta: &std::path::Path) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("cmd").args(["/C", "start", ""]).arg(cesta).creation_flags(0x0800_0000).spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new(if cfg!(target_os = "macos") { "open" } else { "xdg-open" }).arg(cesta).spawn();
    }
}

impl App {
    fn new() -> Self {
        let m = &MISTA[0];
        let a = Self { rok: 2000, mes: 1, den: 1, hod: 12, min: 0, cas_znamy: true, misto: 0, filtr: String::new(), lat: m.lat, lon: m.lon, vlozeno: String::new(), zona: 0, pevne: false, posun_h: 0.0, soustava: 0, zalozka: 0, pozadavek: None, stav: String::new() };
        let mut a = a;
        a.nastav_ted();
        #[cfg(debug_assertions)]
        if let Ok(v) = std::env::var("HOROSKOP_TEST") {
            // rok,mes,den,hod,min,lat,lon,posun_h,zalozka
            let p: Vec<f64> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if p.len() == 9 {
                (a.rok, a.mes, a.den, a.hod, a.min) = (p[0] as i32, p[1] as u32, p[2] as u32, p[3] as u32, p[4] as u32);
                (a.lat, a.lon, a.pevne, a.posun_h, a.zalozka) = (p[5], p[6], true, p[7], p[8] as usize);
            }
        }
        a
    }

    fn pasmo(&self) -> Pasmo {
        if self.pevne { Pasmo::Pevne((self.posun_h * 60.0).round() as i32) } else { pasmo_z_nazvu(ZONY[self.zona]).unwrap_or(Pasmo::Pevne(60)) }
    }

    fn nastav_ted(&mut self) {
        let (y, m, d, h, mi, _) = jd_na_mistni(now_jd(), &self.pasmo());
        self.rok = y;
        self.mes = m;
        self.den = d;
        self.hod = h;
        self.min = mi;
    }

    fn vyber_misto(&mut self, i: usize) {
        self.misto = i;
        self.lat = MISTA[i].lat;
        self.lon = MISTA[i].lon;
        if let Some(z) = ZONY.iter().position(|z| *z == MISTA[i].zona) {
            self.zona = z;
            self.pevne = false;
        }
    }

    fn ovladani(&mut self, ui: &mut egui::Ui) {
        ui.heading("Narození");
        ui.horizontal(|ui| {
            ui.label("Datum:");
            ui.add(egui::DragValue::new(&mut self.den).range(1..=31).suffix("."));
            ui.add(egui::DragValue::new(&mut self.mes).range(1..=12).suffix("."));
            ui.add(egui::DragValue::new(&mut self.rok).range(1800..=2200));
        });
        ui.horizontal(|ui| {
            ui.label("Čas:");
            ui.add(egui::DragValue::new(&mut self.hod).range(0..=23).custom_formatter(|v, _| format!("{:02}", v as i64)));
            ui.label(":");
            ui.add(egui::DragValue::new(&mut self.min).range(0..=59).custom_formatter(|v, _| format!("{:02}", v as i64)));
            if ui.button("Teď").clicked() {
                self.nastav_ted();
            }
        });
        ui.checkbox(&mut self.cas_znamy, "Čas narození znám (jinak poledne, bez domů)");
        ui.separator();
        ui.heading("Místo");
        let text = if self.misto < MISTA.len() && (MISTA[self.misto].lat - self.lat).abs() < 1e-9 && (MISTA[self.misto].lon - self.lon).abs() < 1e-9 { MISTA[self.misto].nazev.to_string() } else { "vlastní souřadnice".to_string() };
        egui::ComboBox::from_id_salt("misto").width(260.0).selected_text(text).show_ui(ui, |ui| {
            ui.add(egui::TextEdit::singleline(&mut self.filtr).hint_text("hledat…"));
            let f = self.filtr.to_lowercase();
            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                for i in 0..MISTA.len() {
                    if f.is_empty() || MISTA[i].nazev.to_lowercase().contains(&f) {
                        if ui.selectable_label(self.misto == i, MISTA[i].nazev).clicked() {
                            self.vyber_misto(i);
                        }
                    }
                }
            });
        });
        ui.horizontal(|ui| {
            ui.label("Šířka (N+):");
            ui.add(egui::DragValue::new(&mut self.lat).range(-89.0..=89.0).speed(0.01).fixed_decimals(4));
        });
        ui.horizontal(|ui| {
            ui.label("Délka (E+):");
            ui.add(egui::DragValue::new(&mut self.lon).range(-180.0..=180.0).speed(0.01).fixed_decimals(4));
        });
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.vlozeno).hint_text("vložit z map: 50.0755, 14.4378").desired_width(200.0));
            if ui.button("Použít").clicked() {
                if let Some((a, b)) = cti_souradnice(&self.vlozeno) {
                    self.lat = a;
                    self.lon = b;
                }
            }
        });
        ui.separator();
        ui.heading("Časové pásmo");
        ui.checkbox(&mut self.pevne, "Pevný posun od UTC");
        if self.pevne {
            ui.horizontal(|ui| {
                ui.label("Posun v hodinách:");
                ui.add(egui::DragValue::new(&mut self.posun_h).range(-12.0..=14.0).speed(0.25));
            });
        } else {
            egui::ComboBox::from_id_salt("zona").width(260.0).selected_text(ZONY[self.zona]).show_ui(ui, |ui| {
                for (i, z) in ZONY.iter().enumerate() {
                    ui.selectable_value(&mut self.zona, i, *z);
                }
            });
        }
        ui.separator();
        ui.heading("Domy");
        egui::ComboBox::from_id_salt("soustava").width(260.0).selected_text(Soustava::VSE[self.soustava].nazev()).show_ui(ui, |ui| {
            for (i, s) in Soustava::VSE.iter().enumerate() {
                ui.selectable_value(&mut self.soustava, i, s.nazev());
            }
        });
        ui.separator();
        ui.heading("Export");
        if ui.button("Zpráva HTML (otevře se, jde tisknout do PDF)").clicked() {
            self.pozadavek = Some(0);
        }
        if ui.button("Kolo horoskopu jako SVG").clicked() {
            self.pozadavek = Some(1);
        }
        if ui.button("Textový výklad (TXT)").clicked() {
            self.pozadavek = Some(2);
        }
        if !self.stav.is_empty() {
            ui.add(egui::Label::new(egui::RichText::new(self.stav.as_str()).small()).wrap());
        }
    }

    fn misto_text(&self) -> String {
        if self.misto < MISTA.len() && (MISTA[self.misto].lat - self.lat).abs() < 1e-9 && (MISTA[self.misto].lon - self.lon).abs() < 1e-9 { MISTA[self.misto].nazev.to_string() } else { "vlastní souřadnice".to_string() }
    }

    fn exportuj(&mut self, h: &Horoskop, posun_min: i32) {
        let Some(druh) = self.pozadavek.take() else { return };
        let z = Zahlavi {
            datum_cas: format!("{}. {}. {} {}", self.den, self.mes, self.rok, if self.cas_znamy { format!("{:02}:{:02} ({})", self.hod, self.min, text_posunu(posun_min)) } else { "čas neznám (poledne)".to_string() }),
            misto: self.misto_text(),
            soustava: h.domy.as_ref().map(|d| d.soustava.nazev().to_string()).unwrap_or("bez domů".into()),
        };
        let zaklad = format!("horoskop-{:04}{:02}{:02}-{:02}{:02}", self.rok, self.mes, self.den, if self.cas_znamy { self.hod } else { 12 }, if self.cas_znamy { self.min } else { 0 });
        let (nazev, obsah) = match druh {
            0 => (format!("{zaklad}.html"), html_zprava(h, &z)),
            1 => (format!("{zaklad}.svg"), svg_kolo(h)),
            _ => (format!("{zaklad}.txt"), text_zprava(h, &z)),
        };
        match uloz(&nazev, &obsah) {
            Ok(c) => {
                self.stav = format!("Uloženo: {}", c.display());
                if druh == 0 && !cfg!(test) {
                    otevri(&c);
                }
            }
            Err(e) => self.stav = format!("Uložení se nepodařilo: {e}"),
        }
    }

    fn kolo(&self, ui: &mut egui::Ui, h: &Horoskop) {
        let (resp, p) = ui.allocate_painter(ui.available_size(), Sense::hover());
        let rect = resp.rect;
        p.rect_filled(rect, 0.0, POZADI);
        let c = rect.center();
        let r = (rect.width().min(rect.height()) / 2.0 - 26.0).max(50.0);
        let ref_lon = h.domy.as_ref().map(|d| d.asc).unwrap_or(0.0);
        let pos = |lon: f64, rr: f32| -> Pos2 {
            let phi = std::f64::consts::PI + (lon - ref_lon) * D2R;
            Pos2::new(c.x + rr * phi.cos() as f32, c.y - rr * phi.sin() as f32)
        };
        let jemna = Color32::from_rgb(70, 82, 120);
        let sv = Color32::from_rgb(170, 184, 220);
        let r_zv = r * 0.86;
        // znamení
        for s in 0..12 {
            let l0 = s as f64 * 30.0;
            let pts: Vec<Pos2> = (0..=24).map(|k| pos(l0 + 30.0 * k as f64 / 24.0, (r + r_zv) / 2.0)).collect();
            p.add(Shape::line(pts, Stroke::new(r - r_zv, ZIVLY_BARVY[s % 4])));
            p.line_segment([pos(l0, r_zv), pos(l0, r)], Stroke::new(1.0, jemna));
            p.text(pos(l0 + 15.0, (r + r_zv) / 2.0), Align2::CENTER_CENTER, ZNAMENI[s].glyf, FontId::proportional(r * 0.075), sv);
        }
        for k in 0..360 {
            let d = if k % 10 == 0 { 0.03 } else if k % 5 == 0 { 0.02 } else { 0.01 };
            p.line_segment([pos(k as f64, r_zv), pos(k as f64, r_zv - r * d)], Stroke::new(0.6, jemna));
        }
        for rr in [r, r_zv] {
            p.circle_stroke(c, rr, Stroke::new(1.2, jemna));
        }
        let r_as = r * 0.38;
        p.circle_stroke(c, r_as, Stroke::new(1.0, jemna));
        // domy
        if let Some(d) = &h.domy {
            for i in 0..12 {
                let osa = i == 0 || i == 3 || i == 6 || i == 9;
                let col = if osa { Color32::from_rgb(230, 200, 110) } else { jemna };
                p.line_segment([pos(d.cusp[i], r_as), pos(d.cusp[i], r_zv)], Stroke::new(if osa { 1.8 } else { 0.9 }, col));
                let a = d.cusp[i];
                let b = d.cusp[(i + 1) % 12];
                let mid = a + norm360(b - a) / 2.0;
                p.text(pos(mid, r * 0.45), Align2::CENTER_CENTER, format!("{}", i + 1), FontId::proportional(r * 0.045), Color32::from_rgb(120, 134, 170));
            }
            p.text(pos(d.asc, r + 14.0), Align2::CENTER_CENTER, "ASC", FontId::proportional(r * 0.05), Color32::from_rgb(230, 200, 110));
            p.text(pos(d.mc, r + 14.0), Align2::CENTER_CENTER, "MC", FontId::proportional(r * 0.05), Color32::from_rgb(230, 200, 110));
            p.text(pos(d.asc + 180.0, r + 14.0), Align2::CENTER_CENTER, "DSC", FontId::proportional(r * 0.045), Color32::from_rgb(150, 140, 100));
            p.text(pos(d.mc + 180.0, r + 14.0), Align2::CENTER_CENTER, "IC", FontId::proportional(r * 0.045), Color32::from_rgb(150, 140, 100));
        }
        // aspekty
        for a in &h.aspekty {
            let la = if a.a < 10 { h.telesa[a.a].lon } else if a.a == 10 { h.domy.as_ref().unwrap().asc } else { h.domy.as_ref().unwrap().mc };
            let lb = if a.b < 10 { h.telesa[a.b].lon } else if a.b == 10 { h.domy.as_ref().unwrap().asc } else { h.domy.as_ref().unwrap().mc };
            let barva = match a.druh {
                0 => Color32::from_rgb(200, 200, 120),
                1 | 3 => Color32::from_rgb(90, 160, 240),
                2 | 5 => Color32::from_rgb(230, 80, 80),
                _ => Color32::from_rgb(170, 120, 210),
            };
            let sila = (1.0 - a.orb / 8.0).clamp(0.25, 1.0) as f32;
            p.line_segment([pos(la, r_as), pos(lb, r_as)], Stroke::new(1.0 + sila, barva.gamma_multiply(sila)));
        }
        // planety s rozestupem
        let mut idx: Vec<usize> = (0..POCET_TELES).collect();
        idx.sort_by(|a, b| h.telesa[*a].lon.partial_cmp(&h.telesa[*b].lon).unwrap());
        let mut disp: Vec<f64> = idx.iter().map(|&i| h.telesa[i].lon).collect();
        let gap = 8.0;
        for _ in 0..80 {
            for k in 0..disp.len() {
                let n = (k + 1) % disp.len();
                let d = norm360(disp[n] - disp[k]);
                if d < gap && d >= 0.0 && (disp.len() > 1) {
                    let s = (gap - d) / 2.0;
                    disp[k] = norm360(disp[k] - s);
                    disp[n] = norm360(disp[n] + s);
                }
            }
        }
        for (k, &i) in idx.iter().enumerate() {
            let t = &h.telesa[i];
            let col = PLANETY_BARVY[i];
            p.line_segment([pos(t.lon, r_zv), pos(t.lon, r_zv - r * 0.035)], Stroke::new(1.2, col));
            let rp = r * 0.73;
            p.line_segment([pos(t.lon, r_zv - r * 0.035), pos(disp[k], rp + r * 0.07)], Stroke::new(0.5, col.gamma_multiply(0.5)));
            p.text(pos(disp[k], rp), Align2::CENTER_CENTER, PLANETY[i].1, FontId::proportional(r * 0.08), col);
            let (s, m) = stupne_minuty(t.lon);
            let _ = m;
            let r_txt = if i < 10 && t.rychlost < 0.0 { format!("{}°R", s) } else { format!("{}°", s) };
            p.text(pos(disp[k], rp - r * 0.075), Align2::CENTER_CENTER, r_txt, FontId::proportional(r * 0.04), col.gamma_multiply(0.85));
        }
        // popisek
        p.text(Pos2::new(rect.left() + 10.0, rect.bottom() - 10.0), Align2::LEFT_BOTTOM, format!("{}{}", Soustava::VSE[self.soustava].nazev(), if h.domy.as_ref().map(|d| d.nahrazeno).unwrap_or(false) { " (nahrazeno Porphyriem)" } else { "" }), FontId::proportional(13.0), Color32::from_rgb(130, 144, 180));
    }

    fn tabulky(&self, ui: &mut egui::Ui, h: &Horoskop) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.heading("Planety");
            egui::Grid::new("pl").striped(true).num_columns(5).spacing([18.0, 4.0]).show(ui, |ui| {
                for t in ["Těleso", "Poloha", "Znamení", "Dům", "Rychlost (°/den)"] {
                    ui.strong(t);
                }
                ui.end_row();
                for i in 0..POCET_TELES {
                    let t = &h.telesa[i];
                    ui.colored_label(PLANETY_BARVY[i], format!("{} {}", PLANETY[i].1, PLANETY[i].0));
                    ui.label(text_polohy(t.lon));
                    ui.label(ZNAMENI[znameni(t.lon)].nazev);
                    ui.label(cislo_domu(h, t.lon).map(|d| d.to_string()).unwrap_or("–".into()));
                    ui.label(format!("{:+.3}{}", t.rychlost, if i < 10 && t.rychlost < 0.0 { "  R" } else { "" }));
                    ui.end_row();
                }
            });
            if let Some(d) = &h.domy {
                ui.add_space(10.0);
                ui.heading(format!("Domy – {}", d.soustava.nazev()));
                egui::Grid::new("dm").striped(true).num_columns(3).spacing([18.0, 4.0]).show(ui, |ui| {
                    for i in 0..12 {
                        ui.label(format!("{}. dům", i + 1));
                        ui.label(text_polohy(d.cusp[i]));
                        ui.label(ZNAMENI[znameni(d.cusp[i])].nazev);
                        ui.end_row();
                    }
                });
                if d.nahrazeno {
                    ui.colored_label(Color32::from_rgb(230, 170, 90), "Ve vysokých zeměpisných šířkách soustava Placidus ani Koch nelze spočítat, použit Porphyrius.");
                }
            }
            ui.add_space(10.0);
            ui.heading("Aspekty");
            egui::Grid::new("as").striped(true).num_columns(4).spacing([18.0, 4.0]).show(ui, |ui| {
                for t in ["Těleso", "Aspekt", "Těleso", "Odchylka"] {
                    ui.strong(t);
                }
                ui.end_row();
                let mut v = h.aspekty.clone();
                v.sort_by(|a, b| a.orb.partial_cmp(&b.orb).unwrap());
                for a in v {
                    ui.label(nazev_bodu_aspektu(a.a));
                    ui.label(format!("{} {}", ASPEKT_GLYF[a.druh], ASPEKTY[a.druh].nazev));
                    ui.label(nazev_bodu_aspektu(a.b));
                    ui.label(format!("{:.2}°{}", a.orb, if a.a < 10 && a.b < 10 { if a.blizi { "  blíží se" } else { "  vzdaluje se" } } else { "" }));
                    ui.end_row();
                }
            });
        });
    }

    fn vyklad_ui(&self, ui: &mut egui::Ui, h: &Horoskop) {
        let v = vyklad(h);
        if ui.button("Kopírovat výklad do schránky").clicked() {
            let mut s = String::new();
            for o in &v {
                s.push_str(&format!("{}\n", o.nadpis.to_uppercase()));
                for r in &o.radky {
                    s.push_str(&format!("- {}\n", r));
                }
                s.push('\n');
            }
            ui.ctx().copy_text(s);
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            for o in &v {
                ui.add_space(8.0);
                ui.heading(&o.nadpis);
                for r in &o.radky {
                    ui.add(egui::Label::new(r.as_str()).wrap());
                    ui.add_space(3.0);
                }
            }
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::left("vstup").default_size(300.0).show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| self.ovladani(ui));
        });
        let pasmo = self.pasmo();
        let prevod = mistni_na_jd(self.rok, self.mes, self.den, if self.cas_znamy { self.hod } else { 12 }, if self.cas_znamy { self.min } else { 0 }, &pasmo);
        egui::CentralPanel::default().show(ui, |ui| match prevod {
            None => {
                ui.colored_label(Color32::from_rgb(240, 120, 100), "Neplatné datum nebo čas.");
            }
            Some(p) => {
                let h = spocti(p.jd_ut, self.lat, self.lon, Soustava::VSE[self.soustava], self.cas_znamy);
                self.exportuj(&h, p.posun_min);
                let (y, m, d, hh, mi, _) = jd_na_mistni(p.jd_ut, &Pasmo::Pevne(0));
                ui.horizontal(|ui| {
                    ui.label(format!("Světový čas {}. {}. {} {:02}:{:02}   ({}, JD {:.4})", d, m, y, hh, mi, text_posunu(p.posun_min), p.jd_ut));
                    if p.posunuto {
                        ui.colored_label(Color32::from_rgb(230, 170, 90), "Zadaný čas v tento den neexistoval (přechod na letní čas), použit o hodinu později.");
                    }
                });
                ui.horizontal(|ui| {
                    for (i, t) in ["Kolo", "Tabulky", "Výklad"].iter().enumerate() {
                        ui.selectable_value(&mut self.zalozka, i, *t);
                    }
                    let zn = |l: f64| ZNAMENI[znameni(l)].nazev;
                    let mut s = format!("☉ {}   ☽ {}", zn(h.telesa[0].lon), zn(h.telesa[1].lon));
                    if let Some(d) = &h.domy {
                        s.push_str(&format!("   ASC {}   MC {}", zn(d.asc), zn(d.mc)));
                    }
                    ui.label(s);
                });
                ui.separator();
                match self.zalozka {
                    0 => self.kolo(ui, &h),
                    1 => self.tabulky(ui, &h),
                    _ => self.vyklad_ui(ui, &h),
                }
            }
        });
    }
}

fn nastav_pismo(ctx: &egui::Context) {
    let mut f = egui::FontDefinitions::default();
    f.font_data.insert("dejavu".into(), Arc::new(egui::FontData::from_static(include_bytes!("../../assets/DejaVuSans.ttf"))));
    for fam in [FontFamily::Proportional, FontFamily::Monospace] {
        f.families.entry(fam).or_default().push("dejavu".into());
    }
    ctx.set_fonts(f);
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1280.0, 820.0]).with_min_inner_size([900.0, 560.0]).with_title("Horoskop – natální mapa"),
        ..Default::default()
    };
    eframe::run_native(
        "Horoskop – natální mapa",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            nastav_pismo(&cc.egui_ctx);
            Ok(Box::new(App::new()))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn export_do_souboru() {
        let dir = std::env::temp_dir().join(format!("horoskop-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        unsafe {
            std::env::set_var("USERPROFILE", &dir);
            std::env::set_var("HOME", &dir);
        }
        let mut a = App::new();
        let p = mistni_na_jd(1990, 5, 5, 10, 0, &a.pasmo()).unwrap();
        let h = planety::vyklad::spocti(p.jd_ut, a.lat, a.lon, Soustava::Placidus, true);
        for k in 0..3u8 {
            a.pozadavek = Some(k);
            a.exportuj(&h, p.posun_min);
            assert!(a.stav.starts_with("Uloženo"), "{}", a.stav);
        }
        let slozka = dir.join("Horoskopy");
        let mut n: Vec<String> = std::fs::read_dir(&slozka).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().to_string()).collect();
        n.sort();
        assert_eq!(n.len(), 3, "{:?}", n);
        assert!(n.iter().any(|x| x.ends_with(".html")) && n.iter().any(|x| x.ends_with(".svg")) && n.iter().any(|x| x.ends_with(".txt")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn souradnice_z_map() {
        assert_eq!(cti_souradnice("50.0755, 14.4378"), Some((50.0755, 14.4378)));
        assert_eq!(cti_souradnice("50.0755,14.4378"), Some((50.0755, 14.4378)));
        assert_eq!(cti_souradnice("50,0755 14,4378"), Some((50.0755, 14.4378)));
        assert_eq!(cti_souradnice("50.0755N 14.4378E"), Some((50.0755, 14.4378)));
        assert_eq!(cti_souradnice("33.8688S 151.2093E"), Some((-33.8688, 151.2093)));
        assert_eq!(cti_souradnice("95, 14"), None);
        assert_eq!(cti_souradnice("abc"), None);
    }
}
