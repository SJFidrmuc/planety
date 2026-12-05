//! Sestavení horoskopu a textového výkladu.

use crate::horoskop::*;
use crate::texty::*;

pub struct Horoskop {
    pub jd_ut: f64,
    pub lat: f64,
    pub lon: f64,
    pub telesa: [Teleso; POCET_TELES],
    /// domy a osy; chybí, pokud není znám čas narození
    pub domy: Option<Domy>,
    pub aspekty: Vec<Aspekt>,
}

pub fn spocti(jd_ut: f64, lat: f64, lon: f64, soustava: Soustava, cas_znamy: bool) -> Horoskop {
    let telesa = polohy(jd_ut);
    let domy = if cas_znamy { Some(self::domy(jd_ut, lat, lon, soustava)) } else { None };
    let aspekty = aspekty(&telesa, domy.as_ref().map(|d| d.asc), domy.as_ref().map(|d| d.mc));
    Horoskop { jd_ut, lat, lon, telesa, domy, aspekty }
}

pub fn cislo_domu(h: &Horoskop, lon: f64) -> Option<usize> {
    h.domy.as_ref().map(|d| dum_pro(lon, &d.cusp))
}

pub fn text_polohy(lon: f64) -> String {
    let (s, m) = stupne_minuty(lon);
    format!("{}°{:02}′ {}", s, m, ZNAMENI[znameni(lon)].glyf)
}

pub struct Oddil {
    pub nadpis: String,
    pub radky: Vec<String>,
}

fn nazev_bodu(i: usize) -> (&'static str, &'static str, &'static str) {
    match i {
        0..=10 => PLANETY[i],
        _ => ("", "", ""),
    }
}

pub fn nazev_bodu_aspektu(i: usize) -> &'static str {
    match i {
        0..=9 => PLANETY[i].0,
        10 => "Ascendent",
        _ => "Medium coeli",
    }
}

fn funkce_bodu(i: usize) -> &'static str {
    match i {
        0..=9 => PLANETY[i].2,
        10 => "první dojem a způsob, jakým se člověk projevuje navenek",
        _ => "povolání a společenské směřování",
    }
}

fn des(x: f64) -> String {
    format!("{:.1}", x).replace('.', ",")
}

pub fn vyklad(h: &Horoskop) -> Vec<Oddil> {
    let mut out = Vec::new();
    let t = &h.telesa;

    // Základ
    let mut z = Vec::new();
    z.push(ZNAMENI[znameni(t[0].lon)].slunce.to_string());
    z.push(ZNAMENI[znameni(t[1].lon)].mesic.to_string());
    match &h.domy {
        Some(d) => {
            let zn = &ZNAMENI[znameni(d.asc)];
            z.push(format!("Ascendent {}: {}", zn.lok, zn.asc));
        }
        None => z.push("Čas narození není znám, proto není určen ascendent ani domy. Měsíc se za den posune o 12 až 15 stupňů, jeho poloha je tedy orientační (poledne).".to_string()),
    }
    out.push(Oddil { nadpis: "Základ horoskopu".into(), radky: z });

    // Planety ve znameních a domech
    let mut p = Vec::new();
    for i in 0..POCET_TELES {
        let (nazev, glyf, funkce) = nazev_bodu(i);
        let zn = &ZNAMENI[znameni(t[i].lon)];
        let (s, m) = stupne_minuty(t[i].lon);
        let r = if i < 10 && t[i].rychlost < 0.0 { " (zpětný)" } else { "" };
        let dum = cislo_domu(h, t[i].lon);
        let mut s_dum = String::new();
        if let Some(d) = dum {
            s_dum = format!(", v {}. domě", d);
        }
        let mut txt = format!("{} {} {} {}°{:02}′{}{}: princip „{}“ se projevuje {}", glyf, nazev, zn.lok, s, m, r, s_dum, funkce, zn.adv);
        if let Some(d) = dum {
            txt.push_str(&format!("; uplatňuje se zejména v oblasti: {}", DOMY[d - 1]));
        }
        txt.push('.');
        p.push(txt);
    }
    out.push(Oddil { nadpis: "Planety ve znameních a domech".into(), radky: p });

    // Medium coeli
    if let Some(d) = &h.domy {
        let zn = &ZNAMENI[znameni(d.mc)];
        out.push(Oddil { nadpis: "Povolání a směřování".into(), radky: vec![format!("Medium coeli {}: profesní směřování vede {}.", zn.lok, zn.mc)] });
    }

    // Aspekty
    let mut asp: Vec<&Aspekt> = h.aspekty.iter().collect();
    asp.sort_by(|a, b| a.orb.partial_cmp(&b.orb).unwrap());
    let mut a_r = Vec::new();
    for a in asp.iter().take(14) {
        a_r.push(format!(
            "{} – {} – {} (odchylka {}°{}): {}. Spojuje oblast „{}“ s oblastí „{}“.",
            nazev_bodu_aspektu(a.a),
            ASPEKTY[a.druh].nazev,
            nazev_bodu_aspektu(a.b),
            des(a.orb),
            if a.a < 10 && a.b < 10 { if a.blizi { ", blíží se přesnosti" } else { ", vzdaluje se" } } else { "" },
            ASPEKT_POPIS[a.druh],
            funkce_bodu(a.a),
            funkce_bodu(a.b)
        ));
    }
    if a_r.is_empty() {
        a_r.push("V horoskopu nejsou výrazné aspekty.".into());
    }
    out.push(Oddil { nadpis: "Nejpřesnější aspekty".into(), radky: a_r });

    // Živly a kvality
    let mut ziv = [0usize; 4];
    let mut kv = [0usize; 3];
    let mut n = 0;
    for i in 0..10 {
        let zn = znameni(t[i].lon);
        ziv[zn % 4] += 1;
        kv[zn % 3] += 1;
        n += 1;
    }
    if let Some(d) = &h.domy {
        let zn = znameni(d.asc);
        ziv[zn % 4] += 1;
        kv[zn % 3] += 1;
        n += 1;
    }
    let mut r = Vec::new();
    let (mi, mx) = (0..4).fold((0, 0), |(a, b), i| (if ziv[i] < ziv[a] { i } else { a }, if ziv[i] > ziv[b] { i } else { b }));
    if ziv[mx] * 10 >= n * 4 {
        r.push(format!("Převládá živel {} ({} z {}): {}.", ZIVLY[mx].0, ziv[mx], n, ZIVLY[mx].1));
    } else {
        r.push("Živly jsou rozloženy poměrně vyrovnaně.".into());
    }
    if ziv[mi] == 0 {
        r.push(format!("Chybí živel {}: {} si člověk musí hledat vědoměji.", ZIVLY[mi].0, ZIVLY[mi].1));
    }
    let km = (0..3).max_by_key(|&i| kv[i]).unwrap();
    if kv[km] * 10 >= n * 5 {
        r.push(format!("Převládá {} kvalita ({} z {}): {}.", KVALITA_P[km], kv[km], n, MODALITY[km].1));
    }
    out.push(Oddil { nadpis: "Rovnováha živlů a kvalit".into(), radky: r });

    // Zpětný chod
    let zp: Vec<&str> = (2..10).filter(|&i| t[i].rychlost < 0.0).map(|i| PLANETY[i].0).collect();
    if !zp.is_empty() {
        out.push(Oddil { nadpis: "Zpětný chod".into(), radky: vec![format!("Zpětné planety: {}. {}", zp.join(", "), ZPETNY)] });
    }
    out.push(Oddil { nadpis: "Upozornění".into(), radky: vec![UPOZORNENI.into()] });
    out
}

const KVALITA_P: [&str; 3] = ["kardinální", "pevná", "proměnlivá"];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::astro::*;

    #[test]
    fn einstein_slunce_a_mesic() {
        // 14. 3. 1879, 11:30 místního středního času v Ulmu (10° v. d.) = 10:50 UT
        let jd = jd_from_ymd_hm(1879, 3, 14, 10, 50);
        let h = spocti(jd, 48.4, 10.0, Soustava::Placidus, true);
        assert!((h.telesa[0].lon - 353.5).abs() < 0.15, "Slunce {}", h.telesa[0].lon); // 23° Ryb
        assert!((h.telesa[1].lon - 254.5).abs() < 0.3, "Měsíc {}", h.telesa[1].lon); // 14,5° Střelce
        let v = vyklad(&h);
        assert!(v.len() >= 6 && v[0].radky.len() == 3);
    }

    #[test]
    fn bez_casu_nema_domy() {
        let h = spocti(jd_from_ymd_hm(1990, 5, 5, 10, 0), 50.0, 14.4, Soustava::Placidus, false);
        assert!(h.domy.is_none());
        let v = vyklad(&h);
        assert!(v[0].radky[2].contains("není znám"));
    }
}
