//! Halaman area akun: Masuk (token), Notifikasi, Profil, Pengaturan.
//! Login penuh (email/password via Supabase Auth REST) adalah tahap auth
//! klien berikutnya; halaman Masuk saat ini menerima JWT yang diverifikasi
//! server (access token sesi Supabase / token dev HS256).

use dioxus::prelude::*;
use serde_json::json;

use stellarhub_ui::{Badge, Button, ButtonVariant, Card, ErrorSummary, Input, Skeleton, TabBar};

use crate::{api_client, Session};

// ── Masuk / token ──────────────────────────────────────────────────────────

#[component]
pub fn LoginPage() -> Element {
    let mut session = use_context::<Session>();
    let mut token_input = use_signal(String::new);
    let mut saved = use_signal(|| false);
    rsx! {
        main { style: "display:grid;gap:16px;max-width:560px;",
            h1 { "Masuk" }
            Card {
                p {
                    "Tempel JWT (access token sesi). Token diverifikasi server pada setiap request "
                    "dan tidak pernah ditampilkan kembali."
                }
                Input {
                    id: "token",
                    label: "JWT token",
                    value: "{token_input}",
                    input_type: "password",
                    autocomplete: "current-password",
                    oninput: move |evt: FormEvent| token_input.set(evt.value()),
                }
                Button {
                    label: "Simpan token",
                    onclick: move |_| {
                        let value = token_input.read().trim().to_string();
                        if !value.is_empty() {
                            session.token.set(Some(value));
                            token_input.set(String::new());
                            saved.set(true);
                        }
                    },
                }
                if *saved.read() {
                    p { "Token tersimpan di memori sesi. Buka halaman Feed untuk mencoba." }
                }
                if session.token.read().is_some() {
                    p { "Status: token aktif." }
                } else {
                    p { "Status: belum masuk." }
                }
            }
        }
    }
}

// ── Notifikasi ─────────────────────────────────────────────────────────────

#[component]
pub fn NotificationsPage() -> Element {
    let session = use_context::<Session>();
    let token = session.token.read().clone();
    let mut list = use_resource(move || {
        let token = token.clone();
        async move { api_client(token).notifications(50).await }
    });
    rsx! {
        main { style: "display:grid;gap:16px;",
            div { style: "display:flex;gap:12px;align-items:center;flex-wrap:wrap;",
                h1 { "Notifikasi" }
                Button {
                    label: "Tandai semua dibaca",
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| {
                        let token = session.token.read().clone();
                        spawn(async move {
                            let _ = api_client(token).mark_all_notifications_read().await;
                            list.restart();
                        });
                    },
                }
            }
            match &*list.read() {
                None => rsx! { Skeleton { height: "80px".to_string() } },
                Some(Err(e)) => rsx! {
                    ErrorSummary { errors: vec![format!("Gagal memuat notifikasi: {e}")] }
                },
                Some(Ok(items)) if items.is_empty() => rsx! {
                    Card { p { "Belum ada notifikasi." } }
                },
                Some(Ok(items)) => rsx! {
                    for item in items.iter() {
                        {
                            let id = item.id.clone();
                            let read = item.is_read;
                            let created_label = item.created_at.format("%Y-%m-%d %H:%M").to_string();
                            let key_id = id.clone();
                            rsx! {
                                Card {
                                    key: "{key_id}",
                                    div { style: "display:flex;gap:8px;align-items:center;flex-wrap:wrap;",
                                        strong { "{item.notification_type}" }
                                        Badge {
                                            label: if read { "Dibaca".to_string() } else { "Baru".to_string() },
                                        }
                                    }
                                    p { "{item.message.clone().unwrap_or_default()}" }
                                    p { style: "color:var(--text-muted);", "{created_label}" }
                                    if !read {
                                        Button {
                                            label: "Tandai dibaca",
                                            variant: ButtonVariant::Ghost,
                                            onclick: move |_| {
                                                let id = id.clone();
                                                let token = session.token.read().clone();
                                                spawn(async move {
                                                    let _ = api_client(token).mark_notification_read(&id).await;
                                                    list.restart();
                                                });
                                            },
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
            }
        }
    }
}

// ── Profil ─────────────────────────────────────────────────────────────────

#[component]
pub fn ProfilePage() -> Element {
    let session = use_context::<Session>();
    let mut username = use_signal(String::new);
    let mut query = use_signal(|| None::<String>);
    let profile = use_resource(move || async move {
        match &*query.read() {
            None => std::future::pending().await,
            Some(name) => {
                let name = name.clone();
                api_client(None).profile(&name).await
            }
        }
    });
    let mut full_name = use_signal(String::new);
    let mut own_error = use_signal(|| None::<String>);
    let has_token = session.token.read().is_some();

    rsx! {
        main { style: "display:grid;gap:16px;",
            h1 { "Profil" }
            Card {
                Input {
                    id: "profile-username",
                    label: "Username publik",
                    value: "{username}",
                    oninput: move |evt: FormEvent| username.set(evt.value()),
                }
                Button {
                    label: "Lihat profil",
                    onclick: move |_| {
                        let name = username.read().trim().to_string();
                        if !name.is_empty() {
                            query.set(Some(name));
                        }
                    },
                }
                match &*profile.read() {
                    None => rsx! { p { "Isi username lalu tekan Lihat profil." } },
                    Some(Err(e)) => rsx! {
                        ErrorSummary { errors: vec![format!("Profil tidak ditemukan / gagal: {e}")] }
                    },
                    Some(Ok(data)) => rsx! {
                        h2 { "{data.profile.full_name.clone().unwrap_or_else(|| data.profile.username.clone().unwrap_or_default())}" }
                        p { "@{data.profile.username.clone().unwrap_or_default()}" }
                        if let Some(bio) = &data.profile.bio {
                            p { "{bio}" }
                        }
                        p { style: "color:var(--text-muted);",
                            "{data.stats.followers} pengikut · {data.stats.following} mengikuti · {data.stats.posts} postingan"
                        }
                    },
                }
            }
            if has_token {
                Card {
                    h2 { "Profil saya" }
                    Input {
                        id: "profile-full-name",
                        label: "Nama lengkap",
                        value: "{full_name}",
                        oninput: move |evt: FormEvent| full_name.set(evt.value()),
                    }
                    if let Some(msg) = own_error.read().as_ref() {
                        ErrorSummary { errors: vec![msg.clone()] }
                    }
                    Button {
                        label: "Simpan nama",
                        onclick: move |_| {
                            let name = full_name.read().clone();
                            let token = session.token.read().clone();
                            spawn(async move {
                                match api_client(token)
                                    .update_profile(json!({ "full_name": name }))
                                    .await
                                {
                                    Ok(_) => own_error.set(None),
                                    Err(e) => own_error.set(Some(e.to_string())),
                                }
                            });
                        },
                    }
                }
            }
        }
    }
}

// ── Pengaturan ─────────────────────────────────────────────────────────────

#[component]
pub fn SettingsPage() -> Element {
    let session = use_context::<Session>();
    let token = session.token.read().clone();
    let token_prefs = token.clone();
    let prefs = use_resource(move || {
        let token = token_prefs.clone();
        async move { api_client(token).preferences().await }
    });
    let mut blocked = use_resource(move || {
        let token = token.clone();
        async move { api_client(token).blocked().await }
    });
    let mut theme_idx = use_signal(|| 0usize);
    let mut notif = use_signal(|| true);
    let mut status = use_signal(|| None::<String>);

    rsx! {
        main { style: "display:grid;gap:16px;max-width:640px;",
            h1 { "Pengaturan" }
            match &*prefs.read() {
                None => rsx! { Skeleton { height: "120px".to_string() } },
                Some(Err(e)) => rsx! {
                    ErrorSummary { errors: vec![format!("Gagal memuat preferensi: {e}")] }
                    p { "Masuk dulu lewat halaman Masuk." }
                },
                Some(Ok(_)) => rsx! {
                    Card {
                        h2 { "Preferensi" }
                        TabBar {
                            labels: vec!["dark".to_string(), "light".to_string()],
                            active: *theme_idx.read(),
                            on_select: move |i: usize| theme_idx.set(i),
                        }
                        div { style: "margin:12px 0;",
                            Button {
                                label: if *notif.read() {
                                    "Notifikasi NASA: aktif".to_string()
                                } else {
                                    "Notifikasi NASA: nonaktif".to_string()
                                },
                                variant: ButtonVariant::Ghost,
                                onclick: move |_| notif.toggle(),
                            }
                        }
                        if let Some(msg) = status.read().as_ref() {
                            p { "{msg}" }
                        }
                        Button {
                            label: "Simpan preferensi",
                            onclick: move |_| {
                                let theme = if *theme_idx.read() == 1 { "light" } else { "dark" };
                                let on = *notif.read();
                                let token = session.token.read().clone();
                                spawn(async move {
                                    match api_client(token).put_preferences(theme, on).await {
                                        Ok(_) => status.set(Some("Preferensi tersimpan.".into())),
                                        Err(e) => status.set(Some(format!("Gagal: {e}"))),
                                    }
                                });
                            },
                        }
                    }
                },
            }
            Card {
                h2 { "Pengguna diblokir" }
                match &*blocked.read() {
                    None => rsx! { Skeleton { height: "60px".to_string() } },
                    Some(Err(e)) => rsx! { p { "Gagal memuat daftar blokir: {e}" } },
                    Some(Ok(items)) => {
                        let arr = items.as_array().cloned().unwrap_or_default();
                        if arr.is_empty() {
                            rsx! { p { "Tidak ada pengguna diblokir." } }
                        } else {
                            rsx! {
                                for item in arr.iter() {
                                    {
                                        let uid = item["blocked_user_id"].as_str().unwrap_or_default().to_string();
                                        let uname = item["username"].as_str().unwrap_or("").to_string();
                                        let key_uid = uid.clone();
                                        rsx! {
                                            div { key: "{key_uid}", style: "display:flex;gap:8px;align-items:center;margin:8px 0;",
                                                span { "{uname} ({uid})" }
                                                Button {
                                                    label: "Buka blokir",
                                                    variant: ButtonVariant::Ghost,
                                                    onclick: move |_| {
                                                        let uid = uid.clone();
                                                        let token = session.token.read().clone();
                                                        spawn(async move {
                                                            let _ = api_client(token).unblock_user(&uid).await;
                                                            blocked.restart();
                                                        });
                                                    },
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
