//! Výpočty poloh planet, měsíců, komet a sond. Všechny souřadnice jsou ekliptikální (J2000), v AU.

pub const D2R: f64 = std::f64::consts::PI / 180.0;
pub const AU_KM: f64 = 149_597_870.7;
/// Gaussova gravitační konstanta (AU^1.5 / den)
const KG: f64 = 0.017_202_098_95;
const OBL: f64 = 23.439_291_1 * D2R;

pub type V3 = [f64; 3];

// ---------------------------------------------------------------------------
// Datum
// ---------------------------------------------------------------------------

pub fn jd_from_ymd_hm(y: i32, m: u32, d: u32, h: u32, mi: u32) -> f64 {
    let (mut yy, mut mm) = (y as f64, m as f64);
    if mm <= 2.0 {
        yy -= 1.0;
        mm += 12.0;
    }
    let a = (yy / 100.0).floor();
    let b = 2.0 - a + (a / 4.0).floor();
    (365.25 * (yy + 4716.0)).floor() + (30.6001 * (mm + 1.0)).floor() + d as f64 + b - 1524.5
        + (h * 60 + mi) as f64 / 1440.0
}

/// Rok, měsíc, den, hodina, minuta (zaokrouhleno na minuty).
pub fn ymd_hm_from_jd(jd: f64) -> (i32, u32, u32, u32, u32) {
    let jd = ((jd * 1440.0).round() / 1440.0) + 0.5;
    let z = jd.floor();
    let f = jd - z;
    let a = if z < 2_299_161.0 {
        z
    } else {
        let al = ((z - 1_867_216.25) / 36_524.25).floor();
        z + 1.0 + al - (al / 4.0).floor()
    };
    let b = a + 1524.0;
    let c = ((b - 122.1) / 365.25).floor();
    let d = (365.25 * c).floor();
    let e = ((b - d) / 30.6001).floor();
    let day = b - d - (30.6001 * e).floor();
    let month = if e < 14.0 { e - 1.0 } else { e - 13.0 };
    let year = if month > 2.0 { c - 4716.0 } else { c - 4715.0 };
    let mins = (f * 1440.0).round() as u32;
    (year as i32, month as u32, day as u32, mins / 60, mins % 60)
}

pub fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 {
                29
            } else {
                28
            }
        }
    }
}

pub fn now_jd() -> f64 {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0);
    secs / 86400.0 + 2_440_587.5
}

// ---------------------------------------------------------------------------
// Planety (E. M. Standish, JPL; platnost 1800-2050)
// ---------------------------------------------------------------------------

pub struct Planet {
    pub name: &'static str,
    pub color: u32,
    pub marker: f32,
    pub radius_km: f64,
    /// a, a', e, e', I, I', L, L', varpi, varpi', Omega, Omega' (stupně, AU, na století)
    pub el: [f64; 12],
}

pub const PLANETS: [Planet; 8] = [
    Planet { name: "Merkur", color: 0xb5b0a8, marker: 3.0, radius_km: 2440.0, el: [0.38709927, 0.00000037, 0.20563593, 0.00001906, 7.00497902, -0.00594749, 252.25032350, 149472.67411175, 77.45779628, 0.16047689, 48.33076593, -0.12534081] },
    Planet { name: "Venuše", color: 0xe8c27a, marker: 4.5, radius_km: 6052.0, el: [0.72333566, 0.00000390, 0.00677672, -0.00004107, 3.39467605, -0.00078890, 181.97909950, 58517.81538729, 131.60246718, 0.00268329, 76.67984255, -0.27769418] },
    Planet { name: "Země", color: 0x4f9dff, marker: 4.5, radius_km: 6371.0, el: [1.00000261, 0.00000562, 0.01671123, -0.00004392, -0.00001531, -0.01294668, 100.46457166, 35999.37244981, 102.93768193, 0.32327364, 0.0, 0.0] },
    Planet { name: "Mars", color: 0xe0603c, marker: 3.8, radius_km: 3390.0, el: [1.52371034, 0.00001847, 0.09339410, 0.00007882, 1.84969142, -0.00813131, -4.55343205, 19140.30268499, -23.94362959, 0.44441088, 49.55953891, -0.29257343] },
    Planet { name: "Jupiter", color: 0xd9a77a, marker: 8.0, radius_km: 69911.0, el: [5.20288700, -0.00011607, 0.04838624, -0.00013253, 1.30439695, -0.00183714, 34.39644051, 3034.74612775, 14.72847983, 0.21252668, 100.47390909, 0.20469106] },
    Planet { name: "Saturn", color: 0xead9a0, marker: 7.0, radius_km: 58232.0, el: [9.53667594, -0.00125060, 0.05386179, -0.00050991, 2.48599187, 0.00193609, 49.95424423, 1222.49362201, 92.59887831, -0.41897216, 113.66242448, -0.28867794] },
    Planet { name: "Uran", color: 0x8fe3e3, marker: 5.5, radius_km: 25362.0, el: [19.18916464, -0.00196176, 0.04725744, -0.00004397, 0.77263783, -0.00242939, 313.23810451, 428.48202785, 170.95427630, 0.40805281, 74.01692503, 0.04240589] },
    Planet { name: "Neptun", color: 0x5b78ff, marker: 5.5, radius_km: 24622.0, el: [30.06992276, 0.00026291, 0.00859048, 0.00005105, 1.77004347, 0.00035372, -55.12002969, 218.45945325, 44.96476227, -0.32241464, 131.78422574, -0.00508664] },
];

/// Pluto (Standish, tabulka 1, platnost 1800-2050) - pro horoskop, v zobrazení planet se nepoužívá.
pub const PLUTO: Planet = Planet { name: "Pluto", color: 0xb8a58c, marker: 2.5, radius_km: 1188.0, el: [39.48211675, -0.00031596, 0.24882730, 0.00005170, 17.14001206, 0.00004818, 238.92903833, 145.20780515, 224.06891629, -0.04062942, 110.30393684, -0.01183482] };

fn solve_kepler_deg(m_deg: f64, e: f64) -> f64 {
    let m = (((m_deg + 180.0) % 360.0 + 360.0) % 360.0 - 180.0) * D2R;
    let mut ea = m + e * m.sin();
    for _ in 0..30 {
        let d = (ea - e * ea.sin() - m) / (1.0 - e * ea.cos());
        ea -= d;
        if d.abs() < 1e-12 {
            break;
        }
    }
    ea
}

impl Planet {
    /// Poloha v době T (století od J2000); `ecc_anomaly` umožní vykreslit celou dráhu.
    pub fn position_at(&self, t: f64, ecc_anomaly: Option<f64>) -> V3 {
        let el = &self.el;
        let a = el[0] + el[1] * t;
        let e = el[2] + el[3] * t;
        let inc = (el[4] + el[5] * t) * D2R;
        let l = el[6] + el[7] * t;
        let w = el[8] + el[9] * t;
        let om = (el[10] + el[11] * t) * D2R;
        let arg = w * D2R - om;
        let ea = ecc_anomaly.unwrap_or_else(|| solve_kepler_deg(l - w, e));
        let xp = a * (ea.cos() - e);
        let yp = a * (1.0 - e * e).sqrt() * ea.sin();
        let (co, so, c_o, s_o, ci, si) = (arg.cos(), arg.sin(), om.cos(), om.sin(), inc.cos(), inc.sin());
        [
            (co * c_o - so * s_o * ci) * xp + (-so * c_o - co * s_o * ci) * yp,
            (co * s_o + so * c_o * ci) * xp + (-so * s_o + co * c_o * ci) * yp,
            so * si * xp + co * si * yp,
        ]
    }
}

pub fn centuries(jd: f64) -> f64 {
    (jd - 2_451_545.0) / 36525.0
}

pub fn planet_positions(jd: f64) -> [V3; 8] {
    let t = centuries(jd);
    let mut out = [[0.0; 3]; 8];
    for (i, p) in PLANETS.iter().enumerate() {
        out[i] = p.position_at(t, None);
    }
    out
}

pub fn orbit_points(pi: usize, jd: f64, n: usize) -> Vec<V3> {
    let t = centuries(jd);
    (0..=n)
        .map(|k| PLANETS[pi].position_at(t, Some(k as f64 / n as f64 * 2.0 * std::f64::consts::PI)))
        .collect()
}

pub fn norm(v: V3) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn heliocentric_longitude_deg(v: V3) -> f64 {
    (v[1].atan2(v[0]) / D2R + 360.0) % 360.0
}

// ---------------------------------------------------------------------------
// Měsíce
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub struct Moon {
    pub name: &'static str,
    pub a_km: f64,
    /// M + omega (stupně) v epoše J2000
    pub u0: f64,
    pub incl: f64,
    pub node: f64,
    pub period: f64,
    pub pole: [f64; 2],
    pub color: u32,
}

fn mk(name: &'static str, a_km: f64, m: f64, w: f64, incl: f64, node: f64, period: f64, pole: [f64; 2], color: u32) -> Moon {
    Moon { name, a_km, u0: m + w, incl, node, period, pole, color }
}

/// Střední elementy družic z JPL SSD (epocha 2000-01-01.5); kruhové dráhy bez precese.
pub fn moons_of(pi: usize) -> Vec<Moon> {
    const JUP: [f64; 2] = [268.1, 64.5];
    const SAT: [f64; 2] = [40.6, 83.5];
    const URA: [f64; 2] = [257.311, -15.175];
    const NEP: [f64; 2] = [299.36, 43.46];
    match pi {
        2 => vec![mk("Měsíc", 384_400.0, 0.0, 0.0, 0.0, 0.0, 27.3217, [0.0, 90.0], 0xd6d6d6)],
        4 => vec![
            mk("Io", 421_800.0, 330.9, 49.1, 0.0, 0.0, 360.0 / 203.4889538, JUP, 0xe6d36b),
            mk("Europa", 671_100.0, 345.4, 45.0, 0.5, 184.0, 360.0 / 101.3747235, JUP, 0xe4dccb),
            mk("Ganymed", 1_070_400.0, 324.8, 198.3, 0.2, 58.5, 360.0 / 50.3176081, [268.2, 64.6], 0xb8aa99),
            mk("Callisto", 1_882_700.0, 87.4, 43.8, 0.3, 309.1, 360.0 / 21.5710715, [268.7, 64.8], 0x9a8d80),
        ],
        5 => vec![
            mk("Mimas", 186_000.0, 275.3, 160.4, 1.6, 66.2, 0.942422, SAT, 0xcfcfcf),
            mk("Enceladus", 238_400.0, 57.0, 119.5, 0.0, 0.0, 1.370218, SAT, 0xffffff),
            mk("Tethys", 295_000.0, 0.0, 335.3, 1.1, 273.0, 1.887802, SAT, 0xe3e3e3),
            mk("Dione", 377_700.0, 212.0, 116.0, 0.0, 0.0, 2.736916, SAT, 0xd6d6d6),
            mk("Rhea", 527_200.0, 31.5, 44.3, 0.3, 133.7, 4.517503, SAT, 0xc8c8c8),
            mk("Titan", 1_221_900.0, 11.7, 78.3, 0.3, 78.6, 15.945448, [36.4, 84.0], 0xe8a64a),
            mk("Iapetus", 3_561_700.0, 74.8, 254.5, 7.6, 86.5, 79.3215, [288.7, 78.9], 0xb9a58d),
        ],
        6 => vec![
            mk("Miranda", 129_846.0, 73.0, 154.8, 4.4, 100.9, 1.413479, URA, 0xd0d0d0),
            mk("Ariel", 190_929.0, 193.5, 9.6, 0.0, 0.0, 2.520379, URA, 0xe0e0e0),
            mk("Umbriel", 265_986.0, 253.0, 183.4, 0.1, 174.8, 4.144177, URA, 0xa8a8a8),
            mk("Titania", 436_298.0, 68.1, 184.0, 0.1, 29.5, 8.705869, URA, 0xc9b7a5),
            mk("Oberon", 583_511.0, 143.6, 132.2, 0.1, 76.8, 13.463237, URA, 0xb0a090),
        ],
        7 => vec![
            mk("Proteus", 117_700.0, 297.4, 357.2, 0.6, 355.5, 1.122315, NEP, 0xb5b5b5),
            mk("Triton", 354_800.0, 63.0, 0.0, 157.3, 177.7, 5.876854, NEP, 0xf0d5d5),
        ],
        _ => vec![],
    }
}

/// Největší vzdálenost měsíců od planety (km), podle které se volí měřítko detailu.
pub fn moons_extent_km(pi: usize) -> f64 {
    if pi == 2 {
        405_500.0
    } else {
        moons_of(pi).iter().map(|m| m.a_km).fold(0.0, f64::max)
    }
}

fn to_ecl(v: V3) -> V3 {
    let (c, s) = (OBL.cos(), OBL.sin());
    [v[0], v[1] * c + v[2] * s, -v[1] * s + v[2] * c]
}

/// Báze roviny dané pólem (RA, Dec): x = uzel na rovníku ICRF, z = pól.
fn basis(pole: [f64; 2]) -> (V3, V3, V3) {
    let (a, d) = (pole[0] * D2R, pole[1] * D2R);
    (
        [-a.sin(), a.cos(), 0.0],
        [-d.sin() * a.cos(), -d.sin() * a.sin(), d.cos()],
        [d.cos() * a.cos(), d.cos() * a.sin(), d.sin()],
    )
}

/// Poloha na kruhové dráze s argumentem šířky `u` (rad), v ekliptikálních AU vůči planetě.
pub fn moon_orbit_vec(m: &Moon, u: f64) -> V3 {
    let r = m.a_km / AU_KM;
    let (inc, o) = (m.incl * D2R, m.node * D2R);
    let (cu, su) = (u.cos(), u.sin());
    let x = r * (o.cos() * cu - o.sin() * su * inc.cos());
    let y = r * (o.sin() * cu + o.cos() * su * inc.cos());
    let z = r * su * inc.sin();
    let (bx, by, bz) = basis(m.pole);
    to_ecl([
        x * bx[0] + y * by[0] + z * bz[0],
        x * bx[1] + y * by[1] + z * bz[1],
        x * bx[2] + y * by[2] + z * bz[2],
    ])
}

/// Měsíc Země: zkrácená Meeusova řada (geocentrické ekliptikální souřadnice, AU).
pub fn moon_geo(t: f64) -> V3 {
    let r = D2R;
    let lp = 218.3164477 + 481267.88123421 * t;
    let d = (297.8501921 + 445267.1114034 * t) * r;
    let m = (357.5291092 + 35999.0502909 * t) * r;
    let mp = (134.9633964 + 477198.8675055 * t) * r;
    let f = (93.2720950 + 483202.0175233 * t) * r;
    let e = 1.0 - 0.002516 * t;
    let l = lp + 6.288774 * mp.sin() + 1.274027 * (2.0 * d - mp).sin() + 0.658314 * (2.0 * d).sin()
        + 0.213618 * (2.0 * mp).sin() - 0.185116 * e * m.sin() - 0.114332 * (2.0 * f).sin()
        + 0.058793 * (2.0 * d - 2.0 * mp).sin() + 0.057066 * e * (2.0 * d - m - mp).sin()
        + 0.053322 * (2.0 * d + mp).sin() + 0.045758 * e * (2.0 * d - m).sin()
        - 0.040923 * e * (m - mp).sin() - 0.034720 * d.sin() - 0.030383 * e * (m + mp).sin();
    let b = 5.128122 * f.sin() + 0.280602 * (mp + f).sin() + 0.277693 * (mp - f).sin()
        + 0.173238 * (2.0 * d - f).sin() + 0.055413 * (2.0 * d + f - mp).sin()
        + 0.046272 * (2.0 * d - f - mp).sin() + 0.032573 * (2.0 * d + f).sin();
    let dist = 385000.56 - 20905.355 * mp.cos() - 3699.111 * (2.0 * d - mp).cos()
        - 2955.968 * (2.0 * d).cos() - 569.925 * (2.0 * mp).cos() + 48.888 * e * m.cos()
        - 3.149 * (2.0 * f).cos() + 246.158 * (2.0 * d - 2.0 * mp).cos()
        - 152.138 * e * (2.0 * d - m - mp).cos() - 170.733 * (2.0 * d + mp).cos()
        - 204.586 * e * (2.0 * d - m).cos() - 129.620 * e * (m - mp).cos()
        + 108.743 * d.cos() + 104.755 * e * (m + mp).cos();
    let (ll, bb, rr) = (l * r, b * r, dist / AU_KM);
    [rr * bb.cos() * ll.cos(), rr * bb.cos() * ll.sin(), rr * bb.sin()]
}

/// Polohy měsíců planety `pi` vůči ní (v pořadí `moons_of(pi)`), ekliptikální AU.
pub fn moon_offsets(pi: usize, moons: &[Moon], jd: f64) -> Vec<V3> {
    let dd = jd - 2_451_545.0;
    if pi == 2 {
        return vec![moon_geo(dd / 36525.0)];
    }
    moons.iter().map(|m| moon_orbit_vec(m, (m.u0 + 360.0 / m.period * dd) * D2R)).collect()
}

// ---------------------------------------------------------------------------
// Kuželosečky: komety a sondy
// ---------------------------------------------------------------------------

/// Elementy kuželosečky: q (AU), e, i, Omega, omega (stupně), tp (JD přísluní)
#[derive(Clone, Copy)]
pub struct Conic {
    pub q: f64,
    pub e: f64,
    pub i: f64,
    pub om: f64,
    pub w: f64,
    pub tp: f64,
}

fn bracket_solve(f: impl Fn(f64) -> f64, fp: impl Fn(f64) -> f64, mut lo: f64, mut hi: f64) -> f64 {
    let mut x = 0.5 * (lo + hi);
    for _ in 0..200 {
        let v = f(x);
        if v > 0.0 {
            hi = x;
        } else {
            lo = x;
        }
        let mut xn = x - v / fp(x);
        if !(xn > lo && xn < hi) {
            xn = 0.5 * (lo + hi);
        }
        if (xn - x).abs() < 1e-14 * x.abs().max(1.0) {
            x = xn;
            break;
        }
        x = xn;
    }
    x
}

fn kepler_e(m: f64, e: f64) -> f64 {
    bracket_solve(|x| x - e * x.sin() - m, |x| 1.0 - e * x.cos(), -std::f64::consts::PI - 1e-9, std::f64::consts::PI + 1e-9)
}

fn kepler_h(m: f64, e: f64) -> f64 {
    let (mut lo, mut hi) = (-1.0_f64, 1.0_f64);
    while e * hi.sinh() - hi < m {
        hi *= 2.0;
    }
    while e * lo.sinh() - lo > m {
        lo *= 2.0;
    }
    bracket_solve(|x| e * x.sinh() - x - m, |x| e * x.cosh() - 1.0, lo, hi)
}

fn rot_coef(i: f64, om: f64, w: f64) -> [f64; 6] {
    let (i, o, w) = (i * D2R, om * D2R, w * D2R);
    let (co, so, c_o, s_o, ci, si) = (w.cos(), w.sin(), o.cos(), o.sin(), i.cos(), i.sin());
    [
        co * c_o - so * s_o * ci,
        -so * c_o - co * s_o * ci,
        co * s_o + so * c_o * ci,
        -so * s_o + co * c_o * ci,
        so * si,
        co * si,
    ]
}

fn apply_rot(r: &[f64; 6], xp: f64, yp: f64) -> V3 {
    [r[0] * xp + r[1] * yp, r[2] * xp + r[3] * yp, r[4] * xp + r[5] * yp]
}

impl Conic {
    pub fn position(&self, jd: f64) -> V3 {
        let r = rot_coef(self.i, self.om, self.w);
        let e = self.e;
        let (xp, yp);
        if e < 1.0 {
            let a = self.q / (1.0 - e);
            let n = KG / a.powf(1.5);
            let pi = std::f64::consts::PI;
            let m = (((n * (jd - self.tp) + pi) % (2.0 * pi) + 2.0 * pi) % (2.0 * pi)) - pi;
            let ea = kepler_e(m, e);
            xp = a * (ea.cos() - e);
            yp = a * (1.0 - e * e).sqrt() * ea.sin();
        } else {
            let a = self.q / (e - 1.0);
            let n = KG / a.powf(1.5);
            let h = kepler_h(n * (jd - self.tp), e);
            xp = a * (e - h.cosh());
            yp = a * (e * e - 1.0).sqrt() * h.sinh();
        }
        apply_rot(&r, xp, yp)
    }

    /// Body celé dráhy do vzdálenosti `rmax` (hustěji u přísluní).
    pub fn orbit_samples(&self, rmax: f64, n: i32) -> Vec<V3> {
        let e = self.e;
        let p = self.q * (1.0 + e);
        let r = rot_coef(self.i, self.om, self.w);
        let nu = if e < 1.0 && p / (1.0 - e) <= rmax {
            std::f64::consts::PI
        } else {
            ((p / rmax - 1.0) / e).clamp(-1.0, 1.0).acos()
        };
        (-n..=n)
            .map(|k| {
                let s = k as f64 / n as f64;
                let nv = s.signum() * nu * s * s;
                let rr = p / (1.0 + e * nv.cos());
                apply_rot(&r, rr * nv.cos(), rr * nv.sin())
            })
            .collect()
    }
}

pub struct Comet {
    pub name: &'static str,
    pub short: &'static str,
    pub interstellar: bool,
    pub conic: Conic,
}

const fn c(q: f64, e: f64, i: f64, om: f64, w: f64, tp: f64) -> Conic {
    Conic { q, e, i, om, w, tp }
}

/// Oskulační elementy z JPL SBDB.
pub const COMETS: [Comet; 12] = [
    Comet { name: "Halleyova (1P)", short: "Halleyova", interstellar: false, conic: c(0.5748638313743413, 0.9679359956953211, 162.1905300439129, 59.09894720612437, 112.2414314637764, 2446469.973616147) },
    Comet { name: "Encke (2P)", short: "Encke", interstellar: false, conic: c(0.3395293921175194, 0.8469534069847933, 11.33769530084432, 334.015436154036, 187.2862694100524, 2460240.0289887) },
    Comet { name: "Čurjumov–Gerasimenko (67P)", short: "67P", interstellar: false, conic: c(1.243265640702404, 0.6409081308996354, 7.040294937543767, 50.13557377155012, 12.79824970228189, 2457247.588657812) },
    Comet { name: "Wild 2 (81P)", short: "Wild 2", interstellar: false, conic: c(1.595856073147981, 0.5373989073846863, 3.237004173608168, 136.1102208500619, 41.72523085114398, 2459929.284579774) },
    Comet { name: "Swift–Tuttle (109P)", short: "Swift–Tuttle", interstellar: false, conic: c(0.959516155068868, 0.963225755046038, 113.453816997171, 139.3811920815948, 152.9821676305871, 2448968.499784556) },
    Comet { name: "Pons–Brooks (12P)", short: "Pons–Brooks", interstellar: false, conic: c(0.7808611331423883, 0.9545612442767357, 74.19091017013747, 255.8553510995133, 198.9879994677832, 2460421.631159499) },
    Comet { name: "Hale–Bopp (C/1995 O1)", short: "Hale–Bopp", interstellar: false, conic: c(0.890537663547794, 0.9949810027633206, 89.28759424740302, 282.7334213961641, 130.4146670659176, 2450537.134907144) },
    Comet { name: "NEOWISE (C/2020 F3)", short: "NEOWISE", interstellar: false, conic: c(0.2946512493809196, 0.9991780262531292, 128.9375027594809, 61.01042818536988, 37.2786584481257, 2459034.178898044) },
    Comet { name: "Tsuchinšan–ATLAS (C/2023 A3)", short: "Tsuchinšan–ATLAS", interstellar: false, conic: c(0.3914300748355564, 1.000095368540586, 139.112109080566, 21.55947897244586, 308.4917649633916, 2460581.240845176) },
    Comet { name: "3I/ATLAS (mezihvězdná)", short: "3I/ATLAS", interstellar: true, conic: c(1.351998619400212, 6.123467394525528, 175.2403121571192, 323.0251782090054, 128.7969426041922, 2460977.941795881) },
    Comet { name: "2I/Borisov (mezihvězdná)", short: "2I/Borisov", interstellar: true, conic: c(2.006520878500843, 3.356475782676596, 44.05264247909138, 308.1477292269942, 209.1236864378081, 2458826.052845906) },
    Comet { name: "1I/'Oumuamua (mezihvězdné)", short: "'Oumuamua", interstellar: true, conic: c(0.2559115812959116, 1.201133796102373, 122.7417062847286, 24.59690955523242, 241.8105360304898, 2458006.007321375) },
];

/// Úsek dráhy sondy od startu nebo od průletu u planety (do dalšího průletu).
pub struct Leg {
    /// začátek úseku (rok, měsíc, den, hodina, minuta; UT)
    pub start: (i32, u32, u32, u32, u32),
    /// elementy ve dvou nebo třech epochách (JD, kuželosečka); mezi nimi se poloha prolíná
    pub sets: &'static [(f64, Conic)],
}

pub struct Probe {
    pub name: &'static str,
    pub legs: &'static [Leg],
}

fn leg_start_jd(l: &Leg) -> f64 {
    jd_from_ymd_hm(l.start.0, l.start.1, l.start.2, l.start.3, l.start.4)
}

fn leg_pos(sets: &[(f64, Conic)], jd: f64) -> V3 {
    let first = &sets[0];
    if jd <= first.0 {
        return first.1.position(jd);
    }
    let last = &sets[sets.len() - 1];
    if jd >= last.0 {
        return last.1.position(jd);
    }
    for k in 0..sets.len() - 1 {
        if jd <= sets[k + 1].0 {
            let w = (jd - sets[k].0) / (sets[k + 1].0 - sets[k].0);
            let (a, b) = (sets[k].1.position(jd), sets[k + 1].1.position(jd));
            return [a[0] * (1.0 - w) + b[0] * w, a[1] * (1.0 - w) + b[1] * w, a[2] * (1.0 - w) + b[2] * w];
        }
    }
    last.1.position(jd)
}

impl Probe {
    pub fn start_jd(&self) -> f64 {
        leg_start_jd(&self.legs[0])
    }

    pub fn position(&self, jd: f64) -> Option<V3> {
        if jd < self.start_jd() {
            return None;
        }
        let mut k = self.legs.len() - 1;
        while k > 0 && jd < leg_start_jd(&self.legs[k]) {
            k -= 1;
        }
        Some(leg_pos(self.legs[k].sets, jd))
    }

    /// Body dráhy od `jd0` do `jd1` po úsecích, aby zlomy u průletů zůstaly ostré.
    pub fn path(&self, jd0: f64, jd1: f64) -> Vec<V3> {
        let mut pts = Vec::new();
        for (k, leg) in self.legs.iter().enumerate() {
            let a = jd0.max(leg_start_jd(leg));
            let b = jd1.min(if k + 1 < self.legs.len() { leg_start_jd(&self.legs[k + 1]) } else { f64::INFINITY });
            if !(b > a) {
                continue;
            }
            let n = (((b - a) / 20.0).ceil() as usize).clamp(6, 150);
            for s in 0..=n {
                pts.push(leg_pos(leg.sets, a + (b - a) * s as f64 / n as f64));
            }
        }
        pts
    }
}

const fn km(x: f64) -> f64 {
    x / AU_KM
}

/// Osculační elementy z JPL Horizons (střed Slunce, ekliptika J2000), po úsecích mezi startem a průlety.
pub const PROBES: [Probe; 5] = [
    Probe { name: "Voyager 1", legs: &[
        Leg { start: (1977, 9, 5, 12, 56), sets: &[
            (2443406.5, c(km(150799025.1098438), 0.7975586200570264, 1.036111669719838, 343.1885128069269, 359.148070615673, 2443391.4153856593)),
            (2443893.5, c(km(147346958.681069), 0.8058391786970122, 1.079985803102861, 341.146675517296, 1.097476032861808, 2443396.7952936026)),
        ] },
        Leg { start: (1979, 3, 5, 12, 5), sets: &[
            (2443983.5, c(km(772802962.0333421), 2.308176361842117, 2.479739121475295, 113.5520465042662, 358.5948541400035, 2443834.460566357)),
            (2444510.5, c(km(773226443.3371811), 2.256812778005344, 2.467031924115341, 113.3887799920364, 358.7608646715906, 2443833.088781742)),
        ] },
        Leg { start: (1980, 11, 12, 23, 46), sets: &[
            (2444601.5, c(km(1313246401.98335), 3.755432740340498, 35.75750184919881, 178.9781351816951, 338.3285408402218, 2444228.6063379943)),
            (2453371.5, c(km(1314550495.420357), 3.734740652316531, 35.73073710879256, 178.653561696561, 338.5965930501967, 2444231.853895406)),
            (2461379.5, c(km(1301692672.294127), 3.706366810413352, 35.76065958469566, 178.8176539440088, 338.3150564188259, 2444234.378799836)),
        ] },
    ] },
    Probe { name: "Voyager 2", legs: &[
        Leg { start: (1977, 8, 20, 14, 29), sets: &[
            (2443390.5, c(km(150040497.5566103), 0.7233432081364191, 4.826951545158161, 327.7869854510885, 11.67116666892619, 2443385.2364161136)),
            (2444018.5, c(km(140396620.5086131), 0.743250077385299, 5.26636198313373, 326.4522556577299, 12.64603760616909, 2443400.5495123984)),
        ] },
        Leg { start: (1979, 7, 9, 22, 29), sets: &[
            (2444126.5, c(km(750901175.5015028), 1.343277516449812, 2.581338375702781, 119.8043130662103, 350.9167615338507, 2443853.906356663)),
            (2444797.5, c(km(752672435.0946119), 1.297247355158133, 2.550870585630978, 119.3513014711274, 351.4678354461927, 2443852.035794775)),
        ] },
        Leg { start: (1981, 8, 26, 3, 24), sets: &[
            (2444887.5, c(km(1436171964.412522), 3.485489087309482, 2.666431861565789, 77.40423115038998, 112.4453161461746, 2444815.3609019015)),
            (2446409.5, c(km(1436731432.238404), 3.44431843230626, 2.663661608227888, 77.5105682690282, 112.3904083711755, 2444814.67705665)),
        ] },
        Leg { start: (1986, 1, 24, 17, 59), sets: &[
            (2446499.5, c(km(2154936798.845217), 5.811256497058517, 2.492835642100319, 260.4641189329867, 313.7749627234847, 2445298.8009437863)),
            (2447717.5, c(km(2151704054.314477), 5.80409700773375, 2.498770398932435, 260.4909226144325, 313.6769511027434, 2445298.025534718)),
        ] },
        Leg { start: (1989, 8, 25, 3, 56), sets: &[
            (2447809.5, c(km(3177787254.438301), 6.28689854339298, 78.82049129012043, 101.6327898926792, 130.0710385535012, 2445455.288656046)),
            (2453371.5, c(km(3171634270.810775), 6.279490804510433, 78.80178409579301, 101.6469742265873, 130.0243464540018, 2445457.621998083)),
            (2461379.5, c(km(3173599960.151415), 6.277417353173816, 78.98128356571426, 101.8068245685579, 130.0177388950873, 2445455.326663237)),
        ] },
    ] },
    Probe { name: "Pioneer 10", legs: &[
        Leg { start: (1972, 3, 3, 1, 49), sets: &[
            (2441394.5, c(km(148251795.6731217), 0.7104486340368229, 2.079934592930661, 342.9778022046917, 177.2031535565897, 2441377.4243045)),
            (2441975.5, c(km(140659572.5445606), 0.726811921804113, 2.243206426851005, 340.6353187045264, 179.3175256587101, 2441389.563329968)),
        ] },
        Leg { start: (1973, 12, 4, 2, 26), sets: &[
            (2442065.5, c(km(756991820.6009386), 1.822244712479058, 3.248650387816648, 332.2583193751624, 346.5779232326703, 2442020.639232714)),
            (2447892.5, c(km(762339149.3077996), 1.735651960087976, 3.14130802324014, 332.1708949810974, 346.751767118613, 2442014.4834227418)),
            (2461379.5, c(km(771484625.7038883), 1.743476188926716, 3.126129956277281, 332.9627606079608, 346.1447025842703, 2441998.364534146)),
        ] },
    ] },
    Probe { name: "Pioneer 11", legs: &[
        Leg { start: (1973, 4, 6, 2, 11), sets: &[
            (2441793.5, c(km(149715883.2708068), 0.7143703703156704, 3.060316468066667, 16.54351390408668, 179.0684928397228, 2441777.8840773664)),
            (2442339.5, c(km(143313907.9502714), 0.7298016151038988, 3.212820173985504, 14.88120802402782, 180.7146648476553, 2441788.802523607)),
        ] },
        Leg { start: (1974, 12, 3, 5, 22), sets: &[
            (2442429.5, c(km(556573826.8972377), 0.812301623975434, 15.71763705866327, 355.12074980795, 59.55767284725204, 2442805.991430755)),
            (2444072.5, c(km(554341866.2877724), 0.7843954458624689, 15.54084680487788, 354.4928086931108, 60.42441216971608, 2442820.3942608605)),
        ] },
        Leg { start: (1979, 9, 1, 16, 30), sets: &[
            (2444162.5, c(km(1399030153.662483), 2.207231544465265, 16.74936817833317, 160.5183727447126, 12.65808895466317, 2444208.933872311)),
            (2447892.5, c(km(1395010492.207065), 2.146604584215285, 16.63022876042798, 160.309309919109, 12.74828454089054, 2444206.5492684627)),
            (2461379.5, c(km(1382169449.40271), 2.136482930300827, 16.68353237241788, 160.0450550271098, 12.84954549183403, 2444214.3421993637)),
        ] },
    ] },
    Probe { name: "New Horizons", legs: &[
        Leg { start: (2006, 1, 19, 19, 0), sets: &[
            (2453769.5, c(km(147217348.4386605), 1.032101802706272, 0.8702338940038443, 119.9131281532574, 359.7225521375403, 2453755.397682515)),
            (2454114.5, c(km(146719431.4580248), 1.034658957068229, 0.8683220896476177, 120.1893202459512, 359.4785850579972, 2453756.296289258)),
        ] },
        Leg { start: (2007, 2, 28, 5, 43), sets: &[
            (2454204.5, c(km(338182354.7770969), 1.408468513766043, 2.352901507942327, 229.6071864877918, 287.9933060505421, 2453773.77376158)),
            (2455927.5, c(km(337228266.2680545), 1.398096516073655, 2.3531406723256, 229.7556644762459, 287.6469856495197, 2453771.73532083)),
            (2461379.5, c(km(345287527.094654), 1.409592836736929, 2.257406245036897, 226.2830158486404, 291.7485084930711, 2453773.6229611905)),
        ] },
    ] },
];

// ---------------------------------------------------------------------------
// Testy: stejné kontroly jako ve webové verzi
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn jd(y: i32, m: u32, d: u32) -> f64 {
        jd_from_ymd_hm(y, m, d, 0, 0)
    }
    fn near(a: f64, b: f64, tol: f64, what: &str) {
        assert!((a - b).abs() <= tol, "{what}: {a} vs {b}");
    }
    fn comet(short: &str) -> &'static Comet {
        COMETS.iter().find(|c| c.short == short).unwrap()
    }

    #[test]
    fn datum_tam_a_zpet() {
        near(jd_from_ymd_hm(2000, 1, 1, 12, 0), 2_451_545.0, 1e-9, "J2000");
        for &(y, m, d, h, mi) in &[(2026, 12, 5, 13, 45), (1999, 2, 28, 23, 59), (2024, 2, 29, 0, 0), (1700, 1, 1, 12, 30)] {
            assert_eq!(ymd_hm_from_jd(jd_from_ymd_hm(y, m, d, h, mi)), (y, m, d, h, mi));
        }
    }

    #[test]
    fn mars_opozice_2020() {
        let j = jd_from_ymd_hm(2020, 10, 13, 23, 0);
        let p = planet_positions(j);
        near(heliocentric_longitude_deg(p[2]), heliocentric_longitude_deg(p[3]), 0.2, "stejná délka");
        near(norm(sub(p[2], p[3])), 0.4149, 0.01, "vzdálenost Země–Mars");
    }

    #[test]
    fn mesic_nov_a_ulnek() {
        for &(y, m, d, h, mi, opposite) in &[(2000, 1, 6, 18, 14, false), (2000, 1, 21, 4, 40, true)] {
            let j = jd_from_ymd_hm(y, m, d, h, mi);
            let earth = planet_positions(j)[2];
            let sun_lon = (heliocentric_longitude_deg(earth) + 180.0) % 360.0;
            let moon = moon_geo(centuries(j));
            let mut diff = (heliocentric_longitude_deg(moon) - sun_lon + 540.0) % 360.0 - 180.0;
            if opposite {
                diff = (diff.abs() - 180.0).abs();
            }
            assert!(diff.abs() < 1.0, "rozdíl {diff}");
        }
    }

    #[test]
    fn komety_v_pris_luni() {
        near(norm(comet("Halleyova").conic.position(jd(1986, 2, 9))), 0.575, 0.003, "Halley 1986");
        near(norm(comet("67P").conic.position(jd(2015, 8, 13))), 1.243, 0.003, "67P");
        near(norm(comet("NEOWISE").conic.position(jd(2020, 7, 3))), 0.295, 0.003, "NEOWISE");
        near(norm(comet("3I/ATLAS").conic.position(jd(2025, 10, 29))), 1.352, 0.003, "3I");
        near(norm(comet("'Oumuamua").conic.position(jd(2017, 9, 9))), 0.256, 0.003, "1I");
    }

    #[test]
    fn mezihvezdne_komety_u_zeme() {
        let dist = |c: &Comet, y, m, d| {
            let j = jd(y, m, d);
            norm(sub(c.conic.position(j), planet_positions(j)[2]))
        };
        near(dist(comet("'Oumuamua"), 2017, 10, 14), 0.16, 0.02, "1I u Země");
        near(dist(comet("3I/ATLAS"), 2025, 12, 19), 1.8, 0.05, "3I u Země");
        near(dist(comet("Tsuchinšan–ATLAS"), 2024, 10, 12), 0.47, 0.02, "T-ATLAS u Země");
    }

    #[test]
    fn sondy() {
        let r = |i: usize, y, m, d| norm(PROBES[i].position(jd(y, m, d)).unwrap());
        near(r(0, 2026, 12, 5), 172.6, 0.5, "Voyager 1 dnes");
        near(r(0, 2005, 1, 1), 94.2, 0.5, "Voyager 1 v roce 2005");
        near(r(4, 2015, 7, 14), 32.9, 0.5, "New Horizons u Pluta");
        near(r(1, 1989, 8, 27), 30.2, 0.5, "Voyager 2 u Neptunu");
        assert!(PROBES[0].position(jd(1970, 1, 1)).is_none());
    }

    #[test]
    fn sondy_pri_pruletech_u_planet() {
        // index planety pro začátek každého úseku: start (Země), průlety
        let targets: [&[usize]; 5] = [&[2, 4, 5], &[2, 4, 5, 6, 7], &[2, 4], &[2, 4, 5], &[2, 4]];
        for (p, t) in PROBES.iter().zip(targets) {
            for (k, leg) in p.legs.iter().enumerate() {
                let j = leg_start_jd(leg);
                let d = norm(sub(leg_pos(leg.sets, j), planet_positions(j)[t[k]]));
                assert!(d < 0.06, "{} úsek {}: {} AU od planety", p.name, k, d);
                if k > 0 {
                    let prev = leg_pos(p.legs[k - 1].sets, j);
                    assert!(norm(sub(prev, leg_pos(leg.sets, j))) < 0.1, "{} skok mezi úseky {}", p.name, k);
                }
            }
        }
        assert!(PROBES[1].path(PROBES[1].start_jd(), now_jd()).len() > 100);
    }

    #[test]
    fn galileovy_mesice_lezi_v_rovniku_jupiteru() {
        // vzdálenosti odpovídají velké poloose (kruhové dráhy)
        let moons = moons_of(4);
        let off = moon_offsets(4, &moons, jd(2026, 12, 5));
        for (m, v) in moons.iter().zip(&off) {
            near(norm(*v) * AU_KM, m.a_km, 1.0, m.name);
        }
    }
}
