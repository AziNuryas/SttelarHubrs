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

fn Nav() -> Element {
    rsx! {
        nav { class: "sh-nav",
            strong { "StellarHub 2.0" }
            Link { to: Route::Home {}, "Beranda" }
            Link { to: Route::Nasa {}, "NASA APOD" }
            Link { to: Route::Epic {}, "EPIC" }
            Link { to: Route::Eonet {}, "EONET" }
            Link { to: Route::Search {}, "Cari" }
            Link { to: Route::Feed {}, "Feed" }
            Link { to: Route::Observations {}, "Observasi" }
            Link { to: Route::Sky {}, "Sky" }
            Link { to: Route::Notifications {}, "Notifikasi" }
            Link { to: Route::Profile {}, "Profil" }
            Link { to: Route::Settings {}, "Pengaturan" }
            Link { to: Route::Login {}, "Masuk" }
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
