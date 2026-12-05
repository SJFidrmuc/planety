//! Synastrie: vztahy mezi dvěma natálními mapami (osoba A a osoba B).
//!
//! Body jsou číslované jako v natálním horoskopu: 0 až 9 planety, 10 = ASC, 11 = MC.
//! V aspektech mezi mapami je `Aspekt::a` bod osoby A a `Aspekt::b` bod osoby B.

use crate::horoskop::*;
use crate::texty::*;
use crate::vyklad::*;

/// Orby aspektů mezi dvěma mapami (užší než v natálu): konjunkce, sextil, kvadratura, trigon, kvinkunx, opozice.
const ORBY: [f64; 6] = [6.0, 4.0, 5.0, 5.0, 2.0, 6.0];

fn body(h: &Horoskop) -> Vec<(usize, f64)> {
    let mut v: Vec<(usize, f64)> = (0..10).map(|i| (i, h.telesa[i].lon)).collect();
    if let Some(d) = &h.domy {
        v.push((10, d.asc));
        v.push((11, d.mc));
    }
    v
}

/// Všechny aspekty mezi body osoby A a body osoby B (osy mezi sebou se nepárují).
pub fn aspekty_mezi(a: &Horoskop, b: &Horoskop) -> Vec<Aspekt> {
    let (pa, pb) = (body(a), body(b));
    let mut out = Vec::new();
    for &(i, la) in &pa {
        for &(j, lb) in &pb {
            if i >= 10 && j >= 10 {
                continue;
            }
            let sep = norm180(lb - la).abs();
            for (k, d) in ASPEKTY.iter().enumerate() {
                let mut orb = ORBY[k];
                if i < 2 || j < 2 {
                    orb += 1.0;
                }
                if i >= 10 || j >= 10 {
                    orb -= 1.0;
                }
                if i >= 5 && j >= 5 && i < 10 && j < 10 {
                    orb -= 1.0;
                }
                let od = (sep - d.uhel).abs();
                if od <= orb {
                    out.push(Aspekt { a: i, b: j, druh: k, orb: od, blizi: false });
                }
            }
        }
    }
    out
}

/// Do kterého domu `domy_z` padají planety (0 až 9) z mapy `planety_z`. Bez času narození (bez domů) vrací `None`.
pub fn planety_v_domech(domy_z: &Horoskop, planety_z: &Horoskop) -> Option<Vec<(usize, usize)>> {
    let d = domy_z.domy.as_ref()?;
    Some((0..10).map(|i| (i, dum_pro(planety_z.telesa[i].lon, &d.cusp))).collect())
}

/// Důležitost bodu pro řazení aspektů.
pub fn vaha(i: usize) -> f64 {
    match i {
        0 | 1 => 3.0,
        2 | 3 | 4 | 10 => 2.0,
        5 | 6 | 11 => 1.5,
        _ => 1.0,
    }
}

fn harmonicky(druh: usize) -> bool {
    druh == 1 || druh == 3
}

fn napjaty(druh: usize) -> bool {
    matches!(druh, 2 | 4 | 5)
}

/// Význam dvojice bodů ve vztahu (na pořadí osob nezáleží).
fn vyznam_dvojice(a: usize, b: usize) -> Option<&'static str> {
    let (x, y) = if a <= b { (a, b) } else { (b, a) };
    Some(match (x, y) {
        (0, 1) => "klasická vazba doplňování: vědomá vůle jednoho se potkává s city druhého",
        (0, 0) => "shoda nebo střet základních povah a životních směrů",
        (1, 1) => "citový rytmus, potřeba bezpečí a domácí návyky",
        (3, 4) => "přitažlivost a vášeň, touha a způsob, jak se láska projevuje v činech",
        (3, 3) => "společné hodnoty, vkus a způsob projevování náklonnosti",
        (4, 4) => "společná energie, soutěživost a to, jak se pár pouští do činnosti či sporu",
        (2, 2) => "dorozumění, způsob myšlení a komunikace",
        (0, 3) => "sympatie, obdiv a vzájemná přízeň",
        (1, 3) => "něha a citová vstřícnost",
        (0, 4) | (1, 4) => "popud k činu, ale i podrážděnost a prosazování se vůči sobě",
        (0, 6) | (1, 6) | (3, 6) | (4, 6) => "stabilita a závazek, ale i omezení, kritika a pocit tíhy",
        (0, 10) | (1, 10) | (3, 10) => "první dojem a pocit přirozeného sblížení",
        (5, 0) | (5, 1) | (5, 3) => "podpora, velkorysost a společný růst",
        _ => return None,
    })
}

fn charakter(druh: usize) -> &'static str {
    match druh {
        0 => "Spojení je silné; zda zesiluje souznění, nebo tlak, záleží na povaze obou principů.",
        1 => "Souznění je příležitost, která se rozvine, když se o ni pár zasadí.",
        3 => "Souznění je přirozené a obvykle nevyžaduje velké úsilí.",
        2 => "Vzniká napětí, které může být zdrojem přitažlivosti i střetů a vyžaduje vstřícnost.",
        4 => "Principy k sobě zpočátku příliš nesedí a vyžadují vzájemné přizpůsobení.",
        _ => "Jde o polaritu: oba se navzájem zrcadlí a hledají rovnováhu mezi protiklady.",
    }
}

fn jmeno_bodu(i: usize) -> &'static str {
    nazev_bodu_aspektu(i)
}

fn des(x: f64) -> String {
    format!("{:.1}", x).replace('.', ",")
}

/// Textový výklad synastrie.
pub fn vyklad_synastrie(a: &Horoskop, b: &Horoskop) -> Vec<Oddil> {
    let mut out = Vec::new();
    let asp = aspekty_mezi(a, b);

    // Souhrn
    let (mut h, mut n, mut k) = (0, 0, 0);
    for x in &asp {
        if harmonicky(x.druh) {
            h += 1;
        } else if napjaty(x.druh) {
            n += 1;
        } else {
            k += 1;
        }
    }
    let mut s = vec![format!("Mezi oběma mapami je {} aspektů: {} harmonických (sextily a trigony), {} napjatých (kvadratury, opozice, kvinkunxy) a {} konjunkcí.", asp.len(), h, n, k)];
    s.push(if asp.is_empty() {
        "Mapy se téměř nedotýkají; vztah stojí spíše na jiných, než astrologických vazbách.".to_string()
    } else if h > n * 2 {
        "Převládá souznění, vztah se obvykle rozvíjí snadno, hrozí spíše pohodlnost.".to_string()
    } else if n > h * 2 {
        "Převládá napětí: vztah je dynamický a živý, ale vyžaduje trpělivost a otevřenou komunikaci.".to_string()
    } else {
        "Souznění a napětí jsou poměrně vyrovnané, což je u dlouhodobých vztahů běžné.".to_string()
    });
    let kontakt = |i: usize, j: usize| -> Option<&Aspekt> { asp.iter().filter(|x| (x.a == i && x.b == j) || (x.a == j && x.b == i)).min_by(|p, q| p.orb.partial_cmp(&q.orb).unwrap()) };
    for (i, j, popis) in [(0usize, 1usize, "Slunce a Měsíc"), (3, 4, "Venuše a Mars"), (1, 1, "Měsíc a Měsíc"), (2, 2, "Merkur a Merkur")] {
        let mut nejlepsi: Option<&Aspekt> = None;
        for (p, q) in [(i, j), (j, i)] {
            if let Some(x) = kontakt(p, q) {
                if nejlepsi.map(|n| x.orb < n.orb).unwrap_or(true) {
                    nejlepsi = Some(x);
                }
            }
        }
        if let Some(x) = nejlepsi {
            s.push(format!("{}: {} ({}), {}.", popis, ASPEKTY[x.druh].nazev, vyznam_dvojice(x.a, x.b).unwrap_or(""), if harmonicky(x.druh) { "souznění" } else if napjaty(x.druh) { "napětí" } else { "silné spojení" }));
        }
    }
    out.push(Oddil { nadpis: "Souhrn vztahu".into(), radky: s });

    // Klíčové vazby
    let mut radky_a: Vec<&Aspekt> = asp.iter().collect();
    radky_a.sort_by(|p, q| {
        let kp = vaha(p.a) * vaha(p.b) / (1.0 + p.orb);
        let kq = vaha(q.a) * vaha(q.b) / (1.0 + q.orb);
        kq.partial_cmp(&kp).unwrap()
    });
    let mut v = Vec::new();
    for x in radky_a.iter().take(12) {
        let tema = vyznam_dvojice(x.a, x.b).map(|t| format!(" Téma: {}.", t)).unwrap_or_default();
        v.push(format!(
            "{} (A) – {} – {} (B), odchylka {}°: {}.{} {}",
            jmeno_bodu(x.a),
            ASPEKTY[x.druh].nazev,
            jmeno_bodu(x.b),
            des(x.orb),
            ASPEKT_POPIS[x.druh],
            tema,
            charakter(x.druh)
        ));
    }
    if v.is_empty() {
        v.push("Mezi mapami nejsou výrazné aspekty.".into());
    }
    out.push(Oddil { nadpis: "Nejdůležitější vazby mezi mapami".into(), radky: v });

    // Planety v domech
    for (nadpis, domy_z, planety_z, kdo, koho) in [("Planety osoby B v domech osoby A", a, b, "B", "A"), ("Planety osoby A v domech osoby B", b, a, "A", "B")] {
        match planety_v_domech(domy_z, planety_z) {
            Some(p) => {
                let r: Vec<String> = p.iter().filter(|(i, _)| *i < 7).map(|(i, d)| format!("{} ({}) padá do {}. domu osoby {}: oblast „{}“.", PLANETY[*i].0, kdo, d, koho, DOMY[d - 1])).collect();
                out.push(Oddil { nadpis: nadpis.into(), radky: r });
            }
            None => out.push(Oddil { nadpis: nadpis.into(), radky: vec![format!("Pro osobu {} není znám čas narození, domy nelze určit.", koho)] }),
        }
    }
    out.push(Oddil {
        nadpis: "Upozornění".into(),
        radky: vec![format!("{} Synastrie nerozhoduje o tom, zda vztah „vyjde“: popisuje témata a dynamiku, kterou si pár může uvědomit.", UPOZORNENI)],
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::astro::*;

    fn mapa(r: i32, m: u32, d: u32, h: u32, cas: bool) -> Horoskop {
        spocti(jd_from_ymd_hm(r, m, d, h, 0), 50.08, 14.43, Soustava::Placidus, cas)
    }

    #[test]
    fn symetrie_a_b() {
        let a = mapa(1985, 3, 1, 8, true);
        let b = mapa(1990, 11, 20, 14, true);
        let mut x: Vec<(usize, usize, usize)> = aspekty_mezi(&a, &b).iter().map(|s| (s.a, s.b, s.druh)).collect();
        let mut y: Vec<(usize, usize, usize)> = aspekty_mezi(&b, &a).iter().map(|s| (s.b, s.a, s.druh)).collect();
        x.sort();
        y.sort();
        assert_eq!(x, y);
        assert!(!x.is_empty());
    }

    #[test]
    fn stejna_mapa_ma_planety_v_konjunkci() {
        let a = mapa(1985, 3, 1, 8, true);
        let asp = aspekty_mezi(&a, &a);
        for i in 0..10 {
            assert!(asp.iter().any(|x| x.a == i && x.b == i && x.druh == 0 && x.orb < 1e-9), "bod {i}");
        }
        // osa × osa se nepáruje
        assert!(!asp.iter().any(|x| x.a >= 10 && x.b >= 10));
    }

    #[test]
    fn domy_a_vyklad_bez_casu() {
        let a = mapa(1985, 3, 1, 8, true);
        let b = mapa(1990, 11, 20, 12, false);
        let p = planety_v_domech(&a, &b).unwrap();
        assert_eq!(p.len(), 10);
        assert!(p.iter().all(|(_, d)| (1..=12).contains(d)));
        assert!(planety_v_domech(&b, &a).is_none());
        let v = vyklad_synastrie(&a, &b);
        assert!(v.len() >= 5);
        assert!(v.iter().any(|o| o.radky.iter().any(|r| r.contains("není znám čas"))));
        assert!(!aspekty_mezi(&a, &b).iter().any(|x| x.b >= 10), "B nemá osy");
    }
}
