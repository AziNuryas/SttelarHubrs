//! StellarHub 2.0 desktop (Dioxus desktop/WebView) — PoC Phase 7.
//! Shell minimal yang membuktikan renderer desktop + design system yang sama.
//! Halaman lengkap (router web) diporting bertahap; lihat docs phase7.
#![allow(non_snake_case)]

use dioxus::prelude::*;
use stellarhub_ui::{base_css, Badge, BadgeTone, Button, Card};

fn main() {
    dioxus::launch(App);
}

fn App() -> Element {
    let mut count = use_signal(|| 0);
    let css = base_css();
    rsx! {
        style { "{css}" }
        main { style: "display:grid;gap:16px;padding:24px;max-width:720px;",
            h1 { "StellarHub 2.0 — Desktop" }
            Card {
                p { "PoC desktop Dioxus: WebView renderer, design system yang sama dengan web." }
                div { style: "display:flex;gap:12px;align-items:center;margin:12px 0;",
                    Badge { label: "desktop".to_string(), tone: BadgeTone::Accent }
                    Badge { label: "Phase 7".to_string(), tone: BadgeTone::Success }
                }
                p { "Klik: {count}" }
                Button {
                    label: "Tambah".to_string(),
                    onclick: move |_| count += 1,
                }
            }
        }
    }
}
