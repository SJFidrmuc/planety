//! Převod místního času (včetně historických časových pásem a letního času) na světový čas.

use chrono::{Offset, TimeZone, Utc};
use chrono_tz::Tz;

#[derive(Clone, Debug)]
pub enum Pasmo {
    /// pojmenované pásmo z databáze IANA (např. Europe/Prague), včetně historie a letního času
    Iana(Tz),
    /// pevný posun v minutách vůči UTC (východ kladný)
    Pevne(i32),
}

pub fn pasmo_z_nazvu(n: &str) -> Option<Pasmo> {
    n.parse::<Tz>().ok().map(Pasmo::Iana)
}

const JD_UNIX: f64 = 2_440_587.5;

#[derive(Debug, Clone, Copy)]
pub struct Prevod {
    pub jd_ut: f64,
    /// posun použitý pro místní čas, minuty vůči UTC
    pub posun_min: i32,
    /// čas v místním kalendáři neexistoval (přeskočen při přechodu na letní čas) a byl posunut o hodinu
    pub posunuto: bool,
}

/// Místní občanský čas na JD (UT). Při dvojznačném čase (podzimní přechod) se bere dřívější.
pub fn mistni_na_jd(rok: i32, mes: u32, den: u32, hod: u32, min: u32, p: &Pasmo) -> Option<Prevod> {
    match p {
        Pasmo::Pevne(m) => {
            let nd = chrono::NaiveDate::from_ymd_opt(rok, mes, den)?.and_hms_opt(hod, min, 0)?;
            let ts = nd.and_utc().timestamp() - (*m as i64) * 60;
            Some(Prevod { jd_ut: ts as f64 / 86400.0 + JD_UNIX, posun_min: *m, posunuto: false })
        }
        Pasmo::Iana(tz) => {
            let nd = chrono::NaiveDate::from_ymd_opt(rok, mes, den)?.and_hms_opt(hod, min, 0)?;
            let (dt, posunuto) = match tz.from_local_datetime(&nd) {
                chrono::LocalResult::Single(d) => (d, false),
                chrono::LocalResult::Ambiguous(a, _) => (a, false),
                chrono::LocalResult::None => match tz.from_local_datetime(&(nd + chrono::Duration::hours(1))) {
                    chrono::LocalResult::Single(d) => (d, true),
                    chrono::LocalResult::Ambiguous(a, _) => (a, true),
                    chrono::LocalResult::None => return None,
                },
            };
            let off = dt.offset().fix().local_minus_utc() / 60;
            let ts = dt.with_timezone(&Utc).timestamp();
            Some(Prevod { jd_ut: ts as f64 / 86400.0 + JD_UNIX, posun_min: off, posunuto })
        }
    }
}

/// JD (UT) na místní čas: (rok, měsíc, den, hodina, minuta, posun v minutách).
pub fn jd_na_mistni(jd_ut: f64, p: &Pasmo) -> (i32, u32, u32, u32, u32, i32) {
    use chrono::{Datelike, Timelike};
    let ts = ((jd_ut - JD_UNIX) * 86400.0).round() as i64;
    let utc = Utc.timestamp_opt(ts, 0).unwrap();
    match p {
        Pasmo::Pevne(m) => {
            let l = utc + chrono::Duration::minutes(*m as i64);
            (l.year(), l.month(), l.day(), l.hour(), l.minute(), *m)
        }
        Pasmo::Iana(tz) => {
            let l = utc.with_timezone(tz);
            (l.year(), l.month(), l.day(), l.hour(), l.minute(), l.offset().fix().local_minus_utc() / 60)
        }
    }
}

pub fn text_posunu(min: i32) -> String {
    let z = if min < 0 { '-' } else { '+' };
    let a = min.abs();
    if a % 60 == 0 { format!("UTC{}{}", z, a / 60) } else { format!("UTC{}{}:{:02}", z, a / 60, a % 60) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::astro::*;

    #[test]
    fn praha_letni_a_zimni_cas() {
        let p = pasmo_z_nazvu("Europe/Prague").unwrap();
        let a = mistni_na_jd(2026, 7, 1, 12, 0, &p).unwrap();
        assert_eq!(a.posun_min, 120);
        assert!((a.jd_ut - jd_from_ymd_hm(2026, 7, 1, 10, 0)).abs() < 1e-6);
        let b = mistni_na_jd(2026, 1, 15, 8, 30, &p).unwrap();
        assert_eq!(b.posun_min, 60);
        // v roce 1975 se u nás letní čas nepoužíval, v roce 1985 ano
        assert_eq!(mistni_na_jd(1975, 7, 1, 12, 0, &p).unwrap().posun_min, 60);
        assert_eq!(mistni_na_jd(1985, 7, 1, 12, 0, &p).unwrap().posun_min, 120);
        // jarní přechod 2026-03-29 v 2:30 neexistuje
        assert!(mistni_na_jd(2026, 3, 29, 2, 30, &p).unwrap().posunuto);
    }

    #[test]
    fn zpet_na_mistni() {
        let p = pasmo_z_nazvu("Europe/Prague").unwrap();
        let t = mistni_na_jd(2023, 11, 5, 13, 45, &p).unwrap();
        let (y, m, d, h, mi, off) = jd_na_mistni(t.jd_ut, &p);
        assert_eq!((y, m, d, h, mi, off), (2023, 11, 5, 13, 45, 60));
        let f = Pasmo::Pevne(-300);
        let t = mistni_na_jd(2000, 1, 1, 7, 0, &f).unwrap();
        assert!((t.jd_ut - 2_451_545.0).abs() < 1e-6);
    }
}
