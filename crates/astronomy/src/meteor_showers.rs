//! Kalender hujan meteor kurasi — data identik dengan versi lama.
//! ZHR = Zenithal Hourly Rate (perkiraan meteor/jam saat puncak, ideal).

use chrono::{DateTime, Datelike, NaiveDate, TimeZone, Utc};
use serde::{Deserialize, Serialize};

/// Definisi katalog statis (string statis, untuk data bawaan).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeteorShowerDef {
    pub id: &'static str,
    pub name: &'static str,
    /// Radiant constellation (nama Indonesia, sama seperti lama).
    pub radiant: &'static str,
    pub peak_month: u32,
    pub peak_day: u32,
    pub zhr: u32,
    pub note: &'static str,
}

/// Bentuk serializable yang dikirim API (field owned).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MeteorShower {
    pub id: String,
    pub name: String,
    pub radiant: String,
    pub peak_month: u32,
    pub peak_day: u32,
    pub zhr: u32,
    pub note: String,
}

impl From<&MeteorShowerDef> for MeteorShower {
    fn from(d: &MeteorShowerDef) -> Self {
        Self {
            id: d.id.to_string(),
            name: d.name.to_string(),
            radiant: d.radiant.to_string(),
            peak_month: d.peak_month,
            peak_day: d.peak_day,
            zhr: d.zhr,
            note: d.note.to_string(),
        }
    }
}

pub const METEOR_SHOWER_DEFS: &[MeteorShowerDef] = &[
    MeteorShowerDef {
        id: "quadrantids",
        name: "Quadrantids",
        radiant: "Boötes",
        peak_month: 1,
        peak_day: 3,
        zhr: 110,
        note: "Jendela pendek; aktif 1–5 Januari.",
    },
    MeteorShowerDef {
        id: "lyrids",
        name: "Lyrids",
        radiant: "Lira",
        peak_month: 4,
        peak_day: 22,
        zhr: 18,
        note: "Sisa komet C/1861 G1 Thatcher.",
    },
    MeteorShowerDef {
        id: "eta-aquariids",
        name: "Eta Aquariids",
        radiant: "Aquarius",
        peak_month: 5,
        peak_day: 6,
        zhr: 50,
        note: "Serpihan Komet Halley.",
    },
    MeteorShowerDef {
        id: "southern-delta-aquariids",
        name: "Southern Delta Aquariids",
        radiant: "Aquarius",
        peak_month: 7,
        peak_day: 30,
        zhr: 25,
        note: "Lebih baik dilihat dari belahan selatan.",
    },
    MeteorShowerDef {
        id: "perseids",
        name: "Perseids",
        radiant: "Perseus",
        peak_month: 8,
        peak_day: 12,
        zhr: 100,
        note: "Favorit musim panas; sisa komet 109P/Swift–Tuttle.",
    },
    MeteorShowerDef {
        id: "orionids",
        name: "Orionids",
        radiant: "Orion",
        peak_month: 10,
        peak_day: 21,
        zhr: 20,
        note: "Serpihan Komet Halley.",
    },
    MeteorShowerDef {
        id: "leonids",
        name: "Leonids",
        radiant: "Leo",
        peak_month: 11,
        peak_day: 17,
        zhr: 15,
        note: "Sisa komet 55P/Tempel–Tuttle; sesekali badai.",
    },
    MeteorShowerDef {
        id: "geminids",
        name: "Geminids",
        radiant: "Gemini",
        peak_month: 12,
        peak_day: 14,
        zhr: 150,
        note: "Sering paling kaya; sisa asteroid 3200 Phaethon.",
    },
    MeteorShowerDef {
        id: "ursids",
        name: "Ursids",
        radiant: "Ursa Minor",
        peak_month: 12,
        peak_day: 22,
        zhr: 10,
        note: "Aktif 17–26 Desember.",
    },
];

/// Seluruh katalog sebagai nilai owned (untuk API & perhitungan).
pub fn meteor_showers() -> Vec<MeteorShower> {
    METEOR_SHOWER_DEFS.iter().map(MeteorShower::from).collect()
}

fn start_of_day_utc(dt: DateTime<Utc>) -> DateTime<Utc> {
    Utc.from_utc_datetime(&dt.date_naive().and_hms_opt(0, 0, 0).unwrap())
}

/// Kemunculan puncak berikutnya pada/setelah `from` (hari UTC).
pub fn next_peak(shower: &MeteorShower, from: DateTime<Utc>) -> Option<DateTime<Utc>> {
    let start = start_of_day_utc(from);
    for year in start.year()..=start.year() + 1 {
        if let Some(date) = NaiveDate::from_ymd_opt(year, shower.peak_month, shower.peak_day) {
            let candidate = Utc.from_utc_datetime(&date.and_hms_opt(0, 0, 0).unwrap());
            if candidate >= start {
                return Some(candidate);
            }
        }
    }
    None
}

/// Apakah `dt` (hari UTC) adalah hari puncak `shower`.
pub fn is_peak_day(shower: &MeteorShower, dt: DateTime<Utc>) -> bool {
    dt.month() == shower.peak_month && dt.day() == shower.peak_day
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utc(y: i32, m: u32, d: u32) -> DateTime<Utc> {
        Utc.from_utc_datetime(
            &NaiveDate::from_ymd_opt(y, m, d)
                .unwrap()
                .and_hms_opt(0, 0, 0)
                .unwrap(),
        )
    }

    fn find(id: &str) -> MeteorShower {
        meteor_showers().into_iter().find(|s| s.id == id).unwrap()
    }

    #[test]
    fn perseids_next_peak_same_year_and_next_year() {
        let p = find("perseids");
        assert_eq!(
            next_peak(&p, utc(2026, 1, 1)).unwrap().date_naive(),
            NaiveDate::from_ymd_opt(2026, 8, 12).unwrap()
        );
        assert_eq!(
            next_peak(&p, utc(2026, 8, 13)).unwrap().date_naive(),
            NaiveDate::from_ymd_opt(2027, 8, 12).unwrap()
        );
        assert_eq!(
            next_peak(&p, utc(2026, 8, 12)).unwrap().date_naive(),
            NaiveDate::from_ymd_opt(2026, 8, 12).unwrap()
        );
    }

    #[test]
    fn peak_day_detection() {
        let g = find("geminids");
        assert!(is_peak_day(&g, utc(2026, 12, 14)));
        assert!(!is_peak_day(&g, utc(2026, 12, 15)));
    }

    #[test]
    fn catalog_has_nine_showers() {
        assert_eq!(meteor_showers().len(), 9);
    }
}
