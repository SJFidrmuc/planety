#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{self, Align2, Color32, FontFamily, FontId, Pos2, Sense, Shape, Stroke};
use planety::astro::{D2R, now_jd};
use planety::cas::*;
use planety::export::*;
use planety::horoskop::*;
use planety::mista::{MISTA, ZONY};
use planety::texty::*;
use planety::spolecna::{davison, kompozit, vyklad_vztahove_mapy};
use planety::revoluce::{progresni_jd, solar_jd, vyklad_progrese, vyklad_revoluce};
use planety::tranzity::{aspekty_kola, lon_bodu, Druh, Moznosti, Udalost};
use planety::vyklad::*;
use std::sync::Arc;

/// Barvy kola podle motivu.
struct Pal {
    pozadi: Color32,
    jemna: Color32,
    znameni: Color32,
    zlata: Color32,
    dsc: Color32,
    cisla: Color32,
    popisek: Color32,
    ziv: [Color32; 4],
    konj: Color32,
    harm: Color32,
    napj: Color32,
    jine: Color32,
}

fn paleta(tmava: bool) -> Pal {
    if tmava {
        Pal {
            pozadi: Color32::from_rgb(12, 16, 30),
            jemna: Color32::from_rgb(70, 82, 120),
            znameni: Color32::from_rgb(170, 184, 220),
            zlata: Color32::from_rgb(230, 200, 110),
            dsc: Color32::from_rgb(150, 140, 100),
            cisla: Color32::from_rgb(120, 134, 170),
            popisek: Color32::from_rgb(130, 144, 180),
            ziv: [
                Color32::from_rgba_premultiplied(70, 28, 20, 70),
                Color32::from_rgba_premultiplied(24, 56, 28, 70),
                Color32::from_rgba_premultiplied(60, 54, 18, 70),
                Color32::from_rgba_premultiplied(20, 36, 76, 70),
            ],
            konj: Color32::from_rgb(200, 200, 120),
            harm: Color32::from_rgb(90, 160, 240),
            napj: Color32::from_rgb(230, 80, 80),
            jine: Color32::from_rgb(170, 120, 210),
        }
    } else {
        Pal {
            pozadi: Color32::from_rgb(251, 250, 245),
            jemna: Color32::from_rgb(154, 163, 192),
            znameni: Color32::from_rgb(60, 70, 104),
            zlata: Color32::from_rgb(166, 124, 16),
            dsc: Color32::from_rgb(138, 122, 80),
            cisla: Color32::from_rgb(108, 118, 148),
            popisek: Color32::from_rgb(100, 110, 140),
            ziv: [
                Color32::from_rgba_unmultiplied(200, 80, 60, 50),
                Color32::from_rgba_unmultiplied(70, 150, 80, 50),
                Color32::from_rgba_unmultiplied(200, 170, 40, 56),
                Color32::from_rgba_unmultiplied(70, 110, 210, 50),
            ],
            konj: Color32::from_rgb(154, 138, 32),
            harm: Color32::from_rgb(47, 120, 208),
            napj: Color32::from_rgb(208, 56, 56),
            jine: Color32::from_rgb(138, 79, 184),
        }
    }
}

const PLANETY_SVETLE: [Color32; 11] = [
    Color32::from_rgb(201, 138, 0),
    Color32::from_rgb(90, 101, 128),
    Color32::from_rgb(107, 107, 120),
    Color32::from_rgb(208, 80, 140),
    Color32::from_rgb(200, 64, 46),
    Color32::from_rgb(192, 122, 32),
    Color32::from_rgb(122, 112, 64),
    Color32::from_rgb(26, 154, 168),
    Color32::from_rgb(63, 82, 208),
    Color32::from_rgb(138, 69, 176),
    Color32::from_rgb(79, 138, 79),
];

/// Trvalá nastavení vzhledu: motiv (0 automaticky, 1 světlý, 2 tmavý) a měřítko rozhraní.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Vzhled {
    motiv: u8,
    meritko: f32,
}

const MERITKO_MIN: f32 = 0.7;
const MERITKO_MAX: f32 = 2.5;

fn parsuj_vzhled(t: &str) -> Vzhled {
    let mut v = Vzhled { motiv: 0, meritko: 1.0 };
    for r in t.lines() {
        if let Some((k, x)) = r.split_once('=') {
            match k.trim() {
                "motiv" => {
                    if let Ok(m) = x.trim().parse::<u8>() {
                        if m <= 2 {
                            v.motiv = m;
                        }
                    }
                }
                "meritko" => {
                    if let Ok(m) = x.trim().replace(',', ".").parse::<f32>() {
                        if m.is_finite() {
                            v.meritko = m.clamp(MERITKO_MIN, MERITKO_MAX);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    v
}

fn cesta_vzhledu() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("APPDATA").map(std::path::PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config")))?;
    Some(base.join("Horoskop").join("nastaveni.txt"))
}

fn nacti_vzhled() -> Vzhled {
    cesta_vzhledu().and_then(|c| std::fs::read_to_string(c).ok()).map(|t| parsuj_vzhled(&t)).unwrap_or(Vzhled { motiv: 0, meritko: 1.0 })
}

fn uloz_vzhled(v: Vzhled) {
    if let Some(c) = cesta_vzhledu() {
        if let Some(d) = c.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(c, format!("motiv={}\nmeritko={:.2}\n", v.motiv, v.meritko));
    }
}

fn motiv_ctx(ctx: &egui::Context, motiv: u8) {
    ctx.set_theme(match motiv {
        1 => egui::ThemePreference::Light,
        2 => egui::ThemePreference::Dark,
        _ => egui::ThemePreference::System,
    });
}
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

/// Vstup jedné osoby: datum, čas a místo narození.
struct Osoba {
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
}

/// Datum a čas pro tranzity a kalendář.
#[derive(Clone, Copy)]
struct Cas {
    rok: i32,
    mes: u32,
    den: u32,
    hod: u32,
    min: u32,
}

impl Cas {
    fn ted(p: &Pasmo) -> Self {
        let (y, m, d, h, mi, _) = jd_na_mistni(now_jd(), p);
        Cas { rok: y, mes: m, den: d, hod: h, min: mi }
    }

    fn znacka(&self) -> String {
        format!("{:04}{:02}{:02}-{:02}{:02}", self.rok, self.mes, self.den, self.hod, self.min)
    }

    fn text(&self) -> String {
        format!("{}. {}. {} {:02}:{:02}", self.den, self.mes, self.rok, self.hod, self.min)
    }
}

/// Posune datum o `n` měsíců (den se případně zkrátí na konec měsíce).
fn pricti_mesice(rok: i32, mes: u32, den: u32, n: u32) -> (i32, u32, u32) {
    let m0 = (rok as i64) * 12 + (mes as i64 - 1) + n as i64;
    let (r, m) = ((m0 / 12) as i32, (m0 % 12) as u32 + 1);
    (r, m, den.min(28))
}

struct App {
    a: Osoba,
    b: Osoba,
    /// 0 natál, 1 synastrie, 2 tranzity
    rezim: u8,
    /// zobrazit synastrii (odvozeno z `rezim`)
    dve: bool,
    tr: Cas,
    kal_od: Cas,
    kal_mesicu: u32,
    kal_mesic: bool,
    kal_rychle: bool,
    kal: Vec<Udalost>,
    kal_pozadavek: bool,
    kal_info: String,
    /// rok solární revoluce
    rok_rev: i32,
    /// společná mapa páru: 0 kompozit, 1 Davison
    spolecna: u8,
    soustava: usize,
    zalozka: usize,
    pozadavek: Option<u8>,
    stav: String,
    vzhled: Vzhled,
    tmava: bool,
}

/// Posun místního času od UTC v minutách pro daný místní okamžik.
fn pasmo_posun(p: &Pasmo, rok: i32, mes: u32, den: u32, hod: u32, min: u32) -> Option<i32> {
    mistni_na_jd(rok, mes, den, hod, min, p).map(|x| x.posun_min)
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

impl Osoba {
    fn new() -> Self {
        let m = &MISTA[0];
        let mut o = Self { rok: 2000, mes: 1, den: 1, hod: 12, min: 0, cas_znamy: true, misto: 0, filtr: String::new(), lat: m.lat, lon: m.lon, vlozeno: String::new(), zona: 0, pevne: false, posun_h: 0.0 };
        o.nastav_ted();
        o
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

    fn misto_text(&self) -> String {
        if self.misto < MISTA.len() && (MISTA[self.misto].lat - self.lat).abs() < 1e-9 && (MISTA[self.misto].lon - self.lon).abs() < 1e-9 { MISTA[self.misto].nazev.to_string() } else { "vlastní souřadnice".to_string() }
    }

    fn prevod(&self) -> Option<Prevod> {
        mistni_na_jd(self.rok, self.mes, self.den, if self.cas_znamy { self.hod } else { 12 }, if self.cas_znamy { self.min } else { 0 }, &self.pasmo())
    }

    fn ovladani(&mut self, ui: &mut egui::Ui, titul: &str, id: &str) {
        ui.heading(titul);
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
        self.misto_a_pasmo(ui, id);
    }

    /// Výběr místa (město, souřadnice) a časového pásma.
    fn misto_a_pasmo(&mut self, ui: &mut egui::Ui, id: &str) {
        ui.heading("Místo");
        let text = self.misto_text();
        egui::ComboBox::from_id_salt(("misto", id)).width(260.0).selected_text(text).show_ui(ui, |ui| {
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
            egui::ComboBox::from_id_salt(("zona", id)).width(260.0).selected_text(ZONY[self.zona]).show_ui(ui, |ui| {
                for (i, z) in ZONY.iter().enumerate() {
                    ui.selectable_value(&mut self.zona, i, *z);
                }
            });
        }
    }
}

impl App {
    fn new() -> Self {
        let oa = Osoba::new();
        let ted = Cas::ted(&oa.pasmo());
        let mut a = Self { a: oa, b: Osoba::new(), rezim: 0, dve: false, tr: ted, kal_od: Cas { hod: 0, min: 0, ..ted }, kal_mesicu: 12, kal_mesic: false, kal_rychle: true, kal: Vec::new(), kal_pozadavek: false, kal_info: String::new(), rok_rev: ted.rok, spolecna: 0, soustava: 0, zalozka: 0, pozadavek: None, stav: String::new(), vzhled: nacti_vzhled(), tmava: true };
        #[cfg(debug_assertions)]
        if let Ok(v) = std::env::var("HOROSKOP_TEST") {
            // rok,mes,den,hod,min,lat,lon,posun_h,zalozka[,dve]
            let p: Vec<f64> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if p.len() >= 9 {
                (a.a.rok, a.a.mes, a.a.den, a.a.hod, a.a.min) = (p[0] as i32, p[1] as u32, p[2] as u32, p[3] as u32, p[4] as u32);
                (a.a.lat, a.a.lon, a.a.pevne, a.a.posun_h, a.zalozka) = (p[5], p[6], true, p[7], p[8] as usize);
                if p.len() >= 10 && p[9] == 2.0 {
                    a.rezim = 2;
                    a.kal_pozadavek = true;
                } else if p.len() >= 10 && (p[9] == 3.0 || p[9] == 4.0) {
                    a.rezim = p[9] as u8;
                } else if p.len() >= 10 && (p[9] == 5.0 || p[9] == 6.0) {
                    a.rezim = 5;
                    a.spolecna = (p[9] - 5.0) as u8;
                    (a.b.rok, a.b.mes, a.b.den, a.b.hod, a.b.min) = (1990, 11, 20, 14, 30);
                    (a.b.lat, a.b.lon, a.b.pevne, a.b.posun_h) = (49.1951, 16.6068, true, 1.0);
                } else if p.len() >= 10 && p[9] > 0.0 {
                    a.rezim = 1;
                    (a.b.rok, a.b.mes, a.b.den, a.b.hod, a.b.min) = (1990, 11, 20, 14, 30);
                    (a.b.lat, a.b.lon, a.b.pevne, a.b.posun_h) = (49.1951, 16.6068, true, 1.0);
                }
            }
        }
        a
    }

    fn ovladani(&mut self, ui: &mut egui::Ui) {
        ui.heading("Režim");
        ui.horizontal_wrapped(|ui| {
            ui.radio_value(&mut self.rezim, 0, "Natál");
            ui.radio_value(&mut self.rezim, 1, "Synastrie (dvě osoby)");
            ui.radio_value(&mut self.rezim, 2, "Tranzity");
            ui.radio_value(&mut self.rezim, 3, "Solární revoluce");
            ui.radio_value(&mut self.rezim, 4, "Progrese");
            ui.radio_value(&mut self.rezim, 5, "Společná mapa páru");
        });
        if self.rezim == 5 {
            ui.horizontal(|ui| {
                ui.radio_value(&mut self.spolecna, 0, "Kompozit");
                ui.radio_value(&mut self.spolecna, 1, "Davison");
            });
        }
        self.dve = self.rezim == 1 || self.rezim == 5;
        ui.separator();
        self.a.ovladani(ui, if self.dve { "Osoba A – narození" } else { "Narození" }, "a");
        if self.dve {
            ui.separator();
            self.b.ovladani(ui, "Osoba B – narození", "b");
        }
        if self.rezim == 3 {
            ui.separator();
            ui.heading("Solární revoluce");
            ui.horizontal(|ui| {
                ui.label("Rok:");
                ui.add(egui::DragValue::new(&mut self.rok_rev).range(1801..=2200));
            });
            ui.label(egui::RichText::new("Mapa pro okamžik, kdy se Slunce vrátí na natální polohu. Místo níže je místo pobytu v tom okamžiku.").small());
            if ui.button("Místo pobytu = místo narození").clicked() {
                self.b.misto = self.a.misto;
                self.b.lat = self.a.lat;
                self.b.lon = self.a.lon;
                self.b.zona = self.a.zona;
                self.b.pevne = self.a.pevne;
                self.b.posun_h = self.a.posun_h;
            }
            self.b.misto_a_pasmo(ui, "rev");
        }
        if self.rezim == 2 || self.rezim == 4 {
            ui.separator();
            ui.heading(if self.rezim == 2 { "Tranzity pro okamžik" } else { "Progrese k datu" });
            ui.horizontal(|ui| {
                ui.label("Datum:");
                ui.add(egui::DragValue::new(&mut self.tr.den).range(1..=31).suffix("."));
                ui.add(egui::DragValue::new(&mut self.tr.mes).range(1..=12).suffix("."));
                ui.add(egui::DragValue::new(&mut self.tr.rok).range(1800..=2200));
            });
            ui.horizontal(|ui| {
                ui.label("Čas:");
                ui.add(egui::DragValue::new(&mut self.tr.hod).range(0..=23).custom_formatter(|v, _| format!("{:02}", v as i64)));
                ui.label(":");
                ui.add(egui::DragValue::new(&mut self.tr.min).range(0..=59).custom_formatter(|v, _| format!("{:02}", v as i64)));
                if ui.button("Teď").clicked() {
                    self.tr = Cas::ted(&self.a.pasmo());
                }
            });
            ui.label(egui::RichText::new("Čas se bere v časovém pásmu osoby (místa narození) výše.").small());
        }
        if self.rezim == 2 {
            ui.separator();
            ui.heading("Kalendář přesných tranzitů");
            ui.horizontal(|ui| {
                ui.label("Od:");
                ui.add(egui::DragValue::new(&mut self.kal_od.den).range(1..=31).suffix("."));
                ui.add(egui::DragValue::new(&mut self.kal_od.mes).range(1..=12).suffix("."));
                ui.add(egui::DragValue::new(&mut self.kal_od.rok).range(1800..=2200));
            });
            ui.horizontal(|ui| {
                ui.label("Délka:");
                egui::ComboBox::from_id_salt("kalmes").selected_text(format!("{} měs.", self.kal_mesicu)).show_ui(ui, |ui| {
                    for m in [1, 3, 6, 12, 24] {
                        ui.selectable_value(&mut self.kal_mesicu, m, format!("{} měs.", m));
                    }
                });
            });
            ui.checkbox(&mut self.kal_rychle, "Slunce, Merkur, Venuše, Mars");
            ui.checkbox(&mut self.kal_mesic, "Měsíc (hodně záznamů)");
            ui.label(egui::RichText::new("Jupiter až Pluto jsou vždy zahrnuty.").small());
            if ui.button("Spočítat kalendář").clicked() {
                self.kal_pozadavek = true;
            }
            if !self.kal_info.is_empty() {
                ui.add(egui::Label::new(egui::RichText::new(self.kal_info.as_str()).small()).wrap());
            }
        }
        ui.separator();
        ui.heading("Domy");
        egui::ComboBox::from_id_salt("soustava").width(260.0).selected_text(Soustava::VSE[self.soustava].nazev()).show_ui(ui, |ui| {
            for (i, s) in Soustava::VSE.iter().enumerate() {
                ui.selectable_value(&mut self.soustava, i, s.nazev());
            }
        });
        ui.separator();
        ui.heading("Vzhled");
        let mut zmena = false;
        let jmena = ["Automaticky (podle systému)", "Světlý", "Tmavý"];
        egui::ComboBox::from_id_salt("motiv").width(260.0).selected_text(jmena[self.vzhled.motiv as usize]).show_ui(ui, |ui| {
            for (i, j) in jmena.iter().enumerate() {
                if ui.selectable_value(&mut self.vzhled.motiv, i as u8, *j).changed() {
                    zmena = true;
                }
            }
        });
        ui.horizontal(|ui| {
            ui.label("Velikost:");
            if ui.button("A−").clicked() {
                self.vzhled.meritko = (self.vzhled.meritko / 1.1).clamp(MERITKO_MIN, MERITKO_MAX);
                zmena = true;
            }
            ui.label(format!("{:.0} %", self.vzhled.meritko * 100.0));
            if ui.button("A+").clicked() {
                self.vzhled.meritko = (self.vzhled.meritko * 1.1).clamp(MERITKO_MIN, MERITKO_MAX);
                zmena = true;
            }
            if ui.button("100 %").clicked() {
                self.vzhled.meritko = 1.0;
                zmena = true;
            }
        });
        ui.label(egui::RichText::new("Zvětšení jde i klávesami Ctrl a +, Ctrl a −.").small());
        if zmena {
            motiv_ctx(ui.ctx(), self.vzhled.motiv);
            ui.ctx().set_zoom_factor(self.vzhled.meritko);
            uloz_vzhled(self.vzhled);
        }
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

    fn pb(&self, i: usize) -> Color32 {
        if self.tmava { PLANETY_BARVY[i] } else { PLANETY_SVETLE[i] }
    }

    /// Společná mapa páru (kompozit nebo Davison): záhlaví, záložky a export.
    fn spolecna_ui(&mut self, ui: &mut egui::Ui, ha: &Horoskop, hb: &Horoskop, pa: Prevod, pb: Prevod) {
        let sou = Soustava::VSE[self.soustava];
        let (hs, nazev) = if self.spolecna == 0 { (kompozit(ha, hb, sou), "Kompozit") } else { (davison(ha, hb, sou), "Davison") };
        let odd = vyklad_vztahove_mapy(&hs, nazev);
        if let Some(druh) = self.pozadavek.take() {
            let pal = if self.tmava { &TMAVA } else { &SVETLA };
            let cas = |o: &Osoba| format!("{}. {}. {} {}", o.den, o.mes, o.rok, if o.cas_znamy { format!("{:02}:{:02}", o.hod, o.min) } else { "čas neznám".to_string() });
            let (y, m, d, hh, mi, _) = jd_na_mistni(hs.jd_ut, &Pasmo::Pevne(0));
            let mut datum = format!("A: {}; B: {}", cas(&self.a), cas(&self.b));
            if self.spolecna == 1 {
                datum.push_str(&format!("; střední okamžik {}. {}. {} {:02}:{:02} UT", d, m, y, hh, mi));
            }
            let za = Zahlavi {
                datum_cas: datum,
                misto: format!("A: {}; B: {}; střed {:.4}, {:.4}", self.a.misto_text(), self.b.misto_text(), hs.lat, hs.lon),
                soustava: hs.domy.as_ref().map(|x| x.soustava.nazev().to_string()).unwrap_or("bez domů".into()),
            };
            let titul = format!("Horoskop – {} (společná mapa páru)", nazev.to_lowercase());
            let zaklad = format!("{}-{}-{}", nazev.to_lowercase(), Self::znacka(&self.a), Self::znacka(&self.b));
            let (pripona, obsah) = match druh {
                0 => ("html", html_zprava_vyklad(&hs, &za, &titul, &odd)),
                1 => ("svg", svg_kolo_s(&hs, pal)),
                _ => ("txt", text_zprava_vyklad(&hs, &za, &titul, &odd)),
            };
            match uloz(&format!("{zaklad}.{pripona}"), &obsah) {
                Ok(c) => {
                    self.stav = format!("Uloženo: {}", c.display());
                    if druh == 0 && !cfg!(test) {
                        otevri(&c);
                    }
                }
                Err(e) => self.stav = format!("Uložení se nepodařilo: {e}"),
            }
        }
        for (k, pp) in [("A: ", pa), ("B: ", pb)] {
            let (y, m, d, hh, mi, _) = jd_na_mistni(pp.jd_ut, &Pasmo::Pevne(0));
            ui.label(format!("{}Světový čas {}. {}. {} {:02}:{:02}   ({}, JD {:.4})", k, d, m, y, hh, mi, text_posunu(pp.posun_min), pp.jd_ut));
        }
        ui.label(format!("{}: JD {:.4}, šířka {:.4}, délka {:.4}", nazev, hs.jd_ut, hs.lat, hs.lon));
        ui.horizontal(|ui| {
            for (i, t) in ["Kolo", "Tabulky", "Výklad"].iter().enumerate() {
                ui.selectable_value(&mut self.zalozka, i, *t);
            }
            let zn = |l: f64| ZNAMENI[znameni(l)].nazev;
            let mut s = format!("☉ {}   ☽ {}", zn(hs.telesa[0].lon), zn(hs.telesa[1].lon));
            if let Some(d) = &hs.domy {
                s.push_str(&format!("   ASC {}   MC {}", zn(d.asc), zn(d.mc)));
            }
            ui.label(s);
        });
        ui.separator();
        match self.zalozka {
            0 => self.kolo(ui, &hs, None, Druh::Mezi, ""),
            1 => self.tabulky(ui, &hs, None, Druh::Mezi),
            _ => self.vyklad_ui(ui, &odd),
        }
    }

    fn zahlavi(o: &Osoba, h: &Horoskop, posun_min: i32) -> Zahlavi {
        Zahlavi {
            datum_cas: format!("{}. {}. {} {}", o.den, o.mes, o.rok, if o.cas_znamy { format!("{:02}:{:02} ({})", o.hod, o.min, text_posunu(posun_min)) } else { "čas neznám (poledne)".to_string() }),
            misto: o.misto_text(),
            soustava: h.domy.as_ref().map(|d| d.soustava.nazev().to_string()).unwrap_or("bez domů".into()),
        }
    }

    fn znacka(o: &Osoba) -> String {
        format!("{:04}{:02}{:02}-{:02}{:02}", o.rok, o.mes, o.den, if o.cas_znamy { o.hod } else { 12 }, if o.cas_znamy { o.min } else { 0 })
    }

    fn exportuj(&mut self, h: &Horoskop, posun_min: i32, druha: Option<(&Horoskop, i32)>) {
        let Some(druh) = self.pozadavek.take() else { return };
        let za = Self::zahlavi(&self.a, h, posun_min);
        let pal = if self.tmava { &TMAVA } else { &SVETLA };
        let pasmo = self.a.pasmo();
        let (zaklad, nazev_obsah) = match druha {
            Some((ht, _)) if self.rezim == 2 => {
                let okamzik = format!("{} ({})", self.tr.text(), text_posunu((pasmo_posun(&pasmo, self.tr.rok, self.tr.mes, self.tr.den, self.tr.hod, self.tr.min)).unwrap_or(0)));
                (format!("tranzity-{}-{}", Self::znacka(&self.a), self.tr.znacka()), match druh {
                    0 => ("html", html_zprava_tranzity(h, ht, &za, &okamzik, &self.kal, &pasmo)),
                    1 => ("svg", svg_kolo_dve(h, Some(ht), Druh::Tranzit, "uvnitř: natál, vně: tranzity", pal)),
                    _ => ("txt", text_zprava_tranzity(h, ht, &za, &okamzik, &self.kal, &pasmo)),
                })
            }
            Some((sr, _)) if self.rezim == 3 => {
                let (y, m, d, hh, mi, pos) = jd_na_mistni(sr.jd_ut, &self.b.pasmo());
                let zb = Zahlavi { datum_cas: format!("{}. {}. {} {:02}:{:02} ({})", d, m, y, hh, mi, text_posunu(pos)), misto: self.b.misto_text(), soustava: za.soustava.clone() };
                let odd = vyklad_revoluce(h, sr, self.rok_rev);
                let titul = format!("Horoskop – solární revoluce {}", self.rok_rev);
                (format!("revoluce-{}-{}", Self::znacka(&self.a), self.rok_rev), match druh {
                    0 => ("html", html_zprava_pary(h, sr, Druh::Mezi, &titul, "Natál", "Revoluce", "uvnitř: natál, vně: revoluce", &za, &zb, &odd)),
                    1 => ("svg", svg_kolo_s(sr, pal)),
                    _ => ("txt", text_zprava_pary(h, sr, Druh::Mezi, &titul, "Natál", "Revoluce", &za, &zb, &odd)),
                })
            }
            Some((pr, _)) if self.rezim == 4 => {
                let jd_cil = mistni_na_jd(self.tr.rok, self.tr.mes, self.tr.den, self.tr.hod, self.tr.min, &pasmo).map(|x| x.jd_ut).unwrap_or(h.jd_ut);
                let vek = (jd_cil - h.jd_ut) / 365.2422;
                let zb = Zahlavi { datum_cas: format!("progrese k {} (věk {:.1} let)", self.tr.text(), vek), misto: za.misto.clone(), soustava: "domy natálu".into() };
                let odd = vyklad_progrese(h, pr, vek);
                (format!("progrese-{}-{}", Self::znacka(&self.a), self.tr.znacka()), match druh {
                    0 => ("html", html_zprava_pary(h, pr, Druh::Progrese, "Horoskop – sekundární progrese", "Natál", "Progrese", "uvnitř: natál, vně: progrese", &za, &zb, &odd)),
                    1 => ("svg", svg_kolo_dve(h, Some(pr), Druh::Progrese, "uvnitř: natál, vně: progrese", pal)),
                    _ => ("txt", text_zprava_pary(h, pr, Druh::Progrese, "Horoskop – sekundární progrese", "Natál", "Progrese", &za, &zb, &odd)),
                })
            }
            None => (format!("horoskop-{}", Self::znacka(&self.a)), match druh {
                0 => ("html", html_zprava(h, &za)),
                1 => ("svg", svg_kolo_s(h, pal)),
                _ => ("txt", text_zprava(h, &za)),
            }),
            Some((hb, pm)) => {
                let zb = Self::zahlavi(&self.b, hb, pm);
                (format!("synastrie-{}-{}", Self::znacka(&self.a), Self::znacka(&self.b)), match druh {
                    0 => ("html", html_zprava_dve(h, hb, &za, &zb)),
                    1 => ("svg", svg_kolo_dve(h, Some(hb), Druh::Mezi, "uvnitř: osoba A, vně: osoba B", pal)),
                    _ => ("txt", text_zprava_dve(h, hb, &za, &zb)),
                })
            }
        };
        let (pripona, obsah) = nazev_obsah;
        match uloz(&format!("{zaklad}.{pripona}"), &obsah) {
            Ok(c) => {
                self.stav = format!("Uloženo: {}", c.display());
                if druh == 0 && !cfg!(test) {
                    otevri(&c);
                }
            }
            Err(e) => self.stav = format!("Uložení se nepodařilo: {e}"),
        }
    }

    fn kolo(&self, ui: &mut egui::Ui, h: &Horoskop, druha: Option<&Horoskop>, druh: Druh, popisek: &str) {
        let (resp, p) = ui.allocate_painter(ui.available_size(), Sense::hover());
        let rect = resp.rect;
        let pal = paleta(self.tmava);
        p.rect_filled(rect, 0.0, pal.pozadi);
        let c = rect.center();
        let vnejsi = if druha.is_some() { 58.0 } else { 0.0 };
        let r = (rect.width().min(rect.height()) / 2.0 - 26.0 - vnejsi).max(50.0);
        let ref_lon = h.domy.as_ref().map(|d| d.asc).unwrap_or(0.0);
        let pos = |lon: f64, rr: f32| -> Pos2 {
            let phi = std::f64::consts::PI + (lon - ref_lon) * D2R;
            Pos2::new(c.x + rr * phi.cos() as f32, c.y - rr * phi.sin() as f32)
        };
        let jemna = pal.jemna;
        let sv = pal.znameni;
        let r_zv = r * 0.86;
        // znamení
        for s in 0..12 {
            let l0 = s as f64 * 30.0;
            let pts: Vec<Pos2> = (0..=24).map(|k| pos(l0 + 30.0 * k as f64 / 24.0, (r + r_zv) / 2.0)).collect();
            p.add(Shape::line(pts, Stroke::new(r - r_zv, pal.ziv[s % 4])));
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
        // domy osoby A
        if let Some(d) = &h.domy {
            for i in 0..12 {
                let osa = i == 0 || i == 3 || i == 6 || i == 9;
                let col = if osa { pal.zlata } else { jemna };
                p.line_segment([pos(d.cusp[i], r_as), pos(d.cusp[i], r_zv)], Stroke::new(if osa { 1.8 } else { 0.9 }, col));
                let a = d.cusp[i];
                let b = d.cusp[(i + 1) % 12];
                let mid = a + norm360(b - a) / 2.0;
                p.text(pos(mid, r * 0.45), Align2::CENTER_CENTER, format!("{}", i + 1), FontId::proportional(r * 0.045), pal.cisla);
            }
            p.text(pos(d.asc, r + 14.0), Align2::CENTER_CENTER, "ASC", FontId::proportional(r * 0.05), pal.zlata);
            p.text(pos(d.mc, r + 14.0), Align2::CENTER_CENTER, "MC", FontId::proportional(r * 0.05), pal.zlata);
            p.text(pos(d.asc + 180.0, r + 14.0), Align2::CENTER_CENTER, "DSC", FontId::proportional(r * 0.045), pal.dsc);
            p.text(pos(d.mc + 180.0, r + 14.0), Align2::CENTER_CENTER, "IC", FontId::proportional(r * 0.045), pal.dsc);
        }
        // aspekty: v natálu uvnitř mapy, u dvojice mezi oběma mapami
        let seznam: Vec<(Aspekt, f64, f64)> = match druha {
            None => h.aspekty.iter().map(|a| (*a, lon_bodu(h, a.a), lon_bodu(h, a.b))).collect(),
            Some(b) => aspekty_kola(h, b, druh),
        };
        for (a, la, lb) in &seznam {
            let barva = match a.druh {
                0 => pal.konj,
                1 | 3 => pal.harm,
                2 | 5 => pal.napj,
                _ => pal.jine,
            };
            let sila = (1.0 - a.orb / 8.0).clamp(0.25, 1.0) as f32;
            p.line_segment([pos(*la, r_as), pos(*lb, r_as)], Stroke::new(1.0 + sila, barva.gamma_multiply(sila)));
        }
        // planety s rozestupem: osoba A uvnitř prstence znamení, osoba B vně
        let kresli = |hh: &Horoskop, ven: bool| {
            let mut idx: Vec<usize> = (0..POCET_TELES).collect();
            idx.sort_by(|a, b| hh.telesa[*a].lon.partial_cmp(&hh.telesa[*b].lon).unwrap());
            let mut disp: Vec<f64> = idx.iter().map(|&i| hh.telesa[i].lon).collect();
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
                let t = &hh.telesa[i];
                let col = self.pb(i);
                let rp = r * 0.73;
                if ven {
                    p.line_segment([pos(t.lon, r), pos(t.lon, r + 8.0)], Stroke::new(1.2, col));
                    p.line_segment([pos(t.lon, r + 8.0), pos(disp[k], r + 22.0)], Stroke::new(0.5, col.gamma_multiply(0.5)));
                    p.text(pos(disp[k], r + 36.0), Align2::CENTER_CENTER, PLANETY[i].1, FontId::proportional(r * 0.08), col);
                } else {
                    p.line_segment([pos(t.lon, r_zv), pos(t.lon, r_zv - r * 0.035)], Stroke::new(1.2, col));
                    p.line_segment([pos(t.lon, r_zv - r * 0.035), pos(disp[k], rp + r * 0.07)], Stroke::new(0.5, col.gamma_multiply(0.5)));
                    p.text(pos(disp[k], rp), Align2::CENTER_CENTER, PLANETY[i].1, FontId::proportional(r * 0.08), col);
                }
                let (s, _) = stupne_minuty(t.lon);
                let r_txt = if i < 10 && t.rychlost < 0.0 { format!("{}°R", s) } else { format!("{}°", s) };
                let rt = if ven { r + 56.0 } else { rp - r * 0.075 };
                p.text(pos(disp[k], rt), Align2::CENTER_CENTER, r_txt, FontId::proportional(r * 0.04), col.gamma_multiply(0.85));
            }
        };
        kresli(h, false);
        if let Some(b) = druha {
            kresli(b, true);
        }
        // popisek
        let mut pop = format!("{}{}", Soustava::VSE[self.soustava].nazev(), if h.domy.as_ref().map(|d| d.nahrazeno).unwrap_or(false) { " (nahrazeno Porphyriem)" } else { "" });
        if druha.is_some() {
            pop.push_str(&format!("   –   {}", popisek));
        }
        p.text(Pos2::new(rect.left() + 10.0, rect.bottom() - 10.0), Align2::LEFT_BOTTOM, pop, FontId::proportional(13.0), pal.popisek);
    }

    fn tabulky_osoby(&self, ui: &mut egui::Ui, h: &Horoskop, predpona: &str, id: &str) {
        // kompozit nemá rychlosti planet, tedy ani zpětný chod ani „blíží se“
        let bez_rychlosti = h.telesa.iter().all(|t| t.rychlost == 0.0);
        {
            ui.heading(format!("{predpona}Planety"));
            egui::Grid::new((id, "pl")).striped(true).num_columns(5).spacing([18.0, 4.0]).show(ui, |ui| {
                for t in ["Těleso", "Poloha", "Znamení", "Dům", "Rychlost (°/den)"] {
                    ui.strong(t);
                }
                ui.end_row();
                for i in 0..POCET_TELES {
                    let t = &h.telesa[i];
                    ui.colored_label(self.pb(i), format!("{} {}", PLANETY[i].1, PLANETY[i].0));
                    ui.label(text_polohy(t.lon));
                    ui.label(ZNAMENI[znameni(t.lon)].nazev);
                    ui.label(cislo_domu(h, t.lon).map(|d| d.to_string()).unwrap_or("–".into()));
                    ui.label(if bez_rychlosti { "–".to_string() } else { format!("{:+.3}{}", t.rychlost, if i < 10 && t.rychlost < 0.0 { "  R" } else { "" }) });
                    ui.end_row();
                }
            });
            if let Some(d) = &h.domy {
                ui.add_space(10.0);
                ui.heading(format!("{predpona}Domy – {}", d.soustava.nazev()));
                egui::Grid::new((id, "dm")).striped(true).num_columns(3).spacing([18.0, 4.0]).show(ui, |ui| {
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
            ui.heading(format!("{predpona}Aspekty"));
            egui::Grid::new((id, "as")).striped(true).num_columns(4).spacing([18.0, 4.0]).show(ui, |ui| {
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
                    ui.label(format!("{:.2}°{}", a.orb, if a.a < 10 && a.b < 10 && !bez_rychlosti { if a.blizi { "  blíží se" } else { "  vzdaluje se" } } else { "" }));
                    ui.end_row();
                }
            });
        }
    }

    fn tabulky(&self, ui: &mut egui::Ui, h: &Horoskop, druha: Option<&Horoskop>, druh: Druh) {
        let (na, nb) = match self.rezim {
            3 => ("Natál", "Revoluce"),
            _ => ("Osoba A", "Osoba B"),
        };
        let vnejsi = if druh == Druh::Progrese { "Progrese" } else { "Tranzit" };
        egui::ScrollArea::vertical().show(ui, |ui| match druha {
            None => self.tabulky_osoby(ui, h, "", "a"),
            Some(tr) if druh != Druh::Mezi => {
                ui.heading(format!("Aspekty: {} k natálu", vnejsi.to_lowercase()));
                egui::Grid::new("at").striped(true).num_columns(4).spacing([18.0, 4.0]).show(ui, |ui| {
                    for t in [vnejsi, "Aspekt", "Natální bod", "Odchylka"] {
                        ui.strong(t);
                    }
                    ui.end_row();
                    let mut v: Vec<Aspekt> = aspekty_kola(h, tr, druh).into_iter().map(|x| x.0).collect();
                    v.sort_by(|x, y| x.orb.partial_cmp(&y.orb).unwrap());
                    for a in v {
                        ui.colored_label(self.pb(a.a), format!("{} {}", PLANETY[a.a].1, PLANETY[a.a].0));
                        ui.label(format!("{} {}", ASPEKT_GLYF[a.druh], ASPEKTY[a.druh].nazev));
                        ui.label(nazev_bodu_aspektu(a.b));
                        ui.label(format!("{:.2}°  {}", a.orb, if a.blizi { "blíží se" } else { "vzdaluje se" }));
                        ui.end_row();
                    }
                });
                ui.add_space(12.0);
                ui.heading(if druh == Druh::Progrese { "Progresivní planety" } else { "Tranzitní planety" });
                egui::Grid::new("tp").striped(true).num_columns(5).spacing([18.0, 4.0]).show(ui, |ui| {
                    for t in ["Těleso", "Poloha", "Znamení", "Natální dům", "Rychlost (°/den)"] {
                        ui.strong(t);
                    }
                    ui.end_row();
                    for i in 0..10 {
                        let t = &tr.telesa[i];
                        ui.colored_label(self.pb(i), format!("{} {}", PLANETY[i].1, PLANETY[i].0));
                        ui.label(text_polohy(t.lon));
                        ui.label(ZNAMENI[znameni(t.lon)].nazev);
                        ui.label(cislo_domu(h, t.lon).map(|d| d.to_string()).unwrap_or("–".into()));
                        ui.label(format!("{:+.3}{}", t.rychlost, if t.rychlost < 0.0 { "  R" } else { "" }));
                        ui.end_row();
                    }
                });
                ui.add_space(12.0);
                self.tabulky_osoby(ui, h, "Natál – ", "a");
            }
            Some(b) => {
                ui.heading(format!("Aspekty mezi mapami ({} × {})", na, nb));
                egui::Grid::new("ab").striped(true).num_columns(4).spacing([18.0, 4.0]).show(ui, |ui| {
                    for t in [na, "Aspekt", nb, "Odchylka"] {
                        ui.strong(t);
                    }
                    ui.end_row();
                    let mut v = planety::vztahy::aspekty_mezi(h, b);
                    v.sort_by(|x, y| x.orb.partial_cmp(&y.orb).unwrap());
                    for a in v {
                        ui.label(nazev_bodu_aspektu(a.a));
                        ui.label(format!("{} {}", ASPEKT_GLYF[a.druh], ASPEKTY[a.druh].nazev));
                        ui.label(nazev_bodu_aspektu(a.b));
                        ui.label(format!("{:.2}°", a.orb));
                        ui.end_row();
                    }
                });
                ui.add_space(12.0);
                self.tabulky_osoby(ui, h, &format!("{na} – "), "a");
                ui.add_space(12.0);
                self.tabulky_osoby(ui, b, &format!("{nb} – "), "b");
            }
        });
    }

    fn kalendar_ui(&self, ui: &mut egui::Ui) {
        if self.kal.is_empty() {
            ui.label(if self.kal_info.is_empty() { "Kalendář zatím není spočítán. Nastav období vlevo a stiskni „Spočítat kalendář“." } else { self.kal_info.as_str() });
            return;
        }
        ui.label(&self.kal_info);
        let pasmo = self.a.pasmo();
        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::Grid::new("kal").striped(true).num_columns(5).spacing([18.0, 4.0]).show(ui, |ui| {
                for t in ["Datum a čas", "Tranzit", "Aspekt", "Natální bod", "Poznámka"] {
                    ui.strong(t);
                }
                ui.end_row();
                for u in &self.kal {
                    let (y, m, d, hh, mi, _) = jd_na_mistni(u.jd_ut, &pasmo);
                    ui.label(format!("{}. {}. {} {:02}:{:02}", d, m, y, hh, mi));
                    ui.colored_label(self.pb(u.planeta), format!("{} {}", PLANETY[u.planeta].1, PLANETY[u.planeta].0));
                    ui.label(format!("{} {}", ASPEKT_GLYF[u.druh], ASPEKTY[u.druh].nazev));
                    ui.label(nazev_bodu_aspektu(u.bod));
                    let mut p = Vec::new();
                    if u.zpetny {
                        p.push("zpětný".to_string());
                    }
                    if u.pruchod.1 > 1 {
                        p.push(format!("průchod {}/{}", u.pruchod.0, u.pruchod.1));
                    }
                    ui.label(p.join(", "));
                    ui.end_row();
                }
            });
        });
    }

    fn vyklad_ui(&self, ui: &mut egui::Ui, v: &[Oddil]) {
        if ui.button("Kopírovat výklad do schránky").clicked() {
            let mut s = String::new();
            for o in v {
                s.push_str(&format!("{}\n", o.nadpis.to_uppercase()));
                for r in &o.radky {
                    s.push_str(&format!("- {}\n", r));
                }
                s.push('\n');
            }
            ui.ctx().copy_text(s);
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            for o in v {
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
        self.tmava = ui.visuals().dark_mode;
        let z = ui.ctx().zoom_factor();
        if (z - self.vzhled.meritko).abs() > 0.005 {
            // změna klávesami Ctrl +/−
            self.vzhled.meritko = z.clamp(MERITKO_MIN, MERITKO_MAX);
            if (z - self.vzhled.meritko).abs() > 0.005 {
                ui.ctx().set_zoom_factor(self.vzhled.meritko);
            }
            uloz_vzhled(self.vzhled);
        }
        egui::Panel::left("vstup").default_size(300.0).show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| self.ovladani(ui));
        });
        let max_zalozka = match self.rezim {
            1 => 4,
            2 | 3 => 3,
            _ => 2,
        };
        self.zalozka = self.zalozka.min(max_zalozka);
        let pa = self.a.prevod();
        let pb = if self.dve { self.b.prevod() } else { None };
        let ptr = if self.rezim == 2 || self.rezim == 4 { mistni_na_jd(self.tr.rok, self.tr.mes, self.tr.den, self.tr.hod, self.tr.min, &self.a.pasmo()) } else { None };
        egui::CentralPanel::default().show(ui, |ui| {
            let Some(p) = pa else {
                ui.colored_label(Color32::from_rgb(240, 120, 100), "Neplatné datum nebo čas osoby A.");
                return;
            };
            if self.dve && pb.is_none() {
                ui.colored_label(Color32::from_rgb(240, 120, 100), "Neplatné datum nebo čas osoby B.");
                return;
            }
            if (self.rezim == 2 || self.rezim == 4) && ptr.is_none() {
                ui.colored_label(Color32::from_rgb(240, 120, 100), "Neplatné datum nebo čas tranzitů.");
                return;
            }
            let sou = Soustava::VSE[self.soustava];
            let h = spocti(p.jd_ut, self.a.lat, self.a.lon, sou, self.a.cas_znamy);
            // druhá mapa: osoba B (synastrie) nebo okamžik tranzitů
            let (hb, pd) = match (self.rezim, pb, ptr) {
                (1 | 5, Some(q), _) => (Some(spocti(q.jd_ut, self.b.lat, self.b.lon, sou, self.b.cas_znamy)), Some(q)),
                (2, _, Some(q)) => (Some(spocti(q.jd_ut, self.a.lat, self.a.lon, sou, false)), Some(q)),
                (3, _, _) => {
                    let jd = solar_jd(&h, self.rok_rev);
                    let (_, _, _, _, _, pos) = jd_na_mistni(jd, &self.b.pasmo());
                    (Some(spocti(jd, self.b.lat, self.b.lon, sou, true)), Some(Prevod { jd_ut: jd, posun_min: pos, posunuto: false }))
                }
                (4, _, Some(q)) => {
                    let jd = progresni_jd(&h, q.jd_ut);
                    (Some(spocti(jd, self.a.lat, self.a.lon, sou, false)), Some(Prevod { jd_ut: jd, posun_min: 0, posunuto: false }))
                }
                _ => (None, None),
            };
            if self.rezim == 5 {
                self.spolecna_ui(ui, &h, hb.as_ref().unwrap(), p, pd.unwrap());
                return;
            }
            if self.kal_pozadavek {
                self.kal_pozadavek = false;
                let (r, m, d) = (self.kal_od.rok, self.kal_od.mes, self.kal_od.den);
                let (r2, m2, d2) = pricti_mesice(r, m, d, self.kal_mesicu);
                match (mistni_na_jd(r, m, d, 0, 0, &self.a.pasmo()), mistni_na_jd(r2, m2, d2, 0, 0, &self.a.pasmo())) {
                    (Some(x), Some(y)) => {
                        self.kal = planety::tranzity::kalendar(&h, x.jd_ut, y.jd_ut, &Moznosti { mesic: self.kal_mesic, rychle: self.kal_rychle });
                        self.kal_info = format!("Kalendář od {}. {}. {} do {}. {}. {}: {} tranzitů. Data jsou v časovém pásmu osoby; přesnost řádově hodiny až den (u pomalých planet).", d, m, r, d2, m2, r2, self.kal.len());
                    }
                    _ => {
                        self.kal.clear();
                        self.kal_info = "Neplatné datum kalendáře.".into();
                    }
                }
            }
            self.exportuj(&h, p.posun_min, hb.as_ref().zip(pd).map(|(x, q)| (x, q.posun_min)));
            let mut hlavicky: Vec<(String, Prevod)> = vec![(if self.dve { "A: ".into() } else if self.rezim >= 2 { "Natál: ".into() } else { String::new() }, p)];
            if let Some(q) = pd {
                hlavicky.push((match self.rezim {
                    1 => "B: ",
                    2 => "Tranzity: ",
                    3 => "Revoluce: ",
                    _ => "Progresivní okamžik: ",
                }.into(), q));
            }
            for (k, pp) in &hlavicky {
                let (y, m, d, hh, mi, _) = jd_na_mistni(pp.jd_ut, &Pasmo::Pevne(0));
                ui.horizontal(|ui| {
                    ui.label(format!("{}Světový čas {}. {}. {} {:02}:{:02}   ({}, JD {:.4})", k, d, m, y, hh, mi, text_posunu(pp.posun_min), pp.jd_ut));
                    if pp.posunuto {
                        ui.colored_label(Color32::from_rgb(230, 170, 90), "Zadaný čas v tento den neexistoval (přechod na letní čas), použit o hodinu později.");
                    }
                });
            }
            ui.horizontal(|ui| {
                let jmena: &[&str] = match self.rezim {
                    1 => &["Kolo", "Tabulky", "Výklad vztahu", "Výklad A", "Výklad B"],
                    2 => &["Kolo", "Tabulky", "Kalendář", "Výklad"],
                    3 => &["Kolo revoluce", "Natál × revoluce", "Tabulky", "Výklad"],
                    _ => &["Kolo", "Tabulky", "Výklad"],
                };
                for (i, t) in jmena.iter().enumerate() {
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
            match (self.rezim, self.zalozka) {
                (1, 0) => self.kolo(ui, &h, hb.as_ref(), Druh::Mezi, "uvnitř: osoba A (její domy), vně: osoba B"),
                (2, 0) => self.kolo(ui, &h, hb.as_ref(), Druh::Tranzit, "uvnitř: natál (domy), vně: tranzity"),
                (3, 0) => self.kolo(ui, hb.as_ref().unwrap(), None, Druh::Mezi, ""),
                (3, 1) => self.kolo(ui, &h, hb.as_ref(), Druh::Mezi, "uvnitř: natál (domy), vně: revoluce"),
                (4, 0) => self.kolo(ui, &h, hb.as_ref(), Druh::Progrese, "uvnitř: natál (domy), vně: progrese"),
                (_, 0) => self.kolo(ui, &h, None, Druh::Mezi, ""),
                (1, 1) | (4, 1) | (2, 1) => self.tabulky(ui, &h, hb.as_ref(), match self.rezim { 2 => Druh::Tranzit, 4 => Druh::Progrese, _ => Druh::Mezi }),
                (3, 2) => self.tabulky(ui, &h, hb.as_ref(), Druh::Mezi),
                (_, 1) => self.tabulky(ui, &h, None, Druh::Mezi),
                (1, 2) => self.vyklad_ui(ui, &planety::vztahy::vyklad_synastrie(&h, hb.as_ref().unwrap())),
                (1, 3) => self.vyklad_ui(ui, &vyklad(&h)),
                (1, _) => self.vyklad_ui(ui, &vyklad(hb.as_ref().unwrap())),
                (2, 2) => self.kalendar_ui(ui),
                (2, _) => self.vyklad_ui(ui, &planety::tranzity::vyklad_tranzitu(&h, hb.as_ref().unwrap())),
                (3, _) => self.vyklad_ui(ui, &vyklad_revoluce(&h, hb.as_ref().unwrap(), self.rok_rev)),
                (4, _) => {
                    let vek = (ptr.map(|x| x.jd_ut).unwrap_or(h.jd_ut) - h.jd_ut) / 365.2422;
                    self.vyklad_ui(ui, &vyklad_progrese(&h, hb.as_ref().unwrap(), vek))
                }
                _ => self.vyklad_ui(ui, &vyklad(&h)),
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
            let app = App::new();
            motiv_ctx(&cc.egui_ctx, app.vzhled.motiv);
            cc.egui_ctx.set_zoom_factor(app.vzhled.meritko);
            nastav_pismo(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pricitani_mesicu() {
        assert_eq!(pricti_mesice(2026, 12, 5, 1), (2027, 1, 5));
        assert_eq!(pricti_mesice(2026, 1, 31, 1), (2026, 2, 28));
        assert_eq!(pricti_mesice(2026, 3, 15, 24), (2028, 3, 15));
    }

    #[test]
    fn vzhled_cteni() {
        assert_eq!(parsuj_vzhled(""), Vzhled { motiv: 0, meritko: 1.0 });
        assert_eq!(parsuj_vzhled("motiv=2\nmeritko=1.5\n"), Vzhled { motiv: 2, meritko: 1.5 });
        assert_eq!(parsuj_vzhled("motiv=9\nmeritko=99\n"), Vzhled { motiv: 0, meritko: MERITKO_MAX });
        assert_eq!(parsuj_vzhled("meritko=0,1").meritko, MERITKO_MIN);
        assert_eq!(parsuj_vzhled("nesmysl\nmeritko=abc").meritko, 1.0);
        assert_ne!(paleta(true).pozadi, paleta(false).pozadi);
    }

    #[test]
    fn export_do_souboru() {
        let dir = std::env::temp_dir().join(format!("horoskop-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        unsafe {
            std::env::set_var("USERPROFILE", &dir);
            std::env::set_var("HOME", &dir);
        }
        let mut a = App::new();
        let p = mistni_na_jd(1990, 5, 5, 10, 0, &a.a.pasmo()).unwrap();
        let h = planety::vyklad::spocti(p.jd_ut, a.a.lat, a.a.lon, Soustava::Placidus, true);
        for k in 0..3u8 {
            a.pozadavek = Some(k);
            a.exportuj(&h, p.posun_min, None);
            assert!(a.stav.starts_with("Uloženo"), "{}", a.stav);
        }
        let hb = planety::vyklad::spocti(p.jd_ut + 400.0, 49.2, 16.6, Soustava::Placidus, true);
        for k in 0..3u8 {
            a.pozadavek = Some(k);
            a.exportuj(&h, p.posun_min, Some((&hb, 60)));
            assert!(a.stav.starts_with("Uloženo"), "{}", a.stav);
        }
        let ht = planety::vyklad::spocti(p.jd_ut + 9000.0, a.a.lat, a.a.lon, Soustava::Placidus, false);
        a.rezim = 2;
        for k in 0..3u8 {
            a.pozadavek = Some(k);
            a.exportuj(&h, p.posun_min, Some((&ht, 60)));
            assert!(a.stav.starts_with("Uloženo"), "{}", a.stav);
        }
        // revoluce a progrese: druhá mapa se předává jako u tranzitů
        for rez in [3u8, 4u8] {
            a.rezim = rez;
            let druha = planety::vyklad::spocti(p.jd_ut + 12000.0, a.a.lat, a.a.lon, Soustava::Placidus, rez == 3);
            for k in 0..3u8 {
                a.pozadavek = Some(k);
                a.exportuj(&h, p.posun_min, Some((&druha, 60)));
                assert!(a.stav.starts_with("Uloženo"), "{}", a.stav);
            }
        }
        let slozka = dir.join("Horoskopy");
        let mut n: Vec<String> = std::fs::read_dir(&slozka).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().to_string()).collect();
        n.sort();
        assert_eq!(n.len(), 15, "{:?}", n);
        assert!(n.iter().any(|x| x.starts_with("revoluce-") && x.ends_with(".html")) && n.iter().any(|x| x.starts_with("progrese-")));
        assert!(n.iter().any(|x| x.starts_with("tranzity-") && x.ends_with(".txt")));
        assert!(n.iter().any(|x| x.starts_with("synastrie-") && x.ends_with(".html")));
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
