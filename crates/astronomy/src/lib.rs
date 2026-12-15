//! Perhitungan astronomi StellarHub 2.0.
//!
//! Port dari `lib/sky` versi lama (TypeScript + astronomy-engine):
//! - kalender hujan meteor: data statis + `next_peak`/`is_peak_day` — sama persis.
//! - fase bulan: nama fase (ambang sama) + sudut & iluminasi aproksimasi
//!   sinodik (siklus 29.53058867 hari dari epoch bulan baru 2000-01-06).
//!
//! SENGAJA BELUM diporting: moonrise/sunset, gerhana, oposisi planet —
//! versi lama memakai astronomy-engine (ephemeris presisi). Di Rust port
//! ini field-nya `None`/tidak dihasilkan daripada memberi angka palsu.
//! Evaluasi crate ephemeris adalah tugas lanjutan (lihat docs phase 4).

pub mod events;
pub mod meteor_showers;

pub use events::{
    compute_tonight, moon_phase_angle_deg, moon_phase_name, upcoming_events, SkyEvent, TonightSky,
};
pub use meteor_showers::{is_peak_day, meteor_showers, next_peak, MeteorShower, MeteorShowerDef};
