//! Tranzity: aktuální polohy planet vůči natální mapě a kalendář přesných dat aspektů.
//!
//! V aspektech je `Aspekt::a` tranzitní planeta (0 až 9) a `Aspekt::b` natální bod (0 až 9, 10 = ASC, 11 = MC).

use crate::astro::D2R;
use crate::horoskop::*;
use crate::texty::*;
use crate::vyklad::*;
use crate::vztahy::vaha;

/// Orb tranzitu podle planety (stupně).
const ORB_TR: [f64; 10] = [2.0, 1.0, 1.5, 1.5, 2.0, 2.5, 2.5, 2.0, 2.0, 2.0];

/// Aspekty, které se u tranzitů sledují: konjunkce, sextil, kvadratura, trigon, opozice.
pub const DRUHY: [usize; 5] = [0, 1, 2, 3, 5];

fn natalni_body(n: &Horoskop) -> Vec<(usize, f64)> {
    let mut v: Vec<(usize, f64)> = (0..10).map(|i| (i, n.telesa[i].lon)).collect();
    if let Some(d) = &n.domy {
        v.push((10, d.asc));
        v.push((11, d.mc));
    }
    v
}

/// Orb progresivních aspektů (stupně).
const ORB_PROG: [f64; 10] = [1.0; 10];

/// Aspekty tranzitních planet k bodům natální mapy.
pub fn aspekty_tranzit(natal: &Horoskop, tr: &Horoskop) -> Vec<Aspekt> {
    aspekty_vnejsi(natal, tr, &ORB_TR)
}

/// Aspekty progresivních planet k bodům natální mapy (užší orby než u tranzitů).
pub fn aspekty_progrese(natal: &Horoskop, prog: &Horoskop) -> Vec<Aspekt> {
    aspekty_vnejsi(natal, prog, &ORB_PROG)
}

/// Co představuje druhá (vnější) mapa vůči první.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Druh {
    /// dvě rovnocenné mapy (synastrie, natál a revoluce): `Aspekt::a` patří první, `Aspekt::b` druhé mapě
    Mezi,
    Tranzit,
    Progrese,
}

/// Longituda bodu mapy: planeta (0 až 9), ASC (10) nebo MC (11).
pub fn lon_bodu(h: &Horoskop, i: usize) -> f64 {
    if i < 10 { h.telesa[i].lon } else if i == 10 { h.domy.as_ref().unwrap().asc } else { h.domy.as_ref().unwrap().mc }
}

/// Aspekty mezi první mapou (vnitřní) a druhou (vnější) s longitudami (vnitřní, vnější) pro kreslení.
/// U tranzitů a progresí je `Aspekt::a` planeta vnější mapy a `Aspekt::b` bod vnitřní.
pub fn aspekty_kola(h: &Horoskop, druha: &Horoskop, druh: Druh) -> Vec<(Aspekt, f64, f64)> {
    match druh {
        Druh::Mezi => crate::vztahy::aspekty_mezi(h, druha).into_iter().map(|a| (a, lon_bodu(h, a.a), lon_bodu(druha, a.b))).collect(),
        Druh::Tranzit => aspekty_tranzit(h, druha).into_iter().map(|a| (a, lon_bodu(h, a.b), lon_bodu(druha, a.a))).collect(),
        Druh::Progrese => aspekty_progrese(h, druha).into_iter().map(|a| (a, lon_bodu(h, a.b), lon_bodu(druha, a.a))).collect(),
    }
}

fn aspekty_vnejsi(natal: &Horoskop, tr: &Horoskop, orby: &[f64; 10]) -> Vec<Aspekt> {
    let mut out = Vec::new();
    for i in 0..10 {
        let (lt, vt) = (tr.telesa[i].lon, tr.telesa[i].rychlost);
        for (j, ln) in natalni_body(natal) {
            let sep = norm180(ln - lt).abs();
            for &k in &DRUHY {
                let d = &ASPEKTY[k];
                let orb = if k == 1 { orby[i] * 0.75 } else { orby[i] };
                let od = (sep - d.uhel).abs();
                if od <= orb {
                    let sep2 = norm180(ln - (lt + vt * 0.01)).abs();
                    out.push(Aspekt { a: i, b: j, druh: k, orb: od, blizi: (sep2 - d.uhel).abs() < od });
                }
            }
        }
    }
    out
}

/// Jedno přesné dovršení aspektu v kalendáři.
#[derive(Clone, Copy, Debug)]
pub struct Udalost {
    pub jd_ut: f64,
    pub planeta: usize,
    pub bod: usize,
    pub druh: usize,
    /// tranzitní planeta je v tu chvíli zpětná
    pub zpetny: bool,
    /// pořadí průchodu a jejich počet (u zpětného chodu jsou až tři průchody)
    pub pruchod: (usize, usize),
}

/// Které tranzitní planety se v kalendáři sledují (Jupiter až Pluto vždy).
#[derive(Clone, Copy, Debug)]
pub struct Moznosti {
    pub mesic: bool,
    pub rychle: bool,
}

/// Kalendář přesných dat aspektů tranzitních planet k natální mapě v období od `od` do `do_` (juliánská data UT).
pub fn kalendar(natal: &Horoskop, od: f64, do_: f64, m: &Moznosti) -> Vec<Udalost> {
    let planety: Vec<usize> = (0..10).filter(|&i| match i {
        1 => m.mesic,
        0 | 2 | 3 | 4 => m.rychle,
        _ => true,
    }).collect();
    if do_ <= od || planety.is_empty() {
        return Vec::new();
    }
    // denní vzorky poloh
    let mut jd = Vec::new();
    let mut t = od;
    while t < do_ {
        jd.push(t);
        t += 1.0;
    }
    jd.push(do_);
    let lon: Vec<[f64; 10]> = jd.iter().map(|&x| {
        let p = polohy(x);
        let mut a = [0.0; 10];
        for i in 0..10 {
            a[i] = p[i].lon;
        }
        a
    }).collect();
    let mut out: Vec<Udalost> = Vec::new();
    let mut klic: Vec<(usize, usize, usize, i64)> = Vec::new();
    for &i in &planety {
        for (j, ln) in natalni_body(natal) {
            for &k in &DRUHY {
                let uhel = ASPEKTY[k].uhel;
                let mut cile = vec![norm360(ln + uhel)];
                if uhel != 0.0 && uhel != 180.0 {
                    cile.push(norm360(ln - uhel));
                }
                for c in cile {
                    for s in 0..jd.len() - 1 {
                        let (f0, f1) = (norm180(lon[s][i] - c), norm180(lon[s + 1][i] - c));
                        if !((f0 < 0.0 && f1 >= 0.0) || (f0 > 0.0 && f1 <= 0.0)) || f0.abs() + f1.abs() > 60.0 {
                            continue;
                        }
                        let (mut lo, mut hi) = (jd[s], jd[s + 1]);
                        for _ in 0..30 {
                            let mid = 0.5 * (lo + hi);
                            let fm = norm180(polohy(mid)[i].lon - c);
                            if (fm < 0.0) == (f0 < 0.0) {
                                lo = mid;
                            } else {
                                hi = mid;
                            }
                        }
                        let tt = 0.5 * (lo + hi);
                        let zpetny = polohy(tt)[i].rychlost < 0.0;
                        out.push(Udalost { jd_ut: tt, planeta: i, bod: j, druh: k, zpetny, pruchod: (1, 1) });
                        klic.push((i, j, k, (c * 1e4).round() as i64));
                    }
                }
            }
        }
    }
    // pořadí průchodů téhož aspektu v rámci jednoho zpětného pohybu (shluk událostí blízko sebe)
    const MEZERA: [f64; 10] = [0.0, 0.0, 40.0, 60.0, 100.0, 250.0, 250.0, 250.0, 250.0, 250.0];
    let mut idx: Vec<usize> = (0..out.len()).collect();
    idx.sort_by(|&a, &b| (klic[a], out[a].jd_ut).partial_cmp(&(klic[b], out[b].jd_ut)).unwrap());
    let mut z = 0;
    while z < idx.len() {
        let mut k = z + 1;
        while k < idx.len() && klic[idx[k]] == klic[idx[z]] && out[idx[k]].jd_ut - out[idx[k - 1]].jd_ut <= MEZERA[out[idx[z]].planeta] {
            k += 1;
        }
        for (n, &e) in idx[z..k].iter().enumerate() {
            out[e].pruchod = (n + 1, k - z);
        }
        z = k;
    }
    out.sort_by(|a, b| a.jd_ut.partial_cmp(&b.jd_ut).unwrap());
    out
}

const TEMA_TRANZITU: [&str; 10] = [
    "zaměření pozornosti a vitality na dané téma (působí zhruba den až dva)",
    "krátkodobá nálada a citová reakce (hodiny)",
    "rozhovory, dokumenty, zprávy a drobné cesty",
    "vztahy, příjemná setkání, peníze a vkus",
    "energie, spěch a aktivita, ale i podrážděnost a spory",
    "příležitosti, růst, přízeň okolností a rozšíření",
    "zkouška, odpovědnost, omezení a dozrávání (působí týdny až měsíce)",
    "náhlé změny, osvobození a nečekané události",
    "rozostření, ideály a intuice, ale i nejasnost a klam",
    "hluboká proměna, krize a obnova, boj o moc",
];

fn charakter_tranzitu(druh: usize) -> &'static str {
    match druh {
        0 => "Podnět je silný a zřetelný; podle povahy planet přináší příležitost, nebo tlak.",
        1 => "Mírná příležitost, kterou je třeba aktivně využít.",
        2 => "Napětí, které tlačí k činu; obvykle přináší překážky a nutnost je řešit.",
        3 => "Příznivý, plynulý vliv; věci jdou snáze.",
        _ => "Konfrontace s vnějšími okolnostmi nebo lidmi; je třeba hledat rovnováhu a kompromis.",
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

fn vaha_tranzitu(i: usize) -> f64 {
    match i {
        9 | 6 => 3.0,
        7 | 8 => 2.5,
        5 => 2.0,
        0 | 4 => 1.5,
        2 | 3 => 1.0,
        _ => 0.5,
    }
}

/// Textový výklad tranzitů pro daný okamžik (`tr` je mapa spočtená pro datum tranzitů).
pub fn vyklad_tranzitu(natal: &Horoskop, tr: &Horoskop) -> Vec<Oddil> {
    let mut out = Vec::new();
    let asp = aspekty_tranzit(natal, tr);
    let mut v: Vec<&Aspekt> = asp.iter().collect();
    v.sort_by(|p, q| {
        let kp = vaha_tranzitu(p.a) * vaha(p.b) / (1.0 + p.orb);
        let kq = vaha_tranzitu(q.a) * vaha(q.b) / (1.0 + q.orb);
        kq.partial_cmp(&kp).unwrap()
    });
    let mut r = Vec::new();
    for a in v.iter().take(12) {
        let zp = if tr.telesa[a.a].rychlost < 0.0 { ", tranzitní planeta je zpětná" } else { "" };
        r.push(format!(
            "Tranzitní {} – {} – natální {}, odchylka {}°, {}{}: téma „{}“ se dotýká oblasti „{}“. {}",
            PLANETY[a.a].0,
            ASPEKTY[a.druh].nazev,
            nazev_bodu_aspektu(a.b),
            des(a.orb),
            if a.blizi { "blíží se přesnosti" } else { "vzdaluje se" },
            zp,
            TEMA_TRANZITU[a.a],
            funkce_bodu(a.b),
            charakter_tranzitu(a.druh)
        ));
    }
    if r.is_empty() {
        r.push("V tento okamžik nejsou žádné těsné tranzity k natální mapě.".into());
    }
    out.push(Oddil { nadpis: "Nejdůležitější tranzity".into(), radky: r });

    if natal.domy.is_some() {
        let r: Vec<String> = (4..10)
            .filter_map(|i| cislo_domu(natal, tr.telesa[i].lon).map(|d| format!("Tranzitní {} je v natálním {}. domě: zdůrazněna je oblast „{}“.", PLANETY[i].0, d, DOMY[d - 1])))
            .collect();
        out.push(Oddil { nadpis: "Tranzitní planety v natálních domech (Mars až Pluto)".into(), radky: r });
    }
    let zp: Vec<&str> = (2..10).filter(|&i| tr.telesa[i].rychlost < 0.0).map(|i| PLANETY[i].0).collect();
    if !zp.is_empty() {
        out.push(Oddil { nadpis: "Zpětný chod v tomto období".into(), radky: vec![format!("Zpětné planety: {}. {}", zp.join(", "), ZPETNY)] });
    }
    out.push(Oddil {
        nadpis: "Upozornění".into(),
        radky: vec![format!("{} Tranzity popisují témata a časování, ne jisté události. Pomalé planety působí dlouho před přesným aspektem i po něm.", UPOZORNENI)],
    });
    out
}

/// Pomocná funkce pro kreslení: tranzitní planeta jako úhel v radiánech od zadané reference.
pub fn uhel(lon: f64, ref_lon: f64) -> f64 {
    std::f64::consts::PI + (lon - ref_lon) * D2R
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::astro::*;

    fn natal() -> Horoskop {
        spocti(jd_from_ymd_hm(1985, 3, 1, 7, 15), 50.08, 14.43, Soustava::Placidus, true)
    }

    #[test]
    fn tranzit_natalni_mapy_je_konjunkce() {
        let n = natal();
        let asp = aspekty_tranzit(&n, &n);
        for i in 0..10 {
            assert!(asp.iter().any(|x| x.a == i && x.b == i && x.druh == 0 && x.orb < 1e-9), "planeta {i}");
        }
    }

    #[test]
    fn kalendar_je_presny_a_serazeny() {
        let n = natal();
        let od = jd_from_ymd_hm(2026, 1, 1, 0, 0);
        let do_ = jd_from_ymd_hm(2027, 1, 1, 0, 0);
        let k = kalendar(&n, od, do_, &Moznosti { mesic: false, rychle: true });
        assert!(k.len() > 100, "{}", k.len());
        assert!(k.windows(2).all(|w| w[0].jd_ut <= w[1].jd_ut));
        let nat = natalni_body(&n);
        for u in &k {
            let ln = nat.iter().find(|(j, _)| *j == u.bod).unwrap().1;
            let lt = polohy(u.jd_ut)[u.planeta].lon;
            let ds = norm180(lt - ln).abs();
            assert!((ds - ASPEKTY[u.druh].uhel).abs() < 0.002, "{:?}: {} vs {}", u, ds, ASPEKTY[u.druh].uhel);
            assert!(u.jd_ut >= od && u.jd_ut <= do_);
        }
        // Slunce se vrací na natální polohu kolem narozenin (1. 3.)
        let sl: Vec<_> = k.iter().filter(|u| u.planeta == 0 && u.bod == 0 && u.druh == 0).collect();
        assert_eq!(sl.len(), 1);
        let (y, m, d, _, _, _) = crate::cas::jd_na_mistni(sl[0].jd_ut, &crate::cas::Pasmo::Pevne(0));
        assert_eq!((y, m), (2026, 3));
        assert!(d == 1 || d == 2, "{d}");
    }

    #[test]
    fn navrat_saturnu_ma_pruchody() {
        let n = spocti(jd_from_ymd_hm(2000, 1, 1, 12, 0), 50.08, 14.43, Soustava::Placidus, false);
        let od = jd_from_ymd_hm(2028, 10, 1, 0, 0);
        let do_ = jd_from_ymd_hm(2030, 12, 31, 0, 0);
        let k = kalendar(&n, od, do_, &Moznosti { mesic: false, rychle: false });
        let s: Vec<_> = k.iter().filter(|u| u.planeta == 6 && u.bod == 6 && u.druh == 0).collect();
        assert!(!s.is_empty() && s.len() <= 3, "{}", s.len());
        assert!(s.iter().all(|u| u.pruchod.1 == s.len()));
        let (r, _, _, _, _, _) = crate::cas::jd_na_mistni(s[0].jd_ut, &crate::cas::Pasmo::Pevne(0));
        assert!(r == 2029 || r == 2030, "{r}");
    }

    #[test]
    fn vyklad_ma_obsah() {
        let n = natal();
        let tr = spocti(jd_from_ymd_hm(2026, 12, 5, 12, 0), 50.08, 14.43, Soustava::Placidus, false);
        let v = vyklad_tranzitu(&n, &tr);
        assert!(v.len() >= 3);
        assert_eq!(v[0].nadpis, "Nejdůležitější tranzity");
    }
}
