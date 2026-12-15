//! StellarHub 2.0 mobile (Dioxus mobile) — scaffold Phase 7.
//! Shell minimal bukti renderer mobile; navigasi bawah & safe-area
//! menyusul mengikuti panduan skill ui-ux-pro-max untuk app UI.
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
        main { style: "display:grid;gap:16px;padding:16px;",
            h1 { "StellarHub 2.0" }
            Card {
                p { "PoC mobile Dioxus (WebView). Target sentuh >= 44px dari design system." }
                div { style: "display:flex;gap:8px;margin:12px 0;",
                    Badge { label: "mobile".to_string(), tone: BadgeTone::Accent }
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
