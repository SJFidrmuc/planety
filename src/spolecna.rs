//! Společné mapy páru: kompozitní horoskop a Davisonův horoskop.

use crate::astro::D2R;
use crate::horoskop::*;
use crate::texty::*;
use crate::vyklad::*;
use crate::vztahy::vaha;

/// Střed dvou délek po kratším oblouku.
pub fn stred(a: f64, b: f64) -> f64 {
    norm360(a + norm180(b - a) / 2.0)
}

/// Kompozitní horoskop: každý bod je střed odpovídajících bodů obou map (po kratším oblouku).
/// Domy vznikají ze středu MC a průměrné zeměpisné šířky obou míst (jen pokud jsou znány oba časy narození).
pub fn kompozit(a: &Horoskop, b: &Horoskop, soustava: Soustava) -> Horoskop {
    let telesa: [Teleso; POCET_TELES] = std::array::from_fn(|i| Teleso { lon: stred(a.telesa[i].lon, b.telesa[i].lon), rychlost: 0.0 });
    let jd = (a.jd_ut + b.jd_ut) / 2.0;
    let lat = (a.lat + b.lat) / 2.0;
    let lon = stred(a.lon, b.lon);
    let domy = match (&a.domy, &b.domy) {
        (Some(x), Some(y)) => {
            let mc = stred(x.mc, y.mc);
            let eps = sklon_pravy(jd_tt_z_ut(jd));
            let m = mc * D2R;
            let ramc = norm360((m.sin() * (eps * D2R).cos()).atan2(m.cos()) / D2R);
            Some(domy_z_ramc(ramc, eps, lat, soustava))
        }
        _ => None,
    };
    let aspekty = aspekty(&telesa, domy.as_ref().map(|d| d.asc), domy.as_ref().map(|d| d.mc));
    Horoskop { jd_ut: jd, lat, lon, telesa, domy, aspekty }
}

/// Davisonův horoskop: skutečná mapa pro střední okamžik a střední místo narození obou osob.
pub fn davison(a: &Horoskop, b: &Horoskop, soustava: Soustava) -> Horoskop {
    let jd = (a.jd_ut + b.jd_ut) / 2.0;
    let lat = (a.lat + b.lat) / 2.0;
    let lon = stred(a.lon, b.lon);
    spocti(jd, lat, lon, soustava, a.domy.is_some() && b.domy.is_some())
}

fn des(x: f64) -> String {
    format!("{:.1}", x).replace('.', ",")
}

fn funkce_bodu(i: usize) -> &'static str {
    match i {
        0..=9 => PLANETY[i].2,
        10 => "první dojem a způsob, jakým se pár projevuje navenek",
        _ => "povolání a společenské směřování",
    }
}

/// Výklad společné mapy páru; `nazev` je „Kompozit“ nebo „Davison“.
pub fn vyklad_vztahove_mapy(h: &Horoskop, nazev: &str) -> Vec<Oddil> {
    let mut out = Vec::new();
    let t = &h.telesa;
    let dum = |i: usize| cislo_domu(h, t[i].lon);
    let radek = |i: usize, kdo: &str| {
        let zn = &ZNAMENI[znameni(t[i].lon)];
        let mut s = format!("{} ({}) {} {}: {} vztahu se projevuje {}.", PLANETY[i].0, nazev.to_lowercase(), zn.lok, text_polohy(t[i].lon), kdo, zn.adv);
        if let Some(d) = dum(i) {
            s.push_str(&format!(" Je v {}. domě: vztah se zde soustřeďuje na oblast „{}“.", d, DOMY[d - 1]));
        }
        s
    };
    let mut z = vec![
        radek(0, "jádro a smysl, to, o čem vztah je a kam směřuje; vůle"),
        radek(1, "citová atmosféra a potřeba bezpečí"),
    ];
    match &h.domy {
        Some(d) => {
            let zn = &ZNAMENI[znameni(d.asc)];
            z.push(format!("Ascendent {} {}: navenek působí pár {}.", nazev.to_lowercase(), zn.lok, zn.adv));
        }
        None => z.push("Chybí čas narození alespoň jedné osoby, proto nejsou určeny domy ani ascendent.".into()),
    }
    out.push(Oddil { nadpis: format!("Základ vztahu ({})", nazev.to_lowercase()), radky: z });

    let r = vec![
        radek(3, "láska, vzájemná náklonnost a hodnoty"),
        radek(4, "energie, vášeň a způsob řešení sporů"),
        radek(2, "dorozumívání a společné myšlení"),
        radek(6, "stabilita, závazek a zkoušky"),
        radek(5, "růst, štěstí a společné příležitosti"),
    ];
    out.push(Oddil { nadpis: "Klíčové oblasti vztahu".into(), radky: r });

    let mut asp = h.aspekty.clone();
    asp.sort_by(|p, q| {
        let kp = vaha(p.a) * vaha(p.b) / (1.0 + p.orb);
        let kq = vaha(q.a) * vaha(q.b) / (1.0 + q.orb);
        kq.partial_cmp(&kp).unwrap()
    });
    let mut v: Vec<String> = asp
        .iter()
        .take(10)
        .map(|a| {
            format!(
                "{} – {} – {} (odchylka {}°): {}. Spojuje oblast „{}“ s oblastí „{}“.",
                nazev_bodu_aspektu(a.a),
                ASPEKTY[a.druh].nazev,
                nazev_bodu_aspektu(a.b),
                des(a.orb),
                ASPEKT_POPIS[a.druh],
                funkce_bodu(a.a),
                funkce_bodu(a.b)
            )
        })
        .collect();
    if v.is_empty() {
        v.push("Ve společné mapě nejsou výrazné aspekty.".into());
    }
    out.push(Oddil { nadpis: "Nejdůležitější aspekty".into(), radky: v });

    let popis = if nazev == "Davison" {
        "Davisonova mapa je skutečná mapa pro střední okamžik a střední místo narození obou osob; její polohy planet jsou skutečné."
    } else {
        "Kompozitní mapa je mapa vztahu jako celku: každý bod je střed odpovídajících bodů obou osob (po kratším oblouku). Domy vycházejí ze středu MC a průměrné zeměpisné šířky; postup se u různých autorů liší."
    };
    out.push(Oddil { nadpis: "Upozornění".into(), radky: vec![format!("{} {}", UPOZORNENI, popis)] });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::astro::*;

    fn mapa(r: i32, m: u32, d: u32, h: u32, lat: f64, lon: f64, cas: bool) -> Horoskop {
        spocti(jd_from_ymd_hm(r, m, d, h, 0), lat, lon, Soustava::Placidus, cas)
    }

    #[test]
    fn stred_po_kratsim_oblouku() {
        assert!((stred(350.0, 10.0) - 0.0).abs() < 1e-9 || (stred(350.0, 10.0) - 360.0).abs() < 1e-9);
        assert!((stred(10.0, 350.0) - 0.0).abs() < 1e-9 || (stred(10.0, 350.0) - 360.0).abs() < 1e-9);
        assert!((stred(100.0, 140.0) - 120.0).abs() < 1e-9);
        assert!((stred(140.0, 100.0) - 120.0).abs() < 1e-9);
    }

    #[test]
    fn kompozit_stejne_mapy_je_ta_mapa() {
        let a = mapa(1985, 3, 1, 8, 50.08, 14.43, true);
        let k = kompozit(&a, &a, Soustava::Placidus);
        for i in 0..POCET_TELES {
            assert!(norm180(k.telesa[i].lon - a.telesa[i].lon).abs() < 1e-9, "{i}");
        }
        let (dk, da) = (k.domy.as_ref().unwrap(), a.domy.as_ref().unwrap());
        assert!(norm180(dk.mc - da.mc).abs() < 1e-6, "{} {}", dk.mc, da.mc);
        // ascendent závisí na hvězdném čase, který se z MC dopočítá: shodný s původním
        assert!(norm180(dk.asc - da.asc).abs() < 1e-6, "{} {}", dk.asc, da.asc);
    }

    #[test]
    fn kompozit_ma_stredy_a_domy() {
        let a = mapa(1985, 3, 1, 8, 50.08, 14.43, true);
        let b = mapa(1990, 11, 20, 14, 49.2, 16.6, true);
        let k = kompozit(&a, &b, Soustava::Placidus);
        for i in 0..10 {
            let d1 = norm180(k.telesa[i].lon - a.telesa[i].lon).abs();
            let d2 = norm180(k.telesa[i].lon - b.telesa[i].lon).abs();
            assert!((d1 - d2).abs() < 1e-9, "{i}: {d1} {d2}");
        }
        let d = k.domy.as_ref().unwrap();
        assert!(norm180(d.mc - stred(a.domy.as_ref().unwrap().mc, b.domy.as_ref().unwrap().mc)).abs() < 1e-6);
        assert!(k.aspekty.len() > 5);
        let bez = mapa(1990, 11, 20, 12, 49.2, 16.6, false);
        assert!(kompozit(&a, &bez, Soustava::Placidus).domy.is_none());
    }

    #[test]
    fn davison_je_skutecna_mapa_uprostred() {
        let a = mapa(1985, 3, 1, 8, 50.08, 14.43, true);
        let b = mapa(1990, 11, 20, 14, 49.2, 16.6, true);
        let dv = davison(&a, &b, Soustava::Placidus);
        assert!((dv.jd_ut - (a.jd_ut + b.jd_ut) / 2.0).abs() < 1e-9);
        assert!(dv.domy.is_some());
        let same = davison(&a, &a, Soustava::Placidus);
        for i in 0..POCET_TELES {
            assert!(norm180(same.telesa[i].lon - a.telesa[i].lon).abs() < 1e-9);
        }
        let v = vyklad_vztahove_mapy(&dv, "Davison");
        assert!(v.len() >= 4 && v[0].nadpis.contains("Základ"));
        let vk = vyklad_vztahove_mapy(&kompozit(&a, &b, Soustava::Placidus), "Kompozit");
        assert!(vk.iter().any(|o| o.radky.iter().any(|r| r.contains("Kompozitní mapa"))));
    }
}
