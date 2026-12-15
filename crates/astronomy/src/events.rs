//! Sky events: fase bulan (aproksimasi sinodik) + gabungan event malam ini
//! dan mendatang. Lihat catatan porting di lib.rs soal rise/set & gerhana.

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use serde::{Deserialize, Serialize};

use crate::meteor_showers::{is_peak_day, meteor_showers, next_peak, MeteorShower};

/// Epoch bulan baru referensi: 2000-01-06 18:14 UTC.
const NEW_MOON_EPOCH_YMD: (i32, u32, u32) = (2000, 1, 6);
/// Siklus sinodik rata-rata (hari).
pub const SYNODIC_DAYS: f64 = 29.530_588_67;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SkyEventKind {
    MoonPhase,
    MeteorShower,
    SolarEclipse,
    LunarEclipse,
    Opposition,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SkyEvent {
    /// Id stabil untuk pengingat (`sky_event_reminders.event_key`).
    pub id: String,
    pub kind: SkyEventKind,
    pub title: String,
    pub date: DateTime<Utc>,
    pub note: String,
}

fn new_moon_epoch() -> DateTime<Utc> {
    let (y, m, d) = NEW_MOON_EPOCH_YMD;
    Utc.from_utc_datetime(
        &NaiveDate::from_ymd_opt(y, m, d)
            .unwrap()
            .and_hms_opt(18, 14, 0)
            .unwrap(),
    )
}

/// Sudut fase bulan dalam derajat (0=baru, 90=separuh awal, 180=purnama).
/// Aproksimasi sinodik — cukup untuk nama fase & iluminasi amatir.
pub fn moon_phase_angle_deg(at: DateTime<Utc>) -> f64 {
    let days = (at - new_moon_epoch()).num_seconds() as f64 / 86_400.0;
    let frac = (days / SYNODIC_DAYS).rem_euclid(1.0);
    frac * 360.0
}

/// Iluminasi 0..1 dari sudut fase (seperti `phase_fraction` versi lama).
pub fn moon_illumination(angle_deg: f64) -> f64 {
    let rad = angle_deg.to_radians();
    ((1.0 - rad.cos()) / 2.0).clamp(0.0, 1.0)
}

/// Nama fase Indonesia — ambang batas identik dengan versi lama.
pub fn moon_phase_name(phase_angle_deg: f64) -> &'static str {
    let a = phase_angle_deg.rem_euclid(360.0);
    if a < 22.5 || a >= 337.5 {
        "Bulan Baru"
    } else if a < 67.5 {
        "Bulan Sabit Awal"
    } else if a < 112.5 {
        "Bulan Separuh Awal"
    } else if a < 157.5 {
        "Bulan Cembung Awal"
    } else if a < 202.5 {
        "Bulan Purnama"
    } else if a < 247.5 {
        "Bulan Cembung Akhir"
    } else if a < 292.5 {
        "Bulan Separuh Akhir"
    } else {
        "Bulan Sabit Akhir"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MoonInfo {
    pub phase_angle_deg: f64,
    pub phase_name: String,
    pub illumination: f64,
    pub illumination_percent: u32,
    /// Belum diporting (butuh ephemeris) — selalu null di port ini.
    pub moonrise: Option<DateTime<Utc>>,
    pub moonset: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TonightSky {
    pub date: DateTime<Utc>,
    pub moon: MoonInfo,
    pub tonight_events: Vec<SkyEvent>,
    pub active_meteor_showers: Vec<MeteorShower>,
}

fn start_of_day_utc(dt: DateTime<Utc>) -> DateTime<Utc> {
    Utc.from_utc_datetime(&dt.date_naive().and_hms_opt(0, 0, 0).unwrap())
}

fn meteor_event(shower: &MeteorShower, peak: DateTime<Utc>) -> SkyEvent {
    SkyEvent {
        id: format!("meteor-{}-{}", shower.id, peak.date_naive()),
        kind: SkyEventKind::MeteorShower,
        title: format!("Puncak {}", shower.name),
        date: peak,
        note: format!(
            "Radiant di {}; ZHR ~{}/jam. {}",
            shower.radiant, shower.zhr, shower.note
        ),
    }
}

/// Ringkasan langit malam untuk tanggal `at` (jendela sederhana versi lama).
pub fn compute_tonight(at: DateTime<Utc>) -> TonightSky {
    let start = start_of_day_utc(at);
    let angle = moon_phase_angle_deg(at);
    let illumination = moon_illumination(angle);

    let active: Vec<MeteorShower> = meteor_showers()
        .into_iter()
        .filter(|s| is_peak_day(s, start))
        .collect();
    let mut events: Vec<SkyEvent> = active
        .iter()
        .map(|s| {
            let mut e = meteor_event(s, start);
            e.id = format!("meteor-{}", s.id);
            e
        })
        .collect();

    if (175.0..=185.0).contains(&angle) {
        events.push(SkyEvent {
            id: "full-moon".into(),
            kind: SkyEventKind::MoonPhase,
            title: "Bulan Purnama".into(),
            date: start,
            note:
                "Malam paling terang; baik untuk observasi langit dalam tapi kurang untuk meteor."
                    .into(),
        });
    } else if angle <= 5.0 || angle >= 355.0 {
        events.push(SkyEvent {
            id: "new-moon".into(),
            kind: SkyEventKind::MoonPhase,
            title: "Bulan Baru".into(),
            date: start,
            note: "Langit paling gelap; sangat baik untuk meteor & objek samar.".into(),
        });
    }

    TonightSky {
        date: start,
        moon: MoonInfo {
            phase_angle_deg: (angle * 10.0).round() / 10.0,
            phase_name: moon_phase_name(angle).to_string(),
            illumination,
            illumination_percent: (illumination * 100.0).round() as u32,
            moonrise: None,
            moonset: None,
        },
        tonight_events: events,
        active_meteor_showers: active,
    }
}

/// Datetime fase bulan berikutnya (target 0°=baru, 180°=purnama) dari `from`.
fn next_phase_at(from: DateTime<Utc>, target_deg: f64) -> DateTime<Utc> {
    let current = moon_phase_angle_deg(from);
    let delta = (target_deg - current).rem_euclid(360.0);
    let days = delta / 360.0 * SYNODIC_DAYS;
    from + chrono::Duration::from_std(std::time::Duration::from_secs((days * 86_400.0) as u64))
        .unwrap_or_default()
}

/// Event mendatang dalam `horizon_days`: puncak meteor + bulan baru/purnama.
/// Gerhana & oposisi belum dihasilkan (butuh ephemeris — lihat lib.rs).
pub fn upcoming_events(from: DateTime<Utc>, horizon_days: u32) -> Vec<SkyEvent> {
    let start = start_of_day_utc(from);
    let end = start + chrono::Duration::days(horizon_days as i64);
    let mut events = Vec::new();

    for shower in meteor_showers() {
        if let Some(peak) = next_peak(&shower, start) {
            if peak <= end {
                events.push(meteor_event(&shower, peak));
            }
        }
    }

    for (target, name, note) in [
        (0.0, "Bulan Baru", "Langit paling gelap."),
        (180.0, "Bulan Purnama", "Bulan paling terang."),
    ] {
        let mut at = next_phase_at(start, target);
        // `next_phase_at` dari tengah hari bisa di hari yang sama; tetapkan
        // ke tanggal fase itu apa adanya (presisi jam aproksimasi sinodik).
        loop {
            if at > end {
                break;
            }
            events.push(SkyEvent {
                id: format!("moon-{}-{}", target as i32, at.date_naive()),
                kind: SkyEventKind::MoonPhase,
                title: name.to_string(),
                date: at,
                note: note.to_string(),
            });
            at += chrono::Duration::days(SYNODIC_DAYS as i64);
        }
    }

    events.sort_by_key(|e| e.date);
    events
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

    #[test]
    fn phase_names_at_cardinal_angles() {
        assert_eq!(moon_phase_name(0.0), "Bulan Baru");
        assert_eq!(moon_phase_name(90.0), "Bulan Separuh Awal");
        assert_eq!(moon_phase_name(180.0), "Bulan Purnama");
        assert_eq!(moon_phase_name(270.0), "Bulan Separuh Akhir");
        assert_eq!(moon_phase_name(359.0), "Bulan Baru");
        assert_eq!(moon_phase_name(-90.0), "Bulan Separuh Akhir");
    }

    #[test]
    fn illumination_extremes() {
        assert!(moon_illumination(0.0) < 1e-9);
        assert!((moon_illumination(180.0) - 1.0).abs() < 1e-9);
        assert!((moon_illumination(90.0) - 0.5).abs() < 1e-9);
    }

    #[test]
    fn epoch_is_new_moon() {
        let angle = moon_phase_angle_deg(new_moon_epoch());
        assert!(angle < 1.0 || angle > 359.0, "angle={angle}");
        let tonight = compute_tonight(new_moon_epoch());
        assert_eq!(tonight.moon.phase_name, "Bulan Baru");
        assert!(tonight.moon.illumination_percent <= 1);
    }

    #[test]
    fn upcoming_includes_perseids_and_moon_phases() {
        let events = upcoming_events(utc(2026, 8, 1), 120);
        assert!(
            events
                .iter()
                .any(|e| e.id.starts_with("meteor-perseids-2026-08-12")),
            "perseids harus ada: {:?}",
            events.iter().map(|e| &e.id).collect::<Vec<_>>()
        );
        assert!(events.iter().any(|e| e.kind == SkyEventKind::MoonPhase));
        assert!(events.windows(2).all(|w| w[0].date <= w[1].date));
    }

    #[test]
    fn tonight_on_geminid_peak_lists_shower() {
        let tonight = compute_tonight(utc(2026, 12, 14));
        assert_eq!(tonight.active_meteor_showers.len(), 1);
        assert_eq!(tonight.active_meteor_showers[0].id, "geminids");
        assert!(tonight
            .tonight_events
            .iter()
            .any(|e| e.id == "meteor-geminids"));
    }
}
