//! Export horoskopu: kolo jako SVG, kompletní zpráva jako HTML (jde vytisknout do PDF) a textový výklad.

use crate::astro::D2R;
use crate::horoskop::*;
use crate::texty::*;
use crate::tranzity::{aspekty_kola, lon_bodu, Druh};
use crate::vyklad::*;

/// Barvy kola pro SVG (tmavé pozadí na obrazovku, světlé na tisk).
pub struct Paleta {
    pub pozadi: &'static str,
    pub jemna: &'static str,
    pub znameni: &'static str,
    pub zlata: &'static str,
    pub dsc: &'static str,
    pub cisla: &'static str,
    pub ziv: [&'static str; 4],
    pub planety: [&'static str; 11],
    pub asp: [&'static str; 6],
}

pub const TMAVA: Paleta = Paleta {
    pozadi: "#0c101e",
    jemna: "#46527a",
    znameni: "#aab8dc",
    zlata: "#e6c86e",
    dsc: "#968c64",
    cisla: "#7886aa",
    ziv: ["rgba(190,70,50,.28)", "rgba(60,140,70,.28)", "rgba(190,170,50,.26)", "rgba(60,100,200,.30)"],
    planety: ["#ffd65a", "#dce2f0", "#bebec8", "#ffa0c8", "#f06450", "#f0b46e", "#c8be8c", "#78dce6", "#788cff", "#be82dc", "#a0c8a0"],
    asp: ["#c8c878", "#5aa0f0", "#e65050", "#5aa0f0", "#aa78d2", "#e65050"],
};

pub const SVETLA: Paleta = Paleta {
    pozadi: "#fbfaf5",
    jemna: "#9aa3c0",
    znameni: "#3c4668",
    zlata: "#a67c10",
    dsc: "#8a7a50",
    cisla: "#6c7694",
    ziv: ["rgba(200,80,60,.20)", "rgba(70,150,80,.20)", "rgba(200,170,40,.22)", "rgba(70,110,210,.20)"],
    planety: ["#c98a00", "#5a6580", "#6b6b78", "#d0508c", "#c8402e", "#c07a20", "#7a7040", "#1a9aa8", "#3f52d0", "#8a45b0", "#4f8a4f"],
    asp: ["#9a8a20", "#2f78d0", "#d03838", "#2f78d0", "#8a4fb8", "#d03838"],
};

const VS: &str = "\u{FE0E}";

/// Popis narození do záhlaví zprávy.
pub struct Zahlavi {
    pub datum_cas: String,
    pub misto: String,
    pub soustava: String,
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Kolo horoskopu jako samostatný SVG dokument.
pub fn svg_kolo(h: &Horoskop) -> String {
    svg_kolo_s(h, &TMAVA)
}

/// Kolo horoskopu v zadané paletě.
pub fn svg_kolo_s(h: &Horoskop, pal: &Paleta) -> String {
    svg_kolo_dve(h, None, Druh::Mezi, "", pal)
}

/// Kolo horoskopu osoby A; s druhou osobou B vznikne dvojité kolo (A uvnitř, B vně) s aspekty mezi mapami.
pub fn svg_kolo_dve(h: &Horoskop, druha: Option<&Horoskop>, druh: Druh, popisek: &str, pal: &Paleta) -> String {
    let (s, cx, cy) = (760.0_f64, 380.0_f64, 380.0_f64);
    let r = s / 2.0 - 34.0 - if druha.is_some() { 56.0 } else { 0.0 };
    let rz = r * 0.86;
    let ra = r * 0.38;
    let refl = h.domy.as_ref().map(|d| d.asc).unwrap_or(0.0);
    let p = |l: f64, rr: f64| -> (f64, f64) {
        let f = std::f64::consts::PI + (l - refl) * D2R;
        (cx + rr * f.cos(), cy - rr * f.sin())
    };
    let (jem, sv, zl) = (pal.jemna, pal.znameni, pal.zlata);
    let bg = pal.pozadi;
    let mut o = String::new();
    o.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {s} {s}\" width=\"{s}\" height=\"{s}\" font-family=\"'DejaVu Sans','Segoe UI Symbol','Noto Sans Symbols','Noto Sans Symbols 2',sans-serif\">\n"
    ));
    o.push_str(&format!("<rect width=\"{s}\" height=\"{s}\" rx=\"12\" fill=\"{bg}\"/>\n"));
    for k in 0..12 {
        let (l0, l1) = (k as f64 * 30.0, k as f64 * 30.0 + 30.0);
        let (a, b, c, d) = (p(l0, r), p(l1, r), p(l1, rz), p(l0, rz));
        o.push_str(&format!(
            "<path d=\"M{:.1} {:.1} A{r:.1} {r:.1} 0 0 0 {:.1} {:.1} L{:.1} {:.1} A{rz:.1} {rz:.1} 0 0 1 {:.1} {:.1} Z\" fill=\"{}\" stroke=\"{jem}\" stroke-width=\"1\"/>\n",
            a.0, a.1, b.0, b.1, c.0, c.1, d.0, d.1, pal.ziv[k % 4]
        ));
        let g = p(l0 + 15.0, (r + rz) / 2.0);
        o.push_str(&format!("<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"central\" font-size=\"{:.1}\" fill=\"{sv}\">{}{VS}</text>\n", g.0, g.1, r * 0.075, ZNAMENI[k].glyf));
    }
    for k in 0..360 {
        let dl = if k % 10 == 0 { 0.03 } else if k % 5 == 0 { 0.02 } else { 0.01 };
        let (a, b) = (p(k as f64, rz), p(k as f64, rz - r * dl));
        o.push_str(&format!("<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{jem}\" stroke-width=\".6\"/>", a.0, a.1, b.0, b.1));
    }
    o.push_str(&format!("\n<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{ra:.1}\" fill=\"none\" stroke=\"{jem}\"/>\n"));
    if let Some(d) = &h.domy {
        for i in 0..12 {
            let osa = i % 3 == 0;
            let (a, b) = (p(d.cusp[i], ra), p(d.cusp[i], rz));
            o.push_str(&format!("<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"{}\"/>\n", a.0, a.1, b.0, b.1, if osa { zl } else { jem }, if osa { 1.8 } else { 0.9 }));
            let mid = d.cusp[i] + norm360(d.cusp[(i + 1) % 12] - d.cusp[i]) / 2.0;
            let q = p(mid, r * 0.45);
            o.push_str(&format!("<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"central\" font-size=\"{:.1}\" fill=\"{}\">{}</text>\n", q.0, q.1, r * 0.045, pal.cisla, i + 1));
        }
        for (l, t, c, k) in [(d.asc, "ASC", zl, 0.05), (d.mc, "MC", zl, 0.05), (d.asc + 180.0, "DSC", pal.dsc, 0.045), (d.mc + 180.0, "IC", pal.dsc, 0.045)] {
            let q = p(l, r + 16.0);
            o.push_str(&format!("<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"central\" font-size=\"{:.1}\" fill=\"{c}\">{t}</text>\n", q.0, q.1, r * k));
        }
    }
    let cizi = |x: &mut String, a: &Aspekt, la: f64, lb: f64| {
        let sila = (1.0 - a.orb / 8.0).clamp(0.25, 1.0);
        let (u, v) = (p(la, ra), p(lb, ra));
        x.push_str(&format!("<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-opacity=\"{:.2}\" stroke-width=\"{:.2}\"/>\n", u.0, u.1, v.0, v.1, pal.asp[a.druh], sila, 1.0 + sila));
    };
    match druha {
        None => {
            for a in &h.aspekty {
                cizi(&mut o, a, lon_bodu(h, a.a), lon_bodu(h, a.b));
            }
        }
        Some(b) => {
            for (a, la, lb) in &aspekty_kola(h, b, druh) {
                cizi(&mut o, a, *la, *lb);
            }
        }
    }
    // planety: osoba A uvnitř prstence znamení, osoba B vně
    let planety = |x: &mut String, hh: &Horoskop, vnejsi: bool| {
        let mut idx: Vec<usize> = (0..POCET_TELES).collect();
        idx.sort_by(|a, b| hh.telesa[*a].lon.partial_cmp(&hh.telesa[*b].lon).unwrap());
        let mut disp: Vec<f64> = idx.iter().map(|&i| hh.telesa[i].lon).collect();
        for _ in 0..80 {
            for k in 0..disp.len() {
                let n = (k + 1) % disp.len();
                let d = norm360(disp[n] - disp[k]);
                if d < 8.0 {
                    let y = (8.0 - d) / 2.0;
                    disp[k] = norm360(disp[k] - y);
                    disp[n] = norm360(disp[n] + y);
                }
            }
        }
        for (k, &i) in idx.iter().enumerate() {
            let t = &hh.telesa[i];
            let col = pal.planety[i];
            let (a, b, g, q) = if vnejsi {
                (p(t.lon, r), p(t.lon, r + 8.0), p(disp[k], r + 36.0), p(disp[k], r + 56.0))
            } else {
                (p(t.lon, rz), p(t.lon, rz - r * 0.035), p(disp[k], r * 0.73), p(disp[k], r * 0.73 - r * 0.075))
            };
            let c = if vnejsi { p(disp[k], r + 22.0) } else { p(disp[k], r * 0.73 + r * 0.07) };
            x.push_str(&format!("<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{col}\" stroke-width=\"1.2\"/>\n", a.0, a.1, b.0, b.1));
            x.push_str(&format!("<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{col}\" stroke-opacity=\".5\" stroke-width=\".6\"/>\n", b.0, b.1, c.0, c.1));
            x.push_str(&format!("<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"central\" font-size=\"{:.1}\" fill=\"{col}\">{}{VS}</text>\n", g.0, g.1, r * 0.08, PLANETY[i].1));
            let (st, _) = stupne_minuty(t.lon);
            x.push_str(&format!("<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"central\" font-size=\"{:.1}\" fill=\"{col}\" fill-opacity=\".85\">{}°{}</text>\n", q.0, q.1, r * 0.04, st, if i < 10 && t.rychlost < 0.0 { "R" } else { "" }));
        }
    };
    planety(&mut o, h, false);
    if let Some(b) = druha {
        planety(&mut o, b, true);
        if !popisek.is_empty() {
            o.push_str(&format!("<text x=\"14\" y=\"{:.0}\" font-size=\"13\" fill=\"{}\">{}</text>\n", s - 14.0, pal.cisla, esc(popisek)));
        }
    }
    o.push_str("</svg>\n");
    o
}

/// Textová zpráva: záhlaví, polohy, domy, aspekty a výklad.
pub fn text_zprava(h: &Horoskop, z: &Zahlavi) -> String {
    text_zprava_vyklad(h, z, "Horoskop – natální mapa", &vyklad(h))
}

/// Textová zpráva jedné mapy s libovolným výkladem (např. společná mapa páru). Pole `z` se vypíše jako řádky Datum, Místo a Domy.
pub fn text_zprava_vyklad(h: &Horoskop, z: &Zahlavi, titul: &str, oddily: &[Oddil]) -> String {
    let mut s = format!("{}\n{}: {}\nMísto: {} ({:.4}, {:.4})\nDomy: {}\n\nPOLOHY\n", titul.to_uppercase(), if titul.contains("natální") { "Narození" } else { "Údaje" }, z.datum_cas, z.misto, h.lat, h.lon, z.soustava);
    for i in 0..POCET_TELES {
        let t = &h.telesa[i];
        s.push_str(&format!("{:<14} {}  {}{}\n", PLANETY[i].0, text_polohy(t.lon), ZNAMENI[znameni(t.lon)].nazev, if i < 10 && t.rychlost < 0.0 { "  (zpětný)" } else { "" }));
    }
    if let Some(d) = &h.domy {
        s.push_str("\nDOMY\n");
        for i in 0..12 {
            s.push_str(&format!("{:>2}. dům  {}  {}\n", i + 1, text_polohy(d.cusp[i]), ZNAMENI[znameni(d.cusp[i])].nazev));
        }
    }
    s.push('\n');
    for o in oddily {
        s.push_str(&format!("{}\n", o.nadpis.to_uppercase()));
        for r in &o.radky {
            s.push_str(&format!("- {}\n", r));
        }
        s.push('\n');
    }
    s
}

/// Samostatná HTML zpráva (kolo, tabulky, výklad). V prohlížeči ji lze vytisknout nebo uložit jako PDF.
pub fn html_zprava(h: &Horoskop, z: &Zahlavi) -> String {
    html_zprava_vyklad(h, z, "Horoskop – natální mapa", &vyklad(h))
}

/// HTML zpráva jedné mapy s libovolným výkladem (např. společná mapa páru).
pub fn html_zprava_vyklad(h: &Horoskop, z: &Zahlavi, titul: &str, oddily: &[Oddil]) -> String {
    // symbol znamení jako text, ne jako barevné emoji
    let pol = |l: f64| format!("{}{VS}", text_polohy(l));
    // kompozit nemá rychlosti planet, tedy ani zpětný chod ani „blíží se“
    let bez_rychlosti = h.telesa.iter().all(|t| t.rychlost == 0.0);
    let mut o = String::new();
    o.push_str(&format!("<!DOCTYPE html>\n<html lang=\"cs\"><head><meta charset=\"utf-8\"><title>{}</title>\n<style>\n", esc(titul)));
    o.push_str("body{font:14px/1.45 system-ui,'Segoe UI',Roboto,sans-serif;max-width:820px;margin:24px auto;padding:0 16px;color:#1d2438}\n");
    o.push_str("h1{font-size:22px;margin:0 0 4px}h2{font-size:16px;margin:22px 0 6px;border-bottom:1px solid #ccd3e6;padding-bottom:3px}\n");
    o.push_str("table{border-collapse:collapse;width:100%}th,td{text-align:left;padding:3px 12px 3px 4px;border-bottom:1px solid #e2e6f2}th{color:#55648f}\n");
    o.push_str(".meta{color:#55648f}svg{width:100%;height:auto;display:block;margin:12px auto;max-width:720px}.pozn{font-size:12px;color:#7a86a8;margin-top:20px}\n");
    o.push_str("@media print{svg{max-width:640px;break-inside:avoid}h2{break-after:avoid}}\n</style></head><body>\n");
    o.push_str(&format!("<h1>{}</h1>\n", esc(titul)));
    o.push_str(&format!("<div class=\"meta\">{}: {} &middot; místo: {} ({:.4}, {:.4}) &middot; domy: {}</div>\n", if titul.contains("natální") { "Narození" } else { "Údaje" }, esc(&z.datum_cas), esc(&z.misto), h.lat, h.lon, esc(&z.soustava)));
    o.push_str(&svg_kolo_s(h, &SVETLA));
    o.push_str("<h2>Planety</h2><table><tr><th>Těleso</th><th>Poloha</th><th>Znamení</th><th>Dům</th><th>Rychlost (°/den)</th></tr>\n");
    for i in 0..POCET_TELES {
        let t = &h.telesa[i];
        o.push_str(&format!(
            "<tr><td>{}{VS} {}</td><td>{}</td><td>{}</td><td>{}</td><td>{:+.3}{}</td></tr>\n",
            PLANETY[i].1,
            PLANETY[i].0,
            pol(t.lon),
            ZNAMENI[znameni(t.lon)].nazev,
            cislo_domu(h, t.lon).map(|d| d.to_string()).unwrap_or("–".into()),
            if bez_rychlosti { "–".to_string() } else { format!("{:+.3}", t.rychlost) },
            if !bez_rychlosti && i < 10 && t.rychlost < 0.0 { "  R" } else { "" }
        ));
    }
    o.push_str("</table>\n");
    if let Some(d) = &h.domy {
        o.push_str(&format!("<h2>Domy – {}</h2><table><tr><th>Dům</th><th>Počátek</th><th>Znamení</th></tr>\n", d.soustava.nazev()));
        for i in 0..12 {
            o.push_str(&format!("<tr><td>{}. dům</td><td>{}</td><td>{}</td></tr>\n", i + 1, pol(d.cusp[i]), ZNAMENI[znameni(d.cusp[i])].nazev));
        }
        o.push_str("</table>\n");
    }
    o.push_str("<h2>Aspekty</h2><table><tr><th>Těleso</th><th>Aspekt</th><th>Těleso</th><th>Odchylka</th></tr>\n");
    let mut v = h.aspekty.clone();
    v.sort_by(|a, b| a.orb.partial_cmp(&b.orb).unwrap());
    for a in v {
        o.push_str(&format!(
            "<tr><td>{}</td><td>{} {}</td><td>{}</td><td>{:.2}°{}</td></tr>\n",
            nazev_bodu_aspektu(a.a),
            ASPEKT_GLYF[a.druh],
            ASPEKTY[a.druh].nazev,
            nazev_bodu_aspektu(a.b),
            a.orb,
            if a.a < 10 && a.b < 10 && !bez_rychlosti { if a.blizi { "  blíží se" } else { "  vzdaluje se" } } else { "" }
        ));
    }
    o.push_str("</table>\n");
    for s in oddily {
        o.push_str(&format!("<h2>{}</h2>\n", esc(&s.nadpis)));
        for r in &s.radky {
            o.push_str(&format!("<p>{}</p>\n", esc(r)));
        }
    }
    o.push_str("<div class=\"pozn\">Polohy planet: Keplerovy elementy JPL s doladěním Jupiteru a Saturnu, Měsíc podle řady J. Meeuse; přesnost řádově obloukové minuty.</div>\n</body></html>\n");
    o
}

/// Aspekty druhé mapy k první jako řádky (první bod, aspekt, druhý bod, odchylka) seřazené podle přesnosti.
fn radky_aspektu(a: &Horoskop, b: &Horoskop, druh: Druh) -> Vec<(String, usize, String, f64)> {
    let mut v: Vec<(String, usize, String, f64)> = aspekty_kola(a, b, druh)
        .into_iter()
        .map(|(x, _, _)| match druh {
            Druh::Mezi => (nazev_bodu_aspektu(x.a).to_string(), x.druh, nazev_bodu_aspektu(x.b).to_string(), x.orb),
            _ => (PLANETY[x.a].0.to_string(), x.druh, nazev_bodu_aspektu(x.b).to_string(), x.orb),
        })
        .collect();
    v.sort_by(|p, q| p.3.partial_cmp(&q.3).unwrap());
    v
}

/// Textová zpráva se dvěma mapami: `na` a `nb` jsou jejich názvy (např. „Osoba A“, „Osoba B“).
pub fn text_zprava_pary(a: &Horoskop, b: &Horoskop, druh: Druh, titul: &str, na: &str, nb: &str, za: &Zahlavi, zb: &Zahlavi, oddily: &[Oddil]) -> String {
    let mut s = format!("{}\n", titul.to_uppercase());
    for (k, h, z) in [(na, a, za), (nb, b, zb)] {
        s.push_str(&format!("{}: {}, {} ({:.4}, {:.4}), domy: {}\n", k, z.datum_cas, z.misto, h.lat, h.lon, z.soustava));
    }
    s.push_str(&format!("\nPOLOHY PLANET ({} | {})\n", na, nb));
    for i in 0..POCET_TELES {
        s.push_str(&format!("{:<14} {:<12} {:<11} | {:<12} {}\n", PLANETY[i].0, text_polohy(a.telesa[i].lon), ZNAMENI[znameni(a.telesa[i].lon)].nazev, text_polohy(b.telesa[i].lon), ZNAMENI[znameni(b.telesa[i].lon)].nazev));
    }
    s.push_str("\nASPEKTY MEZI MAPAMI\n");
    for (p, k, q, orb) in radky_aspektu(a, b, druh) {
        s.push_str(&format!("{} – {} – {}, odchylka {:.2}°\n", p, ASPEKTY[k].nazev, q, orb));
    }
    s.push('\n');
    for o in oddily {
        s.push_str(&format!("{}\n", o.nadpis.to_uppercase()));
        for r in &o.radky {
            s.push_str(&format!("- {}\n", r));
        }
        s.push('\n');
    }
    s
}

/// HTML zpráva se dvěma mapami (dvojité kolo, tabulky, aspekty mezi mapami a výklad).
pub fn html_zprava_pary(a: &Horoskop, b: &Horoskop, druh: Druh, titul: &str, na: &str, nb: &str, popisek: &str, za: &Zahlavi, zb: &Zahlavi, oddily: &[Oddil]) -> String {
    let pol = |l: f64| format!("{}{VS}", text_polohy(l));
    let mut o = String::new();
    o.push_str(&format!("<!DOCTYPE html>\n<html lang=\"cs\"><head><meta charset=\"utf-8\"><title>{}</title>\n<style>\n", esc(titul)));
    o.push_str("body{font:14px/1.45 system-ui,'Segoe UI',Roboto,sans-serif;max-width:820px;margin:24px auto;padding:0 16px;color:#1d2438}\n");
    o.push_str("h1{font-size:22px;margin:0 0 4px}h2{font-size:16px;margin:22px 0 6px;border-bottom:1px solid #ccd3e6;padding-bottom:3px}\n");
    o.push_str("table{border-collapse:collapse;width:100%}th,td{text-align:left;padding:3px 12px 3px 4px;border-bottom:1px solid #e2e6f2}th{color:#55648f}\n");
    o.push_str(".meta{color:#55648f}svg{width:100%;height:auto;display:block;margin:12px auto;max-width:720px}.pozn{font-size:12px;color:#7a86a8;margin-top:20px}\n");
    o.push_str("@media print{svg{max-width:640px;break-inside:avoid}h2{break-after:avoid}}\n</style></head><body>\n");
    o.push_str(&format!("<h1>{}</h1>\n", esc(titul)));
    for (k, h, z) in [(na, a, za), (nb, b, zb)] {
        o.push_str(&format!("<div class=\"meta\">{}: {} &middot; {} ({:.4}, {:.4}) &middot; domy: {}</div>\n", esc(k), esc(&z.datum_cas), esc(&z.misto), h.lat, h.lon, esc(&z.soustava)));
    }
    o.push_str(&svg_kolo_dve(a, Some(b), druh, popisek, &SVETLA));
    o.push_str(&format!("<h2>Planety</h2><table><tr><th>Těleso</th><th>{na}</th><th>Znamení</th><th>{nb}</th><th>Znamení</th></tr>\n", na = esc(na), nb = esc(nb)));
    for i in 0..POCET_TELES {
        o.push_str(&format!(
            "<tr><td>{}{VS} {}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>\n",
            PLANETY[i].1,
            PLANETY[i].0,
            pol(a.telesa[i].lon),
            ZNAMENI[znameni(a.telesa[i].lon)].nazev,
            pol(b.telesa[i].lon),
            ZNAMENI[znameni(b.telesa[i].lon)].nazev
        ));
    }
    let (h1, h2) = match druh {
        Druh::Mezi => (na.to_string(), nb.to_string()),
        _ => (format!("{} (planeta)", nb), format!("{} (bod)", na)),
    };
    o.push_str(&format!("</table>\n<h2>Aspekty mezi mapami</h2><table><tr><th>{}</th><th>Aspekt</th><th>{}</th><th>Odchylka</th></tr>\n", esc(&h1), esc(&h2)));
    for (p, k, q, orb) in radky_aspektu(a, b, druh) {
        o.push_str(&format!("<tr><td>{}</td><td>{} {}</td><td>{}</td><td>{:.2}°</td></tr>\n", esc(&p), ASPEKT_GLYF[k], ASPEKTY[k].nazev, esc(&q), orb));
    }
    o.push_str("</table>\n");
    for s in oddily {
        o.push_str(&format!("<h2>{}</h2>\n", esc(&s.nadpis)));
        for r in &s.radky {
            o.push_str(&format!("<p>{}</p>\n", esc(r)));
        }
    }
    o.push_str("<div class=\"pozn\">Polohy planet: Keplerovy elementy JPL s doladěním Jupiteru a Saturnu, Měsíc podle řady J. Meeuse; přesnost řádově obloukové minuty.</div>\n</body></html>\n");
    o
}

/// Textová zpráva se synastrií dvou osob.
pub fn text_zprava_dve(a: &Horoskop, b: &Horoskop, za: &Zahlavi, zb: &Zahlavi) -> String {
    text_zprava_pary(a, b, Druh::Mezi, "Horoskop – synastrie (vztah dvou map)", "Osoba A", "Osoba B", za, zb, &crate::vztahy::vyklad_synastrie(a, b))
}

/// HTML zpráva se synastrií.
pub fn html_zprava_dve(a: &Horoskop, b: &Horoskop, za: &Zahlavi, zb: &Zahlavi) -> String {
    html_zprava_pary(a, b, Druh::Mezi, "Horoskop – synastrie", "Osoba A", "Osoba B", "uvnitř: osoba A, vně: osoba B", za, zb, &crate::vztahy::vyklad_synastrie(a, b))
}

fn datum_udalosti(jd: f64, pasmo: &crate::cas::Pasmo) -> String {
    let (y, m, d, h, mi, _) = crate::cas::jd_na_mistni(jd, pasmo);
    format!("{}. {}. {} {:02}:{:02}", d, m, y, h, mi)
}

fn popis_udalosti(u: &crate::tranzity::Udalost) -> String {
    let mut s = format!("{} {} {} natální {}", PLANETY[u.planeta].1, PLANETY[u.planeta].0, ASPEKTY[u.druh].nazev, nazev_bodu_aspektu(u.bod));
    let mut p = Vec::new();
    if u.zpetny {
        p.push("zpětný".to_string());
    }
    if u.pruchod.1 > 1 {
        p.push(format!("průchod {}/{}", u.pruchod.0, u.pruchod.1));
    }
    if !p.is_empty() {
        s.push_str(&format!(" ({})", p.join(", ")));
    }
    s
}

/// Textová zpráva s tranzity: aspekty v daný okamžik, kalendář a výklad.
pub fn text_zprava_tranzity(natal: &Horoskop, tr: &Horoskop, za: &Zahlavi, okamzik: &str, kal: &[crate::tranzity::Udalost], pasmo: &crate::cas::Pasmo) -> String {
    use crate::tranzity::*;
    let mut s = format!("HOROSKOP – TRANZITY\nNarození: {}, {} ({:.4}, {:.4}), domy: {}\nTranzity pro: {}\n\nTRANZITNÍ POLOHY\n", za.datum_cas, za.misto, natal.lat, natal.lon, za.soustava, okamzik);
    for i in 0..10 {
        let t = &tr.telesa[i];
        s.push_str(&format!("{:<14} {}  {}{}\n", PLANETY[i].0, text_polohy(t.lon), ZNAMENI[znameni(t.lon)].nazev, if t.rychlost < 0.0 { "  (zpětný)" } else { "" }));
    }
    s.push_str("\nASPEKTY TRANZITŮ K NATÁLU\n");
    let mut v = aspekty_tranzit(natal, tr);
    v.sort_by(|p, q| p.orb.partial_cmp(&q.orb).unwrap());
    for x in v {
        s.push_str(&format!("{} – {} – natální {}, odchylka {:.2}° ({})\n", PLANETY[x.a].0, ASPEKTY[x.druh].nazev, nazev_bodu_aspektu(x.b), x.orb, if x.blizi { "blíží se" } else { "vzdaluje se" }));
    }
    if !kal.is_empty() {
        s.push_str("\nKALENDÁŘ PŘESNÝCH TRANZITŮ\n");
        for u in kal {
            s.push_str(&format!("{:<18} {}\n", datum_udalosti(u.jd_ut, pasmo), popis_udalosti(u)));
        }
    }
    s.push('\n');
    for o in vyklad_tranzitu(natal, tr) {
        s.push_str(&format!("{}\n", o.nadpis.to_uppercase()));
        for r in &o.radky {
            s.push_str(&format!("- {}\n", r));
        }
        s.push('\n');
    }
    s
}

/// HTML zpráva s tranzity (kolo natálu s tranzity, tabulky, kalendář, výklad).
pub fn html_zprava_tranzity(natal: &Horoskop, tr: &Horoskop, za: &Zahlavi, okamzik: &str, kal: &[crate::tranzity::Udalost], pasmo: &crate::cas::Pasmo) -> String {
    use crate::tranzity::*;
    let pol = |l: f64| format!("{}{VS}", text_polohy(l));
    let mut o = String::new();
    o.push_str("<!DOCTYPE html>\n<html lang=\"cs\"><head><meta charset=\"utf-8\"><title>Horoskop – tranzity</title>\n<style>\n");
    o.push_str("body{font:14px/1.45 system-ui,'Segoe UI',Roboto,sans-serif;max-width:820px;margin:24px auto;padding:0 16px;color:#1d2438}\n");
    o.push_str("h1{font-size:22px;margin:0 0 4px}h2{font-size:16px;margin:22px 0 6px;border-bottom:1px solid #ccd3e6;padding-bottom:3px}\n");
    o.push_str("table{border-collapse:collapse;width:100%}th,td{text-align:left;padding:3px 12px 3px 4px;border-bottom:1px solid #e2e6f2}th{color:#55648f}\n");
    o.push_str(".meta{color:#55648f}svg{width:100%;height:auto;display:block;margin:12px auto;max-width:720px}.pozn{font-size:12px;color:#7a86a8;margin-top:20px}\n");
    o.push_str("@media print{svg{max-width:640px;break-inside:avoid}h2{break-after:avoid}tr{break-inside:avoid}}\n</style></head><body>\n");
    o.push_str("<h1>Horoskop – tranzity</h1>\n");
    o.push_str(&format!("<div class=\"meta\">Narození: {} &middot; {} ({:.4}, {:.4}) &middot; domy: {}</div>\n<div class=\"meta\">Tranzity pro: {}</div>\n", esc(&za.datum_cas), esc(&za.misto), natal.lat, natal.lon, esc(&za.soustava), esc(okamzik)));
    o.push_str(&svg_kolo_dve(natal, Some(tr), Druh::Tranzit, "uvnitř: natál, vně: tranzity", &SVETLA));
    o.push_str("<h2>Tranzitní planety</h2><table><tr><th>Těleso</th><th>Poloha</th><th>Znamení</th><th>Natální dům</th><th>Rychlost (°/den)</th></tr>\n");
    for i in 0..10 {
        let t = &tr.telesa[i];
        o.push_str(&format!(
            "<tr><td>{}{VS} {}</td><td>{}</td><td>{}</td><td>{}</td><td>{:+.3}{}</td></tr>\n",
            PLANETY[i].1, PLANETY[i].0, pol(t.lon), ZNAMENI[znameni(t.lon)].nazev,
            cislo_domu(natal, t.lon).map(|d| d.to_string()).unwrap_or("–".into()),
            t.rychlost, if t.rychlost < 0.0 { "  R" } else { "" }
        ));
    }
    o.push_str("</table>\n<h2>Aspekty tranzitů k natálu</h2><table><tr><th>Tranzit</th><th>Aspekt</th><th>Natální bod</th><th>Odchylka</th></tr>\n");
    let mut v = aspekty_tranzit(natal, tr);
    v.sort_by(|p, q| p.orb.partial_cmp(&q.orb).unwrap());
    for x in v {
        o.push_str(&format!("<tr><td>{}</td><td>{} {}</td><td>{}</td><td>{:.2}° {}</td></tr>\n", PLANETY[x.a].0, ASPEKT_GLYF[x.druh], ASPEKTY[x.druh].nazev, nazev_bodu_aspektu(x.b), x.orb, if x.blizi { "blíží se" } else { "vzdaluje se" }));
    }
    o.push_str("</table>\n");
    if !kal.is_empty() {
        o.push_str("<h2>Kalendář přesných tranzitů</h2><table><tr><th>Datum a čas</th><th>Tranzit</th></tr>\n");
        for u in kal {
            o.push_str(&format!("<tr><td>{}</td><td>{}</td></tr>\n", datum_udalosti(u.jd_ut, pasmo), esc(&popis_udalosti(u))));
        }
        o.push_str("</table>\n");
    }
    for s in vyklad_tranzitu(natal, tr) {
        o.push_str(&format!("<h2>{}</h2>\n", esc(&s.nadpis)));
        for r in &s.radky {
            o.push_str(&format!("<p>{}</p>\n", esc(r)));
        }
    }
    o.push_str("<div class=\"pozn\">Polohy planet: Keplerovy elementy JPL s doladěním Jupiteru a Saturnu, Měsíc podle řady J. Meeuse. Data v kalendáři jsou přesná řádově na hodiny až den (u pomalých planet).</div>\n</body></html>\n");
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::astro::*;

    #[test]
    fn export_ma_obsah() {
        let h = spocti(jd_from_ymd_hm(1879, 3, 14, 10, 50), 48.4, 10.0, Soustava::Placidus, true);
        let z = Zahlavi { datum_cas: "14. 3. 1879 11:30".into(), misto: "Ulm & okolí".into(), soustava: "Placidus".into() };
        let svg = svg_kolo(&h);
        assert!(svg.starts_with("<svg") && svg.trim_end().ends_with("</svg>") && svg.contains("ASC"));
        let html = html_zprava(&h, &z);
        assert!(html.contains("Ulm &amp; okolí") && html.contains("Základ horoskopu") && html.contains("<svg"));
        let t = text_zprava(&h, &z);
        assert!(t.contains("Slunce") && t.contains("DOMY") && t.contains("UPOZORNĚNÍ"));
        let bez = spocti(jd_from_ymd_hm(1990, 5, 5, 10, 0), 50.0, 14.4, Soustava::Placidus, false);
        assert!(!text_zprava(&bez, &z).contains("DOMY"));
        assert!(svg_kolo(&bez).contains("</svg>"));
        let b = spocti(jd_from_ymd_hm(1990, 5, 5, 10, 0), 50.0, 14.4, Soustava::Placidus, true);
        let zb = Zahlavi { datum_cas: "5. 5. 1990".into(), misto: "Praha <test>".into(), soustava: "Placidus".into() };
        let hd = html_zprava_dve(&h, &b, &z, &zb);
        assert!(hd.contains("Praha &lt;test&gt;") && hd.contains("uvnitř: osoba A") && hd.contains("Souhrn vztahu"));
        assert!(text_zprava_dve(&h, &b, &z, &zb).contains("ASPEKTY MEZI MAPAMI"));
        assert!(svg_kolo_dve(&bez, Some(&b), Druh::Mezi, "", &TMAVA).trim_end().ends_with("</svg>"));
        // tranzitní planeta přesně na ascendentu natálu: aspekt k ose nesmí shodit kreslení
        let mut tr_osa = spocti(jd_from_ymd_hm(2026, 1, 1, 12, 0), 50.0, 14.4, Soustava::Placidus, false);
        tr_osa.telesa[0].lon = h.domy.as_ref().unwrap().asc;
        assert!(crate::tranzity::aspekty_tranzit(&h, &tr_osa).iter().any(|x| x.a == 0 && x.b == 10));
        assert!(svg_kolo_dve(&h, Some(&tr_osa), Druh::Tranzit, "", &SVETLA).contains("</svg>"));
        let kal = crate::tranzity::kalendar(&h, jd_from_ymd_hm(2026, 1, 1, 0, 0), jd_from_ymd_hm(2026, 2, 1, 0, 0), &crate::tranzity::Moznosti { mesic: false, rychle: true });
        let pas = crate::cas::Pasmo::Pevne(60);
        let ht = html_zprava_tranzity(&h, &b, &z, "1. 1. 2026", &kal, &pas);
        assert!(ht.contains("uvnitř: natál") && ht.contains("Kalendář přesných tranzitů") && ht.contains("Nejdůležitější tranzity"));
        assert!(text_zprava_tranzity(&h, &b, &z, "1. 1. 2026", &kal, &pas).contains("KALENDÁŘ PŘESNÝCH TRANZITŮ"));
    }
}
