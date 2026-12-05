//! Výpočty pro horoskop: tropické geocentrické polohy, ascendent a medium coeli, domy a aspekty.
//! Přesnost je řádově obloukové minuty (polohy planet z Keplerových elementů JPL, Měsíc z řady Meeus).

use crate::astro::*;

pub const POCET_TELES: usize = 11;
/// Pořadí těles: Slunce, Měsíc, Merkur, Venuše, Mars, Jupiter, Saturn, Uran, Neptun, Pluto, severní měsíční uzel.
pub const UZEL: usize = 10;

pub fn norm360(x: f64) -> f64 {
    let r = x % 360.0;
    if r < 0.0 { r + 360.0 } else { r }
}
pub fn norm180(x: f64) -> f64 {
    let r = norm360(x);
    if r > 180.0 { r - 360.0 } else { r }
}

/// ΔT = TT − UT v sekundách (Espenak a Meeus), rok jako desetinné číslo.
pub fn delta_t(y: f64) -> f64 {
    if y < 1860.0 {
        let t = y.max(1800.0) - 1800.0;
        13.72 - 0.332447 * t + 0.0068612 * t.powi(2) + 0.0041116 * t.powi(3) - 0.00037436 * t.powi(4) + 0.0000121272 * t.powi(5) - 0.0000001699 * t.powi(6) + 0.000000000875 * t.powi(7)
    } else if y < 1900.0 {
        let t = y - 1860.0;
        7.62 + 0.5737 * t - 0.251754 * t.powi(2) + 0.01680668 * t.powi(3) - 0.0004473624 * t.powi(4) + t.powi(5) / 233174.0
    } else if y < 1920.0 {
        let t = y - 1900.0;
        -2.79 + 1.494119 * t - 0.0598939 * t.powi(2) + 0.0061966 * t.powi(3) - 0.000197 * t.powi(4)
    } else if y < 1941.0 {
        let t = y - 1920.0;
        21.20 + 0.84493 * t - 0.076100 * t.powi(2) + 0.0020936 * t.powi(3)
    } else if y < 1961.0 {
        let t = y - 1950.0;
        29.07 + 0.407 * t - t.powi(2) / 233.0 + t.powi(3) / 2547.0
    } else if y < 1986.0 {
        let t = y - 1975.0;
        45.45 + 1.067 * t - t.powi(2) / 260.0 - t.powi(3) / 718.0
    } else if y < 2005.0 {
        let t = y - 2000.0;
        63.86 + 0.3345 * t - 0.060374 * t.powi(2) + 0.0017275 * t.powi(3) + 0.000651814 * t.powi(4) + 0.00002373599 * t.powi(5)
    } else {
        let t = y.min(2050.0) - 2000.0;
        62.92 + 0.32217 * t + 0.005589 * t.powi(2)
    }
}

pub fn jd_tt_z_ut(jd_ut: f64) -> f64 {
    jd_ut + delta_t(2000.0 + (jd_ut - 2_451_545.0) / 365.25) / 86400.0
}

/// Nutace (Δψ, Δε) ve stupních, hlavní členy.
pub fn nutace(t: f64) -> (f64, f64) {
    let om = (125.04452 - 1934.136261 * t) * D2R;
    let l = (280.4665 + 36000.7698 * t) * D2R;
    let lp = (218.3165 + 481267.8813 * t) * D2R;
    let dpsi = (-17.20 * om.sin() - 1.32 * (2.0 * l).sin() - 0.23 * (2.0 * lp).sin() + 0.21 * (2.0 * om).sin()) / 3600.0;
    let deps = (9.20 * om.cos() + 0.57 * (2.0 * l).cos() + 0.10 * (2.0 * lp).cos() - 0.09 * (2.0 * om).cos()) / 3600.0;
    (dpsi, deps)
}

/// Střední sklon ekliptiky ve stupních.
pub fn sklon_stredni(t: f64) -> f64 {
    23.439_291_1 - 0.013_004_2 * t - 1.64e-7 * t * t + 5.04e-7 * t * t * t
}

fn precese(t: f64) -> f64 {
    (5028.796195 * t + 1.1054348 * t * t) / 3600.0
}

fn zeme(jd_tt: f64) -> V3 {
    let t = centuries(jd_tt);
    let emb = PLANETS[2].position_at(t, None);
    let m = moon_geo(t);
    let k = 1.0 / 82.30057;
    [emb[0] - m[0] * k, emb[1] - m[1] * k, emb[2] - m[2] * k]
}

fn helio(b: usize, jd_tt: f64) -> V3 {
    let t = centuries(jd_tt);
    match b {
        2 => PLANETS[0].position_at(t, None),
        3 => PLANETS[1].position_at(t, None),
        4 => PLANETS[3].position_at(t, None),
        5 => PLANETS[4].position_at(t, None),
        6 => PLANETS[5].position_at(t, None),
        7 => PLANETS[6].position_at(t, None),
        8 => PLANETS[7].position_at(t, None),
        _ => PLUTO.position_at(t, None),
    }
}

fn lon_lat(v: V3) -> (f64, f64) {
    ((v[1].atan2(v[0]) / D2R), (v[2] / (v[0] * v[0] + v[1] * v[1]).sqrt()).atan() / D2R)
}

/// Empirická korekce délky Jupiteru a Saturnu (stupně) k Keplerovým elementům JPL.
/// Koeficienty jsou proložené odchylky vůči JPL Horizons v letech 1900-2050 (po dvou letech),
/// mimo tento rozsah se drží krajní hodnota. Po korekci je odchylka do cca 0,02 stupně.
const KOR_JUPITER: (f64, f64, &[(f64, f64, f64)]) = (-0.0025373, -0.00047257, &[
    (0.100679405, 0.0437750, -0.0325016),
    (0.016380960, 0.0089447, -0.0317693),
    (0.066720663, -0.0193388, -0.0158023),
    (0.050339703, -0.0245880, 0.0052503),
    (0.184977851, 0.0012781, -0.0081640),
    (0.083101623, 0.0054083, -0.0030042),
    (0.117060366, 0.0040948, 0.0010531),
    (0.151019108, -0.0007961, -0.0033488),
]);
const KOR_SATURN: (f64, f64, &[(f64, f64, f64)]) = (0.0269846, 0.00139828, &[
    (0.016380960, -0.0320697, 0.1065321),
    (0.035155564, -0.0215758, 0.0463767),
    (0.032761921, 0.0122596, 0.1394999),
    (0.050339703, 0.0068108, 0.0104054),
    (0.100679405, -0.0086909, 0.0046249),
    (0.067917485, -0.0032764, -0.0094374),
    (0.033958742, 0.0422252, -0.1803499),
    (0.017577782, 0.0190357, 0.0072288),
    (0.084298445, 0.0000809, 0.0046181),
]);

fn korekce(k: &(f64, f64, &[(f64, f64, f64)]), jd_tt: f64) -> f64 {
    let t = ((jd_tt - 2_451_545.0) / 365.25).clamp(-100.0, 50.0);
    let mut s = k.0 + k.1 * t;
    for (f, a, b) in k.2 {
        let w = 2.0 * std::f64::consts::PI * f * t;
        s += a * w.sin() + b * w.cos();
    }
    s
}

/// Zdánlivá ekliptikální délka (střední rovnodennost data, bez nutace) v době `jd_tt`.
pub fn delka_stredni(b: usize, jd_tt: f64) -> f64 {
    let t = centuries(jd_tt);
    let p = precese(t);
    let e = zeme(jd_tt);
    let (lsun, _) = lon_lat([-e[0], -e[1], -e[2]]);
    let kappa = 20.49552 / 3600.0;
    match b {
        0 => norm360(lsun + p - kappa),
        1 => {
            let m = moon_geo(t);
            norm360(lon_lat(m).0)
        }
        UZEL => norm360(125.0445479 - 1934.1362891 * t + 0.0020754 * t * t + t * t * t / 467_441.0),
        _ => {
            let mut tau = 0.0;
            let mut g = [0.0; 3];
            for _ in 0..4 {
                let pl = helio(b, jd_tt - tau);
                g = [pl[0] - e[0], pl[1] - e[1], pl[2] - e[2]];
                tau = norm(g) * 0.005_775_518_3;
            }
            let (l, beta) = lon_lat(g);
            let ab = -kappa * ((lsun - l) * D2R).cos() / (beta * D2R).cos();
            let kor = match b {
                5 => korekce(&KOR_JUPITER, jd_tt),
                6 => korekce(&KOR_SATURN, jd_tt),
                _ => 0.0,
            };
            norm360(l + p + ab + kor)
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Teleso {
    /// délka v tropickém zvěrokruhu (pravá rovnodennost data), stupně
    pub lon: f64,
    /// rychlost ve stupních za den (záporná = zpětný chod)
    pub rychlost: f64,
}

/// Polohy všech těles pro okamžik `jd_ut` (světový čas).
pub fn polohy(jd_ut: f64) -> [Teleso; POCET_TELES] {
    let jd_tt = jd_tt_z_ut(jd_ut);
    let (dpsi, _) = nutace(centuries(jd_tt));
    let mut out = [Teleso { lon: 0.0, rychlost: 0.0 }; POCET_TELES];
    for b in 0..POCET_TELES {
        let l = norm360(delka_stredni(b, jd_tt) + dpsi);
        let h = 0.25;
        let r = norm180(delka_stredni(b, jd_tt + h) - delka_stredni(b, jd_tt - h)) / (2.0 * h);
        out[b] = Teleso { lon: l, rychlost: r };
    }
    out
}

/// Pravý sklon ekliptiky ve stupních.
pub fn sklon_pravy(jd_tt: f64) -> f64 {
    let t = centuries(jd_tt);
    sklon_stredni(t) + nutace(t).1
}

/// Zdánlivý hvězdný čas v Greenwichi ve stupních.
pub fn hvezdny_cas_greenwich(jd_ut: f64) -> f64 {
    let t = centuries(jd_ut);
    let gmst = 280.460_618_37 + 360.985_647_366_29 * (jd_ut - 2_451_545.0) + 0.000_387_933 * t * t - t * t * t / 38_710_000.0;
    let jd_tt = jd_tt_z_ut(jd_ut);
    let (dpsi, _) = nutace(centuries(jd_tt));
    norm360(gmst + dpsi * (sklon_pravy(jd_tt) * D2R).cos())
}

// ---------------------------------------------------------------------------
// Domy
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Soustava {
    Placidus,
    Koch,
    Regiomontanus,
    Rovnodomni,
    CeleZnameni,
    Porphyry,
}

impl Soustava {
    pub const VSE: [Soustava; 6] = [Soustava::Placidus, Soustava::Koch, Soustava::Regiomontanus, Soustava::Rovnodomni, Soustava::CeleZnameni, Soustava::Porphyry];
    pub fn nazev(self) -> &'static str {
        match self {
            Soustava::Placidus => "Placidus",
            Soustava::Koch => "Koch",
            Soustava::Regiomontanus => "Regiomontanus",
            Soustava::Rovnodomni => "Rovnodomní (od ASC)",
            Soustava::CeleZnameni => "Celá znamení",
            Soustava::Porphyry => "Porphyrius",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Domy {
    /// počátky domů 1 až 12 (index 0 = 1. dům), stupně
    pub cusp: [f64; 12],
    pub asc: f64,
    pub mc: f64,
    /// použitá soustava (u polárních šířek se Placidus a Koch nahradí Porphyriem)
    pub soustava: Soustava,
    pub nahrazeno: bool,
}

pub fn asc_z_ramc(ramc: f64, lat: f64, eps: f64) -> f64 {
    let th = ramc * D2R;
    let e = eps * D2R;
    let y = th.cos();
    let x = -(th.sin() * e.cos() + (lat * D2R).tan() * e.sin());
    norm360(y.atan2(x) / D2R)
}

pub fn mc_z_ramc(ramc: f64, eps: f64) -> f64 {
    let th = ramc * D2R;
    norm360(th.sin().atan2(th.cos() * (eps * D2R).cos()) / D2R)
}

fn delka_z_ra(ra: f64, eps: f64) -> f64 {
    let a = ra * D2R;
    norm360(a.sin().atan2(a.cos() * (eps * D2R).cos()) / D2R)
}

fn placidus_cusp(ramc: f64, lat: f64, eps: f64, dum: u8) -> f64 {
    let mut ra = ramc
        + match dum {
            11 => 30.0,
            12 => 60.0,
            2 => 120.0,
            _ => 150.0,
        };
    for _ in 0..100 {
        let lam = delka_z_ra(ra, eps) * D2R;
        let dec = ((eps * D2R).sin() * lam.sin()).asin();
        let sda = (-(lat * D2R).tan() * dec.tan()).clamp(-1.0, 1.0).acos() / D2R;
        let nra = ramc
            + match dum {
                11 => sda / 3.0,
                12 => 2.0 * sda / 3.0,
                2 => 180.0 - 2.0 * (180.0 - sda) / 3.0,
                _ => 180.0 - (180.0 - sda) / 3.0,
            };
        let d = norm180(nra - ra).abs();
        ra = nra;
        if d < 1e-11 {
            break;
        }
    }
    delka_z_ra(ra, eps)
}

fn regiomontanus_cusp(ramc: f64, lat: f64, eps: f64, a: f64) -> f64 {
    let (th, ph, e, a) = (ramc * D2R, lat * D2R, eps * D2R, a * D2R);
    let (n1, n2, n3) = (ph.cos() * a.sin(), ph.cos() * a.cos(), ph.sin() * a.sin());
    let aa = n1 * th.cos() + n2 * th.sin();
    let bb = n1 * e.cos() * th.sin() - n2 * e.cos() * th.cos() + n3 * e.sin();
    let l1 = norm360((-aa).atan2(bb) / D2R);
    let l2 = norm360(l1 + 180.0);
    let l0 = delka_z_ra(ramc + a / D2R, eps);
    if norm180(l1 - l0).abs() < norm180(l2 - l0).abs() { l1 } else { l2 }
}

pub fn domy_z_ramc(ramc: f64, eps: f64, lat: f64, s: Soustava) -> Domy {
    let asc = asc_z_ramc(ramc, lat, eps);
    let mc = mc_z_ramc(ramc, eps);
    let mut soust = s;
    let mut nahrazeno = false;
    if matches!(s, Soustava::Placidus | Soustava::Koch) && lat.abs() > 90.0 - eps - 0.5 {
        soust = Soustava::Porphyry;
        nahrazeno = true;
    }
    let mut c = [0.0; 12];
    c[0] = asc;
    c[9] = mc;
    match soust {
        Soustava::Placidus => {
            c[10] = placidus_cusp(ramc, lat, eps, 11);
            c[11] = placidus_cusp(ramc, lat, eps, 12);
            c[1] = placidus_cusp(ramc, lat, eps, 2);
            c[2] = placidus_cusp(ramc, lat, eps, 3);
        }
        Soustava::Koch => {
            let sind = (mc * D2R).sin() * (eps * D2R).sin();
            let cosd = (1.0 - sind * sind).sqrt();
            let ad3 = ((lat * D2R).tan() * sind / cosd).clamp(-1.0, 1.0).asin() / D2R / 3.0;
            c[10] = asc_z_ramc(ramc - 60.0 - 2.0 * ad3, lat, eps);
            c[11] = asc_z_ramc(ramc - 30.0 - ad3, lat, eps);
            c[1] = asc_z_ramc(ramc + 30.0 + ad3, lat, eps);
            c[2] = asc_z_ramc(ramc + 60.0 + 2.0 * ad3, lat, eps);
        }
        Soustava::Regiomontanus => {
            c[10] = regiomontanus_cusp(ramc, lat, eps, 30.0);
            c[11] = regiomontanus_cusp(ramc, lat, eps, 60.0);
            c[1] = regiomontanus_cusp(ramc, lat, eps, 120.0);
            c[2] = regiomontanus_cusp(ramc, lat, eps, 150.0);
        }
        Soustava::Porphyry => {
            let d1 = norm360(asc - mc);
            c[10] = norm360(mc + d1 / 3.0);
            c[11] = norm360(mc + 2.0 * d1 / 3.0);
            let d2 = 180.0 - d1;
            c[1] = norm360(asc + d2 / 3.0);
            c[2] = norm360(asc + 2.0 * d2 / 3.0);
        }
        Soustava::Rovnodomni => {
            for (k, v) in c.iter_mut().enumerate() {
                *v = norm360(asc + 30.0 * k as f64);
            }
        }
        Soustava::CeleZnameni => {
            let z = (asc / 30.0).floor() * 30.0;
            for (k, v) in c.iter_mut().enumerate() {
                *v = norm360(z + 30.0 * k as f64);
            }
        }
    }
    if !matches!(soust, Soustava::Rovnodomni | Soustava::CeleZnameni) {
        for (k, o) in [(3usize, 9usize), (4, 10), (5, 11), (6, 0), (7, 1), (8, 2)] {
            c[k] = norm360(c[o] + 180.0);
        }
    }
    Domy { cusp: c, asc, mc, soustava: soust, nahrazeno }
}

/// Domy pro okamžik `jd_ut`, zeměpisnou šířku a délku (východní kladná) ve stupních.
pub fn domy(jd_ut: f64, lat: f64, lon: f64, s: Soustava) -> Domy {
    let ramc = norm360(hvezdny_cas_greenwich(jd_ut) + lon);
    domy_z_ramc(ramc, sklon_pravy(jd_tt_z_ut(jd_ut)), lat, s)
}

/// Číslo domu (1 až 12) pro délku `lon`.
pub fn dum_pro(lon: f64, cusp: &[f64; 12]) -> usize {
    for k in 0..12 {
        let a = cusp[k];
        let b = cusp[(k + 1) % 12];
        if norm360(lon - a) < norm360(b - a) {
            return k + 1;
        }
    }
    1
}

// ---------------------------------------------------------------------------
// Aspekty
// ---------------------------------------------------------------------------

pub struct DruhAspektu {
    pub nazev: &'static str,
    pub uhel: f64,
    pub orb: f64,
}

pub const ASPEKTY: [DruhAspektu; 6] = [
    DruhAspektu { nazev: "konjunkce", uhel: 0.0, orb: 8.0 },
    DruhAspektu { nazev: "sextil", uhel: 60.0, orb: 5.0 },
    DruhAspektu { nazev: "kvadratura", uhel: 90.0, orb: 7.0 },
    DruhAspektu { nazev: "trigon", uhel: 120.0, orb: 7.0 },
    DruhAspektu { nazev: "kvinkunx", uhel: 150.0, orb: 3.0 },
    DruhAspektu { nazev: "opozice", uhel: 180.0, orb: 8.0 },
];

#[derive(Clone, Copy, Debug)]
pub struct Aspekt {
    /// indexy bodů: 0 až 9 planety, 10 = ASC, 11 = MC
    pub a: usize,
    pub b: usize,
    pub druh: usize,
    /// odchylka od přesného aspektu ve stupních
    pub orb: f64,
    /// blíží se k přesnosti (jen mezi planetami)
    pub blizi: bool,
}

/// Aspekty mezi planetami (0 až 9) a osami (ASC = 10, MC = 11).
pub fn aspekty(t: &[Teleso; POCET_TELES], asc: Option<f64>, mc: Option<f64>) -> Vec<Aspekt> {
    let mut body: Vec<(usize, f64, f64)> = (0..10).map(|i| (i, t[i].lon, t[i].rychlost)).collect();
    if let (Some(a), Some(m)) = (asc, mc) {
        body.push((10, a, 0.0));
        body.push((11, m, 0.0));
    }
    let mut out = Vec::new();
    for i in 0..body.len() {
        for j in i + 1..body.len() {
            let (a, la, va) = body[i];
            let (b, lb, vb) = body[j];
            if a >= 10 && b >= 10 {
                continue;
            }
            let sep = norm180(lb - la).abs();
            for (k, d) in ASPEKTY.iter().enumerate() {
                let mut orb = d.orb;
                if a < 2 || b < 2 {
                    orb += 1.0;
                }
                if a >= 10 || b >= 10 {
                    orb -= 1.0;
                }
                if a >= 5 && b >= 5 && a < 10 && b < 10 {
                    orb -= 1.0;
                }
                let od = (sep - d.uhel).abs();
                if od <= orb {
                    let h = 0.01;
                    let sep2 = norm180((lb + vb * h) - (la + va * h)).abs();
                    let blizi = (sep2 - d.uhel).abs() < od;
                    out.push(Aspekt { a, b, druh: k, orb: od, blizi });
                }
            }
        }
    }
    out
}

pub fn znameni(lon: f64) -> usize {
    (norm360(lon) / 30.0).floor() as usize % 12
}

/// Stupně a minuty uvnitř znamení.
pub fn stupne_minuty(lon: f64) -> (u32, u32) {
    let v = norm360(lon) % 30.0;
    let mut s = v.floor() as u32;
    let mut m = ((v - v.floor()) * 60.0).floor() as u32;
    if m >= 60 {
        m = 0;
        s += 1;
    }
    (s, m)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Referenční zdánlivé délky z JPL Horizons (geocentricky, ekliptika a střední rovnodennost data):
    // 1950-01-01 00:00 UT, 1985-01-01 00:00 UT, 2000-01-01 12:00 UT, 2023-02-25 00:00 UT
    const JD: [f64; 4] = [2_433_282.5, 2_446_066.5, 2_451_545.0, 2_460_000.5];
    // pořadí těles: Slunce, Měsíc, Merkur, Venuše, Mars, Jupiter, Saturn, Uran, Neptun, Pluto
    const REF: [[f64; 4]; 10] = [
        [280.0048301, 280.5164197, 280.3689092, 336.1069297],
        [61.4154091, 29.7009775, 223.3237860, 38.6478089],
        [299.4472523, 257.9738387, 271.8892699, 320.1691055],
        [316.9794775, 326.3544043, 241.5657794, 5.7381784],
        [182.2111967, 335.1394595, 327.9632921, 77.5552658],
        [306.5053249, 291.4572732, 25.2530685, 10.9813917],
        [169.4374218, 234.7303737, 40.3956366, 328.7408087],
        [92.6827205, 255.3654395, 314.8091680, 45.4118631],
        [197.2660392, 271.4850436, 303.1930007, 354.4052966],
        [137.7983813, 214.3607716, 251.4547644, 299.3871014],
    ];

    #[test]
    fn polohy_proti_horizons() {
        let nazvy = ["Slunce", "Měsíc", "Merkur", "Venuše", "Mars", "Jupiter", "Saturn", "Uran", "Neptun", "Pluto"];
        let mut maxd: f64 = 0.0;
        for (k, jd) in JD.iter().enumerate() {
            let jd_tt = jd_tt_z_ut(*jd);
            for b in 0..10 {
                let l = delka_stredni(b, jd_tt);
                let d = norm180(l - REF[b][k]);
                println!("{:8} {} rozdíl {:+.4}°", nazvy[b], k, d);
                maxd = maxd.max(d.abs());
                let lim = if b == 1 { 0.06 } else if b >= 5 && b <= 7 { 0.03 } else { 0.02 };
                assert!(d.abs() < lim, "{} {}: {}", nazvy[b], k, d);
            }
        }
        println!("max {:.4}", maxd);
    }

    #[test]
    fn slunce_zacatky_rocnich_obdobi() {
        // jarní rovnodennost 2026-03-20 14:46 UT, slunovrat 2026-06-21 08:24 UT, 2026-12-21 15:50 UT
        for (y, m, d, h, mi, cil) in [(2026, 3, 20, 14, 46, 0.0), (2026, 6, 21, 8, 24, 90.0), (2026, 12, 21, 20, 50, 270.0)] {
            let jd = jd_from_ymd_hm(y, m, d, h, mi);
            let l = polohy(jd)[0].lon;
            assert!(norm180(l - cil).abs() < 0.02, "{}-{}-{}: {}", y, m, d, l);
        }
    }

    #[test]
    fn pluto_vstupy_do_znameni() {
        // Pluto poprvé v Kozorohu 2008-01-26, definitivně 2008-11-27, ve Vodnáři definitivně 2024-01-21
        for (y, m, d, cil) in [(2008, 1, 26, 270.0), (2008, 11, 27, 270.0), (2024, 1, 21, 300.0)] {
            let l = polohy(jd_from_ymd_hm(y, m, d, 12, 0))[9].lon;
            assert!(norm180(l - cil).abs() < 0.25, "{}-{}-{}: {}", y, m, d, l);
        }
    }

    #[test]
    fn zatmeni_slunce_2026() {
        // úplné zatmění 2026-08-12 17:46 UT: Slunce a Měsíc v téměř stejné délce (~140°)
        let p = polohy(jd_from_ymd_hm(2026, 8, 12, 17, 46));
        assert!(norm180(p[0].lon - p[1].lon).abs() < 0.1, "{} {}", p[0].lon, p[1].lon);
        assert!((p[0].lon - 139.9).abs() < 0.3);
    }

    #[test]
    fn zpetny_chod() {
        // Merkur je zpětný kolem 2022-09-20 .. 2022-10-02 (rychlost < 0), Mars je přímý v 2022-06
        let p = polohy(jd_from_ymd_hm(2022, 9, 25, 12, 0));
        assert!(p[2].rychlost < 0.0);
        let p = polohy(jd_from_ymd_hm(2022, 6, 1, 12, 0));
        assert!(p[4].rychlost > 0.0);
    }

    fn vektor_rovnik(lam: f64, ramc: f64, eps: f64) -> [f64; 3] {
        let (l, th, e) = (lam * D2R, ramc * D2R, eps * D2R);
        let (x, y, z) = (l.cos(), l.sin() * e.cos(), l.sin() * e.sin());
        [x * th.cos() + y * th.sin(), x * th.sin() - y * th.cos(), z]
    }

    #[test]
    fn asc_a_mc_geometricky() {
        for (ramc, lat) in [(10.0, 50.1), (123.0, 49.2), (200.0, 50.0), (300.0, 48.7), (359.0, 0.0), (80.0, -33.9), (250.0, 60.0)] {
            let eps = 23.44;
            let asc = asc_z_ramc(ramc, lat, eps);
            let p = vektor_rovnik(asc, ramc, eps);
            let alt = p[0] * (lat * D2R).cos() + p[2] * (lat * D2R).sin();
            assert!(alt.abs() < 1e-9, "výška ASC {} pro {} {}", alt, ramc, lat);
            assert!(p[1] < 0.0, "ASC musí vycházet na východě");
            let mc = mc_z_ramc(ramc, eps);
            let q = vektor_rovnik(mc, ramc, eps);
            assert!(q[1].abs() < 1e-9 && q[0] > 0.0, "MC na poledníku nad obzorem");
        }
    }

    #[test]
    fn placidus_deli_denni_oblouky() {
        let (ramc, lat, eps) = (137.0, 50.08, 23.44);
        let d = domy_z_ramc(ramc, eps, lat, Soustava::Placidus);
        for (idx, podil) in [(10usize, 1.0 / 3.0), (11, 2.0 / 3.0)] {
            let lam = d.cusp[idx] * D2R;
            let dec = ((eps * D2R).sin() * lam.sin()).asin();
            let sda = (-(lat * D2R).tan() * dec.tan()).acos() / D2R;
            let p = vektor_rovnik(d.cusp[idx], ramc, eps);
            let h = p[1].atan2(p[0]) / D2R; // hodinový úhel
            assert!((h + sda * podil).abs() < 1e-6, "dům {}: H={} očekáváno {}", idx + 1, h, -sda * podil);
        }
        for (idx, podil) in [(1usize, 2.0 / 3.0), (2, 1.0 / 3.0)] {
            // dolní domy: hodinový úhel -(180 - noční oblouk*podil...) tj. H = -180 + nsa*podil_od_IC
            let lam = d.cusp[idx] * D2R;
            let dec = ((eps * D2R).sin() * lam.sin()).asin();
            let sda = (-(lat * D2R).tan() * dec.tan()).acos() / D2R;
            let nsa = 180.0 - sda;
            let p = vektor_rovnik(d.cusp[idx], ramc, eps);
            let h = p[1].atan2(p[0]) / D2R;
            let cil = -(180.0 - nsa * podil);
            assert!(norm180(h - cil).abs() < 1e-6, "dům {}: H={} cíl {}", idx + 1, h, cil);
        }
    }

    #[test]
    fn regiomontanus_a_koch_jsou_rozumne() {
        let (ramc, lat, eps) = (137.0, 50.08, 23.44);
        let r = domy_z_ramc(ramc, eps, lat, Soustava::Regiomontanus);
        let p = domy_z_ramc(ramc, eps, lat, Soustava::Placidus);
        let k = domy_z_ramc(ramc, eps, lat, Soustava::Koch);
        for i in 0..12 {
            assert!(norm180(r.cusp[i] - p.cusp[i]).abs() < 8.0, "Regiomontanus dům {}", i + 1);
            assert!(norm180(k.cusp[i] - p.cusp[i]).abs() < 8.0, "Koch dům {}", i + 1);
        }
        for s in Soustava::VSE {
            let d = domy_z_ramc(ramc, eps, lat, s);
            for i in 0..12 {
                let a = norm360(d.cusp[(i + 1) % 12] - d.cusp[i]);
                assert!(a > 5.0 && a < 120.0, "{:?}: dům {} má šířku {}", s, i + 1, a);
            }
        }
    }
}

