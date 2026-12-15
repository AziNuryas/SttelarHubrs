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
use stellarhub_ui::{
    base_css, Avatar, Badge, BadgeTone, Button, ButtonVariant, Card, ErrorSummary, FeedPostCard,
    Input, Skeleton, TabBar,
};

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
    let mut count = use_signal(|| 0);
    let mut email = use_signal(String::new);
    let mut tab = use_signal(|| 0usize);
    let mut liked = use_signal(|| false);
    let email_error = if email.read().is_empty() || email.read().contains('@') {
        None
    } else {
        Some("Masukkan alamat email yang valid.".to_string())
    };
    rsx! {
        Nav {}
        main { class: "sh-card",
            h1 { "StellarHub 2.0" }
            p { "Platform komunitas astronomi — Dioxus + Axum + Rust." }
            p { "Klik: {count}" }
            Button {
                label: "Tambah".to_string(),
                onclick: move |_| count += 1,
            }
        }
        section { style: "margin-top:24px;display:grid;gap:16px;",
            Card {
                h2 { "Showcase design system (Phase 3)" }
                div { style: "display:flex;gap:12px;align-items:center;margin:12px 0;",
                    Avatar { name: "Azi Nuryas" }
                    Avatar { name: "Galileo Galilei", size: 56 }
                    Badge { label: "APOD hari ini".to_string(), tone: BadgeTone::Accent }
                    Badge { label: "Baru".to_string(), tone: BadgeTone::Success }
                }
                TabBar {
                    labels: vec!["Beranda".to_string(), "Sky".to_string(), "Feed".to_string()],
                    active: *tab.read(),
                    on_select: move |i: usize| tab.set(i),
                }
                Input {
                    id: "demo-email",
                    label: "Email",
                    value: "{email}",
                    input_type: "email",
                    autocomplete: "email",
                    error: email_error,
                    oninput: move |evt: FormEvent| email.set(evt.value()),
                }
                Skeleton { width: "60%".to_string(), height: "16px".to_string() }
                Button {
                    label: "Hapus (demo)".to_string(),
                    variant: ButtonVariant::Danger,
                }
            }
            FeedPostCard {
                author: "Komunitas Astronomi".to_string(),
                time_label: "baru saja".to_string(),
                content: "Contoh kartu post presentational dari design system.".to_string(),
                liked: *liked.read(),
                like_count: if *liked.read() { 13 } else { 12 },
                on_like: move |_| liked.toggle(),
                span { "Komentar masuk Phase 5" }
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
