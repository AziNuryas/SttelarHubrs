//! Design token StellarHub 2.0.
//!
//! Sumber: token lama `app/globals.css` (audit UI/UX) + skill ui-ux-pro-max
//! (style `dark-mode-oled`, aturan kontras). Palet generik dataset skill
//! (amber energi) DITOLAK — bertentangan dengan identitas master plan
//! "Premium Dark Space". Lihat `docs/design/design-system.md`.

pub mod color {
    // Tema gelap (default) — dari token lama.
    pub const BG: &str = "#07090f";
    pub const SURFACE: &str = "#0c0e1a";
    pub const ELEVATED: &str = "#111424";
    pub const TEXT: &str = "#e2e8f0";
    /// Solid (bukan alpha 0.55 lama) agar kontras >= 4.5:1 di atas BG.
    pub const TEXT_MUTED: &str = "#94a3b8";
    pub const TEXT_FAINT: &str = "#7d8aa0";
    pub const ACCENT: &str = "#818cf8";
    pub const ACCENT_2: &str = "#38bdf8";
    pub const SUCCESS: &str = "#10b981";
    pub const DANGER: &str = "#f87171";
    pub const WARNING: &str = "#fbbf24";
    pub const BORDER: &str = "rgba(255,255,255,0.08)";

    // Tema terang.
    pub const LIGHT_BG: &str = "#f8fafc";
    pub const LIGHT_SURFACE: &str = "#ffffff";
    pub const LIGHT_ELEVATED: &str = "#f1f5f9";
    pub const LIGHT_TEXT: &str = "#0f172a";
    pub const LIGHT_TEXT_MUTED: &str = "#475569";
    pub const LIGHT_BORDER: &str = "rgba(15,23,42,0.12)";
}

pub mod font {
    /// Heading: Space Grotesk (saran tipografi skill, cocok tema antariksa).
    /// Isi: DM Sans (token lama). Mono: ui-monospace.
    pub const HEADING: &str = "'Space Grotesk', 'DM Sans', sans-serif";
    pub const BODY: &str = "'DM Sans', ui-sans-serif, system-ui, sans-serif";
    pub const MONO: &str = "ui-monospace, 'JetBrains Mono', monospace";
}

/// Skala spacing 4pt (density standar skill: 16–64px).
pub mod spacing {
    pub const XS: &str = "4px";
    pub const SM: &str = "8px";
    pub const MD: &str = "16px";
    pub const LG: &str = "24px";
    pub const XL: &str = "32px";
    pub const XXL: &str = "48px";
}

pub mod radius {
    pub const SM: &str = "6px";
    pub const MD: &str = "10px";
    pub const LG: &str = "16px";
    pub const XL: &str = "28px";
    pub const FULL: &str = "999px";
}

/// Durasi motion (dalaman skill: hover 150–300ms, exit lebih cepat dari enter).
pub mod motion {
    pub const FAST_MS: u32 = 150;
    pub const BASE_MS: u32 = 240;
    pub const SLOW_MS: u32 = 380;
}

/// Target sentuh minimum (skill: 44pt iOS / 48dp Android — pakai 44px web).
pub const TOUCH_TARGET_MIN: &str = "44px";

/// Rasio kontras WCAG antara dua warna hex `#RRGGBB` (untuk test token).
pub fn contrast_ratio(fg_hex: &str, bg_hex: &str) -> f64 {
    fn luminance(hex: &str) -> f64 {
        let h = hex.trim_start_matches('#');
        let rgb = [
            u8::from_str_radix(&h[0..2], 16).unwrap_or(0),
            u8::from_str_radix(&h[2..4], 16).unwrap_or(0),
            u8::from_str_radix(&h[4..6], 16).unwrap_or(0),
        ];
        let lin: Vec<f64> = rgb
            .iter()
            .map(|&c| {
                let s = c as f64 / 255.0;
                if s <= 0.03928 {
                    s / 12.92
                } else {
                    ((s + 0.055) / 1.055).powf(2.4)
                }
            })
            .collect();
        0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2]
    }
    let (l1, l2) = (luminance(fg_hex), luminance(bg_hex));
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

/// Inisial avatar dari nama (porting palet avatar feed lama).
pub fn initials(name: &str) -> String {
    let mut out = String::new();
    for word in name.split_whitespace().take(2) {
        if let Some(ch) = word.chars().next() {
            out.extend(ch.to_uppercase());
        }
    }
    if out.is_empty() {
        "?".to_string()
    } else {
        out
    }
}

const AVATAR_PALETTES: [(&str, &str); 6] = [
    ("#7c3aed", "#4f46e5"),
    ("#0ea5e9", "#06b6d4"),
    ("#ec4899", "#f43f5e"),
    ("#10b981", "#059669"),
    ("#f59e0b", "#f97310"),
    ("#8b5cf6", "#a855f7"),
];

/// Pasangan gradien deterministik dari nama (sama seperti `pal()` lama).
pub fn palette_for_name(name: &str) -> (&'static str, &'static str) {
    let seed = name.chars().next().map(|c| c as usize).unwrap_or(65);
    AVATAR_PALETTES[seed % AVATAR_PALETTES.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_text_contrast_at_least_aa() {
        assert!(contrast_ratio(color::TEXT, color::BG) >= 7.0);
        assert!(contrast_ratio(color::TEXT_MUTED, color::BG) >= 4.5);
        assert!(contrast_ratio(color::ACCENT, color::BG) >= 4.5);
    }

    #[test]
    fn light_text_contrast_at_least_aa() {
        assert!(contrast_ratio(color::LIGHT_TEXT, color::LIGHT_BG) >= 7.0);
        assert!(contrast_ratio(color::LIGHT_TEXT_MUTED, color::LIGHT_BG) >= 4.5);
    }

    #[test]
    fn initials_behavior() {
        assert_eq!(initials("azi nuryas"), "AN");
        assert_eq!(initials("bima"), "B");
        assert_eq!(initials("  "), "?");
        assert_eq!(initials(""), "?");
    }

    #[test]
    fn palette_is_deterministic() {
        assert_eq!(palette_for_name("Galileo"), palette_for_name("Galileo"));
    }
}
