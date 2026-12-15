//! StellarHub 2.0 web app — PoC Phase 1.
//! Tujuan: buktikan Dioxus web + Router + komponen `stellarhub-ui` + CSS token.
//! Fitur nyata (feed, APOD, auth) masuk Phase 4+.
#![allow(non_snake_case)]

use dioxus::prelude::*;
use dioxus_router::prelude::*;
use stellarhub_ui::{Button, BASE_CSS};

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");

#[derive(Routable, Clone, Debug, PartialEq)]
enum Route {
    #[route("/")]
    Home {},
    #[route("/sky")]
    Sky {},
    #[route("/feed")]
    Feed {},
}

fn main() {
    dioxus::launch(App);
}

fn App() -> Element {
    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Stylesheet { href: MAIN_CSS }
        style { "{BASE_CSS}" }
        Router::<Route> {}
    }
}

fn Nav() -> Element {
    rsx! {
        nav { class: "sh-nav",
            strong { "StellarHub 2.0" }
            Link { to: Route::Home {}, "Beranda" }
            Link { to: Route::Sky {}, "Sky" }
            Link { to: Route::Feed {}, "Feed" }
        }
    }
}

#[component]
fn Home() -> Element {
    let mut count = use_signal(|| 0);
    rsx! {
        Nav {}
        main { class: "sh-card",
            h1 { "StellarHub 2.0" }
            p { "PoC Dioxus web: routing, komponen, token desain." }
            p { "Klik: {count}" }
            Button {
                label: "Tambah".to_string(),
                onclick: move |_| count += 1,
            }
        }
    }
}

#[component]
fn Sky() -> Element {
    rsx! {
        Nav {}
        main { class: "sh-card",
            h1 { "Tonight's Sky" }
            p { "Placeholder PoC — algoritme astronomy-engine lama diporting Phase 4." }
        }
    }
}

#[component]
fn Feed() -> Element {
    rsx! {
        Nav {}
        main { class: "sh-card",
            h1 { "Feed" }
            p { "Placeholder PoC — feed sosial masuk Phase 5." }
        }
    }
}
