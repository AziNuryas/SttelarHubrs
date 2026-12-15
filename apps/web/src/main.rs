//! StellarHub 2.0 web app (Dioxus) — Phase 6 client.
//! Halaman: Beranda (showcase), NASA APOD, Feed, Observasi, Sky,
//! Notifikasi, Profil, Pengaturan, Masuk (token).
//! Catatan: base URL API masih default localhost:8080 dari api-client;
//! konfigurasi per-deploy (env dx) adalah pekerjaan deployment Phase 9.
#![allow(non_snake_case)]

mod pages;

use dioxus::prelude::*;
use dioxus_router::prelude::*;

use stellarhub_api_client::{ApiClient, ApodResponse};
use stellarhub_ui::{base_css, Button, ButtonVariant, Card, ErrorSummary, Skeleton};

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");

/// Sesi klien: JWT di memori saja (tidak disimpan persisten — lihat ADR-001).
#[derive(Clone)]
pub struct Session {
    pub token: Signal<Option<String>>,
}

pub(crate) fn api_client(token: Option<String>) -> ApiClient {
    let base = ApiClient::default().base_url().to_string();
    ApiClient::with_token(base, token)
}

#[derive(Routable, Clone, Debug, PartialEq)]
enum Route {
    #[route("/")]
    Home {},
    #[route("/nasa")]
    Nasa {},
    #[route("/epic")]
    Epic {},
    #[route("/eonet")]
    Eonet {},
    #[route("/search")]
    Search {},
    #[route("/post/{id}")]
    Post { id: String },
    #[route("/feed")]
    Feed {},
    #[route("/observations")]
    Observations {},
    #[route("/sky")]
    Sky {},
    #[route("/notifications")]
    Notifications {},
    #[route("/profile")]
    Profile {},
    #[route("/settings")]
    Settings {},
    #[route("/login")]
    Login {},
}

fn main() {
    dioxus::launch(App);
}

fn App() -> Element {
    // Signal::new (bukan use_signal): hook di dalam closure provider
    // memicu panic "hook list is already borrowed" saat mount.
    use_context_provider(|| Session {
        token: Signal::new(None::<String>),
    });
    let css = base_css();
    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link {
            rel: "preconnect",
            href: "https://fonts.googleapis.com",
        }
        document::Link {
            rel: "stylesheet",
            href: "https://fonts.googleapis.com/css2?family=DM+Sans:opsz,wght@9..40,400..800&family=Space+Grotesk:wght@500;700&display=swap",
        }
        document::Stylesheet { href: MAIN_CSS }
        style { "{css}" }
        Router::<Route> {}
    }
}

fn is_active(route: &Route, target: &Route) -> bool {
    std::mem::discriminant(route) == std::mem::discriminant(target)
}

/// Navbar melayang di tengah (gaya pill proyek lama + skill glassmorphism):
/// logo kiri, menu tengah dengan penanda aktif per-route, CTA putih kanan,
/// hamburger + drawer kaca di layar kecil.
#[component]
fn Nav() -> Element {
    let session = use_context::<Session>();
    let has_token = session.token.read().is_some();
    let current = use_route::<Route>();
    let mut open = use_signal(|| false);
    let link = |target: &Route| {
        if is_active(&current, target) {
            "sh-topnav-link is-active"
        } else {
            "sh-topnav-link"
        }
    };
    let drawer_link = |target: &Route| {
        if is_active(&current, target) {
            "sh-topnav-drawer-link is-active"
        } else {
            "sh-topnav-drawer-link"
        }
    };
    rsx! {
        header { class: "sh-topnav-wrap",
            div { class: "sh-topnav-pill",
                div { class: "sh-topnav-glass" }
                div { class: "sh-topnav-tint" }
                div { class: "sh-topnav-shine" }
                div { class: "sh-topnav-rim" }
                div { class: "sh-topnav-bar",
                    Link { class: "sh-topnav-logo", to: Route::Home {},
                        span { class: "sh-topnav-logo-box", "S" }
                        span { class: "sh-topnav-logo-text",
                            span { class: "sh-topnav-logo-name", "StellarHub" }
                            span { class: "sh-topnav-logo-sub", "Cosmic Community" }
                        }
                    }
                    div { class: "sh-topnav-divider" }
                    nav { class: "sh-topnav-links", "aria-label": "Navigasi utama",
                        Link { class: link(&Route::Home {}), to: Route::Home {}, "Beranda" }
                        Link { class: link(&Route::Nasa {}), to: Route::Nasa {}, "NASA APOD" }
                        Link { class: link(&Route::Epic {}), to: Route::Epic {}, "EPIC" }
                        Link { class: link(&Route::Eonet {}), to: Route::Eonet {}, "EONET" }
                        Link { class: link(&Route::Search {}), to: Route::Search {}, "Cari" }
                        Link { class: link(&Route::Feed {}), to: Route::Feed {}, "Feed" }
                        Link { class: link(&Route::Observations {}), to: Route::Observations {}, "Observasi" }
                        Link { class: link(&Route::Sky {}), to: Route::Sky {}, "Sky" }
                    }
                    div { class: "sh-topnav-actions",
                        if has_token {
                            Link { class: "sh-topnav-cta", to: Route::Profile {}, "Profil" }
                        } else {
                            Link { class: "sh-topnav-cta", to: Route::Login {}, "Masuk" }
                        }
                    }
                    button {
                        class: if *open.read() { "sh-topnav-ham is-open" } else { "sh-topnav-ham" },
                        "aria-label": "Buka menu",
                        "aria-expanded": if *open.read() { "true" } else { "false" },
                        onclick: move |_| open.toggle(),
                        span {}
                        span {}
                        span {}
                    }
                }
            }
            if *open.read() {
                div { class: "sh-topnav-drawer",
                    Link { class: drawer_link(&Route::Home {}), to: Route::Home {}, "Beranda" }
                    Link { class: drawer_link(&Route::Nasa {}), to: Route::Nasa {}, "NASA APOD" }
                    Link { class: drawer_link(&Route::Epic {}), to: Route::Epic {}, "EPIC" }
                    Link { class: drawer_link(&Route::Eonet {}), to: Route::Eonet {}, "EONET" }
                    Link { class: drawer_link(&Route::Search {}), to: Route::Search {}, "Cari" }
                    Link { class: drawer_link(&Route::Feed {}), to: Route::Feed {}, "Feed" }
                    Link { class: drawer_link(&Route::Observations {}), to: Route::Observations {}, "Observasi" }
                    Link { class: drawer_link(&Route::Sky {}), to: Route::Sky {}, "Sky" }
                    Link { class: drawer_link(&Route::Notifications {}), to: Route::Notifications {}, "Notifikasi" }
                    Link { class: drawer_link(&Route::Profile {}), to: Route::Profile {}, "Profil" }
                    Link { class: drawer_link(&Route::Settings {}), to: Route::Settings {}, "Pengaturan" }
                    Link { class: drawer_link(&Route::Login {}), to: Route::Login {}, "Masuk" }
                }
            }
        }
    }
}

#[component]
fn Home() -> Element {
    rsx! {
        Nav {}
        section { class: "sh-hero",
            h1 { class: "sh-hero-title", "Jelajahi langit bersama StellarHub" }
            p { class: "sh-hero-sub",
                "Data NASA real-time, komunitas astronomi Indonesia, dan catatan observasi langitmu — "
                "dalam satu aplikasi Rust untuk web, desktop, dan mobile."
            }
            div { class: "sh-hero-cta",
                Link {
                    class: "sh-button sh-button-primary sh-link-btn",
                    to: Route::Feed {},
                    "Buka Feed Komunitas"
                }
                Link {
                    class: "sh-button sh-button-ghost sh-link-btn",
                    to: Route::Nasa {},
                    "Lihat APOD Hari Ini"
                }
            }
        }
        section { class: "sh-feature-grid",
            Card {
                h3 { "NASA Explorer" }
                p { "APOD, citra EPIC dari satelit DSCOVR, dan peristiwa bumi EONET — lengkap dengan favorit." }
                Link { to: Route::Epic {}, "Jelajahi EPIC" }
            }
            Card {
                h3 { "Feed Komunitas" }
                p { "Bagikan temuan langitmu, sukai dan komentari postingan pengamat lain." }
                Link { to: Route::Feed {}, "Ke Feed" }
            }
            Card {
                h3 { "Observasi & Sky Events" }
                p { "Catat observasi privat lengkap kondisi langit, bagikan ringkasannya ke feed, dan pantau hujan meteor terdekat." }
                Link { to: Route::Observations {}, "Catat Observasi" }
            }
        }
        section { class: "sh-card", style: "margin-top:40px;text-align:center;",
            h2 { "Siap mengamati malam ini?" }
            p { style: "color:var(--text-muted);",
                "Masuk dengan token sesi untuk mulai membagikan postingan dan catatan observasimu."
            }
            Link {
                class: "sh-button sh-button-primary sh-link-btn",
                to: Route::Login {},
                "Masuk"
            }
        }
    }
}

#[component]
fn Nasa() -> Element {
    let session = use_context::<Session>();
    let fav_token = session.token.read().clone();
    let mut favorites = use_resource(move || {
        let token = fav_token.clone();
        async move { api_client(token).favorites().await }
    });
    let fav_ids = pages::explorer::favorite_ids(&favorites);
    let apod = use_resource(move || async move {
        let client = ApiClient::default();
        client.apod(None).await
    });
    rsx! {
        Nav {}
        main { class: "sh-card",
            h1 { "Astronomy Picture of the Day" }
            match &*apod.read() {
                None => rsx! {
                    Skeleton { width: "40%".to_string(), height: "24px".to_string() }
                    Skeleton { height: "240px".to_string() }
                    Skeleton { width: "90%".to_string() }
                    Skeleton { width: "70%".to_string() }
                },
                Some(Err(e)) => rsx! {
                    ErrorSummary { errors: vec![format!("Gagal memuat APOD: {e}")] }
                    p { "Server API belum jalan? Jalankan stellarhub-server di port 8080." }
                },
                Some(Ok(ApodResponse::Single(item))) => rsx! {
                    h2 { "{item.title}" }
                    p { style: "color:var(--text-muted);", "{item.date}" }
                    if item.media_type.as_deref() == Some("image") {
                        img { class: "sh-post-image", src: "{item.url}", alt: "{item.title}" }
                    }
                    p { "{item.explanation}" }
                    {
                        let nasa_id = format!("apod:{}", item.date);
                        let is_fav = fav_ids.contains(&nasa_id);
                        let title = item.title.clone();
                        let image = item.url.clone();
                        rsx! {
                            Button {
                                label: if is_fav { "Favorit" } else { "Favoritkan" },
                                variant: if is_fav { ButtonVariant::Primary } else { ButtonVariant::Ghost },
                                onclick: move |_| {
                                    let nasa_id = nasa_id.clone();
                                    let title = title.clone();
                                    let image = image.clone();
                                    let token = session.token.read().clone();
                                    spawn(async move {
                                        let _ = api_client(token)
                                            .toggle_favorite(&nasa_id, Some(&title), Some(&image))
                                            .await;
                                        favorites.restart();
                                    });
                                },
                            }
                        }
                    }
                },
                Some(Ok(ApodResponse::Multiple(items))) => rsx! {
                    for (i, item) in items.iter().enumerate() {
                        div { key: "{i}",
                            h3 { "{item.title}" }
                            p { "{item.date}" }
                        }
                    }
                },
            }
        }
    }
}

#[component]
fn Sky() -> Element {
    let events = use_resource(move || async move { ApiClient::default().sky_events(120).await });
    rsx! {
        Nav {}
        main { style: "display:grid;gap:16px;",
            h1 { "Sky Events (120 hari)" }
            match &*events.read() {
                None => rsx! { Skeleton { height: "100px".to_string() } },
                Some(Err(e)) => rsx! {
                    ErrorSummary { errors: vec![format!("Gagal memuat sky events: {e}")] }
                },
                Some(Ok(items)) => rsx! {
                    for (i, event) in items.iter().enumerate() {
                        {
                            let date_label = event.date.format("%Y-%m-%d").to_string();
                            rsx! {
                                Card {
                                    key: "{i}",
                                    strong { "{event.title}" }
                                    p { style: "color:var(--text-muted);", "{date_label}" }
                                    p { "{event.note}" }
                                }
                            }
                        }
                    }
                },
            }
        }
    }
}

#[component]
fn Feed() -> Element {
    rsx! {
        Nav {}
        pages::feed::FeedPage {}
    }
}

#[component]
fn Observations() -> Element {
    rsx! {
        Nav {}
        pages::observations::ObservationsPage {}
    }
}

#[component]
fn Notifications() -> Element {
    rsx! {
        Nav {}
        pages::account::NotificationsPage {}
    }
}

#[component]
fn Profile() -> Element {
    rsx! {
        Nav {}
        pages::account::ProfilePage {}
    }
}

#[component]
fn Settings() -> Element {
    rsx! {
        Nav {}
        pages::account::SettingsPage {}
    }
}

#[component]
fn Epic() -> Element {
    rsx! {
        Nav {}
        pages::explorer::EpicPage {}
    }
}

#[component]
fn Eonet() -> Element {
    rsx! {
        Nav {}
        pages::explorer::EonetPage {}
    }
}

#[component]
fn Search() -> Element {
    rsx! {
        Nav {}
        pages::explorer::SearchPage {}
    }
}

#[component]
fn Post(id: String) -> Element {
    rsx! {
        Nav {}
        pages::explorer::PostPage { id }
    }
}

#[component]
fn Login() -> Element {
    rsx! {
        Nav {}
        pages::account::LoginPage {}
    }
}
