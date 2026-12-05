//! Export horoskopu: kolo jako SVG, kompletní zpráva jako HTML (jde vytisknout do PDF) a textový výklad.

use crate::astro::D2R;
use crate::horoskop::*;
use crate::texty::*;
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
    let (s, cx, cy) = (760.0_f64, 380.0_f64, 380.0_f64);
    let r = s / 2.0 - 34.0;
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
    let pt = |i: usize| -> f64 {
        if i < 10 { h.telesa[i].lon } else if i == 10 { h.domy.as_ref().unwrap().asc } else { h.domy.as_ref().unwrap().mc }
    };
    for a in &h.aspekty {
        let sila = (1.0 - a.orb / 8.0).clamp(0.25, 1.0);
        let (x, y) = (p(pt(a.a), ra), p(pt(a.b), ra));
        o.push_str(&format!("<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-opacity=\"{:.2}\" stroke-width=\"{:.2}\"/>\n", x.0, x.1, y.0, y.1, pal.asp[a.druh], sila, 1.0 + sila));
    }
    let mut idx: Vec<usize> = (0..POCET_TELES).collect();
    idx.sort_by(|a, b| h.telesa[*a].lon.partial_cmp(&h.telesa[*b].lon).unwrap());
    let mut disp: Vec<f64> = idx.iter().map(|&i| h.telesa[i].lon).collect();
    for _ in 0..80 {
        for k in 0..disp.len() {
            let n = (k + 1) % disp.len();
            let d = norm360(disp[n] - disp[k]);
            if d < 8.0 {
                let x = (8.0 - d) / 2.0;
                disp[k] = norm360(disp[k] - x);
                disp[n] = norm360(disp[n] + x);
            }
        }
    }
    for (k, &i) in idx.iter().enumerate() {
        let t = &h.telesa[i];
        let col = pal.planety[i];
        let (a, b, c, g, q) = (p(t.lon, rz), p(t.lon, rz - r * 0.035), p(disp[k], r * 0.73 + r * 0.07), p(disp[k], r * 0.73), p(disp[k], r * 0.73 - r * 0.075));
        o.push_str(&format!("<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{col}\" stroke-width=\"1.2\"/>\n", a.0, a.1, b.0, b.1));
        o.push_str(&format!("<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{col}\" stroke-opacity=\".5\" stroke-width=\".6\"/>\n", b.0, b.1, c.0, c.1));
        o.push_str(&format!("<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"central\" font-size=\"{:.1}\" fill=\"{col}\">{}{VS}</text>\n", g.0, g.1, r * 0.08, PLANETY[i].1));
        let (st, _) = stupne_minuty(t.lon);
        o.push_str(&format!("<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"central\" font-size=\"{:.1}\" fill=\"{col}\" fill-opacity=\".85\">{}°{}</text>\n", q.0, q.1, r * 0.04, st, if i < 10 && t.rychlost < 0.0 { "R" } else { "" }));
    }
    o.push_str("</svg>\n");
    o
}

/// Textová zpráva: záhlaví, polohy, domy, aspekty a výklad.
pub fn text_zprava(h: &Horoskop, z: &Zahlavi) -> String {
    let mut s = format!("HOROSKOP – NATÁLNÍ MAPA\nNarození: {}\nMísto: {} ({:.4}, {:.4})\nDomy: {}\n\nPOLOHY\n", z.datum_cas, z.misto, h.lat, h.lon, z.soustava);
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
    for o in vyklad(h) {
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
    // symbol znamení jako text, ne jako barevné emoji
    let pol = |l: f64| format!("{}{VS}", text_polohy(l));
    let mut o = String::new();
    o.push_str("<!DOCTYPE html>\n<html lang=\"cs\"><head><meta charset=\"utf-8\"><title>Horoskop – natální mapa</title>\n<style>\n");
    o.push_str("body{font:14px/1.45 system-ui,'Segoe UI',Roboto,sans-serif;max-width:820px;margin:24px auto;padding:0 16px;color:#1d2438}\n");
    o.push_str("h1{font-size:22px;margin:0 0 4px}h2{font-size:16px;margin:22px 0 6px;border-bottom:1px solid #ccd3e6;padding-bottom:3px}\n");
    o.push_str("table{border-collapse:collapse;width:100%}th,td{text-align:left;padding:3px 12px 3px 4px;border-bottom:1px solid #e2e6f2}th{color:#55648f}\n");
    o.push_str(".meta{color:#55648f}svg{width:100%;height:auto;display:block;margin:12px auto;max-width:720px}.pozn{font-size:12px;color:#7a86a8;margin-top:20px}\n");
    o.push_str("@media print{svg{max-width:640px;break-inside:avoid}h2{break-after:avoid}}\n</style></head><body>\n");
    o.push_str("<h1>Horoskop – natální mapa</h1>\n");
    o.push_str(&format!("<div class=\"meta\">Narození: {} &middot; místo: {} ({:.4}, {:.4}) &middot; domy: {}</div>\n", esc(&z.datum_cas), esc(&z.misto), h.lat, h.lon, esc(&z.soustava)));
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
            t.rychlost,
            if i < 10 && t.rychlost < 0.0 { "  R" } else { "" }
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
            if a.a < 10 && a.b < 10 { if a.blizi { "  blíží se" } else { "  vzdaluje se" } } else { "" }
        ));
    }
    o.push_str("</table>\n");
    for s in vyklad(h) {
        o.push_str(&format!("<h2>{}</h2>\n", esc(&s.nadpis)));
        for r in &s.radky {
            o.push_str(&format!("<p>{}</p>\n", esc(r)));
        }
    }
    o.push_str("<div class=\"pozn\">Polohy planet: Keplerovy elementy JPL s doladěním Jupiteru a Saturnu, Měsíc podle řady J. Meeuse; přesnost řádově obloukové minuty.</div>\n</body></html>\n");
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
    }
}
