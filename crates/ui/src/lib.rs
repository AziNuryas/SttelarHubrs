//! StellarHub 2.0 design system — PoC Phase 1.
//! Baru `Button`. Komponen lain (Input, Card, Avatar, ...) masuk Phase 3,
//! didorong kebutuhan halaman nyata, bukan dibuat sekaligus.

use dioxus::prelude::*;

/// Tombol utama design system. Warna mengikuti token lama globals.css:
/// gradien indigo `#818cf8` -> sky `#38bdf8`, teks gelap di atasnya.
#[component]
pub fn Button(label: String, onclick: Option<EventHandler<MouseEvent>>) -> Element {
    rsx! {
        button {
            class: "sh-button",
            onclick: move |evt| {
                if let Some(handler) = &onclick {
                    handler.call(evt);
                }
            },
            "{label}"
        }
    }
}

/// CSS dasar token desain (satu stylesheet di Phase 3: warna, tipografi,
/// spacing, radius dari audit UI/UX).
pub const BASE_CSS: &str = r#"
:root {
  --bg: #07090f; --surface: #0c0e1a; --elevated: #111424;
  --text: rgba(226,232,240,.95); --text-2: rgba(148,163,184,.8);
  --accent: #818cf8; --accent-2: #38bdf8;
  --grad-text: linear-gradient(120deg,#c4b5fd,#818cf8,#38bdf8);
  --r-md: 10px; --font: 'DM Sans', ui-sans-serif, system-ui, sans-serif;
}
body { background: var(--bg); color: var(--text); font-family: var(--font); }
.sh-button {
  background: linear-gradient(135deg,#6d28d9,#0ea5e9); color: #fff;
  border: 0; border-radius: var(--r-md); padding: .6rem 1.1rem;
  font-weight: 700; cursor: pointer; transition: transform 150ms ease, filter 150ms ease;
}
.sh-button:hover { transform: translateY(-1px); filter: brightness(1.15); }
.sh-button:active { transform: translateY(0); }
.sh-card {
  background: rgba(255,255,255,.04); border: 1px solid rgba(255,255,255,.07);
  border-radius: 16px; padding: 1rem; backdrop-filter: blur(8px);
}
"#;
