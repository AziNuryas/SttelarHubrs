//! Halaman observasi: form buat baru + daftar milik sendiri + share/unshare.

use dioxus::prelude::*;

use stellarhub_api_client::ObservationInput;
use stellarhub_ui::{Badge, BadgeTone, Button, ButtonVariant, Card, ErrorSummary, Input, Skeleton};

use crate::{api_client, Session};

#[component]
pub fn ObservationsPage() -> Element {
    let session = use_context::<Session>();
    let token = session.token.read().clone();
    let mut list = use_resource(move || {
        let token = token.clone();
        async move { api_client(token).my_observations().await }
    });
    let mut object_name = use_signal(String::new);
    let mut observed_at = use_signal(String::new);
    let mut location = use_signal(String::new);
    let mut shared_notes = use_signal(String::new);
    let mut private_notes = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut preview = use_signal(|| None::<String>);

    rsx! {
        main { style: "display:grid;gap:16px;",
            h1 { "Catatan Observasi" }
            Card {
                h2 { "Observasi baru" }
                Input {
                    id: "obs-name", label: "Nama objek", value: "{object_name}",
                    oninput: move |evt: FormEvent| object_name.set(evt.value()),
                }
                Input {
                    id: "obs-at", label: "Waktu observasi (ISO 8601)", value: "{observed_at}",
                    input_type: "datetime-local",
                    oninput: move |evt: FormEvent| observed_at.set(evt.value()),
                }
                Input {
                    id: "obs-location", label: "Lokasi (nama)",
                    value: "{location}",
                    oninput: move |evt: FormEvent| location.set(evt.value()),
                }
                Input {
                    id: "obs-shared", label: "Catatan publik (shared)",
                    value: "{shared_notes}",
                    oninput: move |evt: FormEvent| shared_notes.set(evt.value()),
                }
                Input {
                    id: "obs-private", label: "Catatan privat",
                    value: "{private_notes}",
                    oninput: move |evt: FormEvent| private_notes.set(evt.value()),
                }
                if let Some(msg) = error.read().as_ref() {
                    ErrorSummary { errors: vec![msg.clone()] }
                }
                Button {
                    label: "Simpan observasi",
                    onclick: move |_| {
                        let input = ObservationInput {
                            object_name: object_name.read().clone(),
                            observed_at: observed_at.read().clone(),
                            object_catalog_id: None,
                            object_type: None,
                            location_name: {
                                let v = location.read().trim().to_string();
                                if v.is_empty() { None } else { Some(v) }
                            },
                            latitude: None,
                            longitude: None,
                            share_exact_location: false,
                            bortle_scale: None,
                            seeing: None,
                            transparency: None,
                            private_notes: {
                                let v = private_notes.read().trim().to_string();
                                if v.is_empty() { None } else { Some(v) }
                            },
                            shared_notes: {
                                let v = shared_notes.read().trim().to_string();
                                if v.is_empty() { None } else { Some(v) }
                            },
                            equipment: None,
                            image_url: None,
                        };
                        let token = session.token.read().clone();
                        spawn(async move {
                            match api_client(token).create_observation(&input).await {
                                Ok(_) => {
                                    object_name.set(String::new());
                                    observed_at.set(String::new());
                                    location.set(String::new());
                                    shared_notes.set(String::new());
                                    private_notes.set(String::new());
                                    error.set(None);
                                    list.restart();
                                }
                                Err(e) => error.set(Some(e.to_string())),
                            }
                        });
                    },
                }
            }
            if let Some(text) = preview.read().as_ref() {
                Card { p { "{text}" } }
            }
            match &*list.read() {
                None => rsx! { Skeleton { height: "100px".to_string() } },
                Some(Err(e)) => rsx! {
                    ErrorSummary { errors: vec![format!("Gagal memuat observasi: {e}")] }
                },
                Some(Ok(items)) if items.is_empty() => rsx! {
                    Card { p { "Belum ada catatan observasi." } }
                },
                Some(Ok(items)) => rsx! {
                    for item in items.iter() {
                        {
                            let id = item.id.clone();
                            let is_shared = item.visibility == "shared";
                            let observed_label = item.observed_at.format("%Y-%m-%d %H:%M").to_string();
                            let location_label = item.location_name.clone().unwrap_or_else(|| "-".to_string());
                            let id_unshare = id.clone();
                            let id_preview = id.clone();
                            let id_share = id.clone();
                            let id_delete = id.clone();
                            rsx! {
                                Card {
                                    key: "{id}",
                                    div { style: "display:flex;gap:8px;align-items:center;flex-wrap:wrap;",
                                        strong { "{item.object_name}" }
                                        Badge {
                                            label: if is_shared { "Dibagikan".to_string() } else { "Privat".to_string() },
                                            tone: if is_shared { BadgeTone::Success } else { BadgeTone::Neutral },
                                        }
                                    }
                                    p { style: "color:var(--text-muted);",
                                        "{observed_label} · {location_label}"
                                    }
                                    if let Some(n) = &item.shared_notes {
                                        p { "{n}" }
                                    }
                                    div { style: "display:flex;gap:8px;flex-wrap:wrap;",
                                        if is_shared {
                                            Button {
                                                label: "Batalkan share",
                                                variant: ButtonVariant::Ghost,
                                                onclick: move |_| {
                                                    let id = id_unshare.clone();
                                                    let token = session.token.read().clone();
                                                    spawn(async move {
                                                        let _ = api_client(token).unshare_observation(&id).await;
                                                        list.restart();
                                                    });
                                                },
                                            }
                                            Button {
                                                label: "Pratinjau publik",
                                                variant: ButtonVariant::Ghost,
                                                onclick: move |_| {
                                                    let id = id_preview.clone();
                                                    spawn(async move {
                                                        match api_client(None).shared_observation(&id).await {
                                                            Ok(p) => preview.set(Some(format!(
                                                                "Publik: {} | lokasi: {} | koordinat: {}",
                                                                p.object_name,
                                                                p.location_name.clone().unwrap_or_else(|| "-".into()),
                                                                match (p.latitude, p.longitude) {
                                                                    (Some(a), Some(b)) => format!("{a}, {b}"),
                                                                    _ => "disembunyikan".to_string(),
                                                                }
                                                            ))),
                                                            Err(e) => preview.set(Some(format!("Gagal: {e}"))),
                                                        }
                                                    });
                                                },
                                            }
                                        } else {
                                            Button {
                                                label: "Bagikan ke feed",
                                                onclick: move |_| {
                                                    let id = id_share.clone();
                                                    let token = session.token.read().clone();
                                                    spawn(async move {
                                                        let _ = api_client(token).share_observation(&id).await;
                                                        list.restart();
                                                    });
                                                },
                                            }
                                        }
                                        Button {
                                            label: "Hapus",
                                            variant: ButtonVariant::Danger,
                                            onclick: move |_| {
                                                let id = id_delete.clone();
                                                let token = session.token.read().clone();
                                                spawn(async move {
                                                    let _ = api_client(token).delete_observation(&id).await;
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
