//! Solární revoluce a sekundární progrese.

use crate::cas::{jd_na_mistni, Pasmo};
use crate::horoskop::*;
use crate::texty::*;
use crate::tranzity::{aspekty_progrese, lon_bodu};
use crate::vyklad::*;
use crate::vztahy::{aspekty_mezi, vaha};

/// Délka tropického roku ve dnech.
const ROK: f64 = 365.242_189_7;

/// Okamžik (UT) solární revoluce v daném roce: Slunce se vrací na natální délku.
pub fn solar_jd(natal: &Horoskop, rok: i32) -> f64 {
    let r0 = jd_na_mistni(natal.jd_ut, &Pasmo::Pevne(0)).0;
    let cil = natal.telesa[0].lon;
    let mut jd = natal.jd_ut + (rok - r0) as f64 * ROK;
    for _ in 0..12 {
        let t = polohy(jd);
        let d = norm180(cil - t[0].lon);
        jd += d / t[0].rychlost;
        if d.abs() < 1e-9 {
            break;
        }
    }
    jd
}

/// Okamžik (UT) progresivní mapy pro dané datum: den za rok života.
pub fn progresni_jd(natal: &Horoskop, jd_cil: f64) -> f64 {
    natal.jd_ut + (jd_cil - natal.jd_ut) / ROK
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

/// Výklad solární revoluce: `natal` je natální mapa, `sr` mapa revoluce spočtená pro okamžik návratu Slunce a zvolené místo.
pub fn vyklad_revoluce(natal: &Horoskop, sr: &Horoskop, rok: i32) -> Vec<Oddil> {
    let mut out = Vec::new();
    let mut z = Vec::new();
    match &sr.domy {
        Some(d) => {
            let zn = &ZNAMENI[znameni(d.asc)];
            z.push(format!("Ascendent revoluce {} ({}): rok {} se člověk navenek projevuje {}.", zn.lok, text_polohy(d.asc), rok, zn.adv));
            if let Some(n) = cislo_domu(natal, d.asc) {
                z.push(format!("Ascendent revoluce padá do natálního {}. domu: rok je zaměřen na oblast „{}“.", n, DOMY[n - 1]));
            }
            let dum_slunce = cislo_domu(sr, sr.telesa[0].lon).unwrap();
            z.push(format!("Slunce revoluce je v {}. domě revoluce: hlavním tématem roku je oblast „{}“.", dum_slunce, DOMY[dum_slunce - 1]));
            let dum_mesic = cislo_domu(sr, sr.telesa[1].lon).unwrap();
            z.push(format!("Měsíc revoluce je {} v {}. domě: citové ladění roku se soustředí na oblast „{}“.", ZNAMENI[znameni(sr.telesa[1].lon)].lok, dum_mesic, DOMY[dum_mesic - 1]));
        }
        None => z.push("Pro revoluci nejsou domy, protože natální čas narození není znám nebo místo chybí.".to_string()),
    }
    out.push(Oddil { nadpis: format!("Téma roku {}", rok), radky: z });

    // planety u os revoluce
    if let Some(d) = &sr.domy {
        let mut r = Vec::new();
        for i in 0..10 {
            for (os, l) in [("ascendentem", d.asc), ("medium coeli", d.mc), ("descendentem", d.asc + 180.0), ("imum coeli", d.mc + 180.0)] {
                if norm180(sr.telesa[i].lon - l).abs() <= 5.0 {
                    r.push(format!("{} je v konjunkci s {} revoluce (do 5°): princip „{}“ je v tomto roce výrazně zdůrazněn.", PLANETY[i].0, os, PLANETY[i].2));
                }
            }
        }
        if r.is_empty() {
            r.push("Žádná planeta revoluce není blízko os, rok je z tohoto hlediska klidnější.".into());
        }
        out.push(Oddil { nadpis: "Planety na osách revoluce".into(), radky: r });
    }

    // aspekty revoluce k natálu
    let mut asp: Vec<Aspekt> = aspekty_mezi(natal, sr).into_iter().filter(|a| a.orb <= 3.0).collect();
    asp.sort_by(|p, q| {
        let kp = vaha(p.a) * vaha(p.b) / (1.0 + p.orb);
        let kq = vaha(q.a) * vaha(q.b) / (1.0 + q.orb);
        kq.partial_cmp(&kp).unwrap()
    });
    let mut r: Vec<String> = asp
        .iter()
        .take(10)
        .map(|a| {
            format!(
                "Natální {} – {} – {} v revoluci, odchylka {}°: {}. Oblast „{}“ se v tomto roce potkává s oblastí „{}“.",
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
    if r.is_empty() {
        r.push("Mezi natálem a revolucí nejsou těsné aspekty.".into());
    }
    out.push(Oddil { nadpis: "Revoluce a natál".into(), radky: r });
    out.push(Oddil {
        nadpis: "Upozornění".into(),
        radky: vec![format!("{} Revoluce se počítá pro zvolené místo pobytu v okamžiku návratu Slunce; jiné místo dává jiný ascendent a domy.", UPOZORNENI)],
    });
    out
}

/// Výklad sekundárních progresí k danému dni (`prog` je mapa spočtená pro progresivní okamžik).
pub fn vyklad_progrese(natal: &Horoskop, prog: &Horoskop, vek: f64) -> Vec<Oddil> {
    let mut out = Vec::new();
    let mut z = Vec::new();
    let sl = &prog.telesa[0];
    let me = &prog.telesa[1];
    let dom_s = cislo_domu(natal, sl.lon).map(|d| format!(", v natálním {}. domě", d)).unwrap_or_default();
    let dom_m = cislo_domu(natal, me.lon).map(|d| format!(", v natálním {}. domě (oblast „{}“)", d, DOMY[d - 1])).unwrap_or_default();
    z.push(format!("Věk {} let. Progresivní Slunce je {} ({}){}.", des(vek), ZNAMENI[znameni(sl.lon)].lok, text_polohy(sl.lon), dom_s));
    z.push(format!("Progresivní Měsíc je {} ({}){}: citové ladění tohoto období odpovídá znamení; Měsíc projde znamením zhruba za dva a půl roku.", ZNAMENI[znameni(me.lon)].lok, text_polohy(me.lon), dom_m));
    out.push(Oddil { nadpis: "Progresivní Slunce a Měsíc".into(), radky: z });

    let mut asp = aspekty_progrese(natal, prog);
    asp.sort_by(|p, q| {
        let kp = vaha(p.a) * vaha(p.b) / (1.0 + p.orb);
        let kq = vaha(q.a) * vaha(q.b) / (1.0 + q.orb);
        kq.partial_cmp(&kp).unwrap()
    });
    let mut r: Vec<String> = asp
        .iter()
        .take(10)
        .map(|a| {
            format!(
                "Progresivní {} – {} – natální {}, odchylka {}°, {}: {}. Princip „{}“ se v tomto období vyvíjí ve vztahu k oblasti „{}“.",
                PLANETY[a.a].0,
                ASPEKTY[a.druh].nazev,
                nazev_bodu_aspektu(a.b),
                des(a.orb),
                if a.blizi { "blíží se přesnosti" } else { "vzdaluje se" },
                ASPEKT_POPIS[a.druh],
                funkce_bodu(a.a),
                funkce_bodu(a.b)
            )
        })
        .collect();
    if r.is_empty() {
        r.push("V tomto období nejsou těsné progresivní aspekty k natálu.".into());
    }
    out.push(Oddil { nadpis: "Progresivní aspekty k natálu".into(), radky: r });
    out.push(Oddil {
        nadpis: "Upozornění".into(),
        radky: vec![format!("{} Progrese popisují pomalý vnitřní vývoj. Zde se progresují planety (den za rok); domy a osy zůstávají natální.", UPOZORNENI)],
    });
    // zbytečné varování kompilátoru pro nepoužitou funkci v některých konfiguracích
    let _ = lon_bodu;
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::astro::*;

    fn natal() -> Horoskop {
        spocti(jd_from_ymd_hm(1985, 3, 1, 7, 15), 50.08, 14.43, Soustava::Placidus, true)
    }

    #[test]
    fn slunce_se_vraci_na_natalni_polohu() {
        let n = natal();
        for rok in [1986, 2010, 2026, 2040] {
            let jd = solar_jd(&n, rok);
            let l = polohy(jd)[0].lon;
            assert!(norm180(l - n.telesa[0].lon).abs() < 1e-6, "{rok}: {l}");
            let (y, m, d, _, _, _) = jd_na_mistni(jd, &Pasmo::Pevne(0));
            assert_eq!(y, rok);
            assert!((m == 2 && d >= 28) || (m == 3 && d <= 2), "{rok}: {d}. {m}.");
        }
    }

    #[test]
    fn progresni_den_za_rok() {
        let n = natal();
        let cil = n.jd_ut + 40.0 * ROK;
        let p = progresni_jd(&n, cil);
        assert!((p - n.jd_ut - 40.0).abs() < 1e-9);
    }

    #[test]
    fn vyklady_maji_obsah() {
        let n = natal();
        let jd = solar_jd(&n, 2026);
        let sr = spocti(jd, 50.08, 14.43, Soustava::Placidus, true);
        let v = vyklad_revoluce(&n, &sr, 2026);
        assert_eq!(v[0].nadpis, "Téma roku 2026");
        assert!(v[0].radky.len() >= 4);
        let cil = jd_from_ymd_hm(2026, 12, 5, 12, 0);
        let pr = spocti(progresni_jd(&n, cil), 50.08, 14.43, Soustava::Placidus, false);
        let vp = vyklad_progrese(&n, &pr, 41.7);
        assert!(vp.len() >= 3);
        let bez = spocti(n.jd_ut, 50.08, 14.43, Soustava::Placidus, false);
        assert!(vyklad_revoluce(&n, &bez, 2026)[0].radky[0].contains("nejsou domy"));
    }
}
