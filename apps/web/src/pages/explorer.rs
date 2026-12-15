//! NASA Explorer (EPIC/EONET), pencarian global, dan detail post (Phase 7).

use dioxus::prelude::*;

use stellarhub_ui::{
    Button, ButtonVariant, Card, ErrorSummary, FeedPostCard, Input, Skeleton, TabBar,
};

use crate::{api_client, Session};

pub(crate) fn favorite_ids(
    favorites: &Resource<
        Result<Vec<stellarhub_api_client::NasaLike>, stellarhub_api_client::ApiError>,
    >,
) -> Vec<String> {
    match &*favorites.read() {
        Some(Ok(items)) => items.iter().map(|i| i.nasa_id.clone()).collect(),
        _ => Vec::new(),
    }
}

// ── EPIC ───────────────────────────────────────────────────────────────────

#[component]
pub fn EpicPage() -> Element {
    let session = use_context::<Session>();
    let mut date = use_signal(String::new);
    let mut queried = use_signal(|| None::<String>);
    let epic = use_resource(move || async move {
        match &*queried.read() {
            None => std::future::pending().await,
            Some(d) => {
                let d = if d.is_empty() { None } else { Some(d.as_str()) };
                api_client(None).epic(d).await
            }
        }
    });
    let token = session.token.read().clone();
    let mut favorites = use_resource(move || {
        let token = token.clone();
        async move { api_client(token).favorites().await }
    });
    let fav_ids = favorite_ids(&favorites);

    rsx! {
        main { style: "display:grid;gap:16px;",
            h1 { "NASA EPIC Explorer" }
            p { style: "color:var(--text-muted);", "Foto Bumi dari satelit DSCOVR (kamera EPIC) per tanggal." }
            Card {
                Input {
                    id: "epic-date", label: "Tanggal (kosongkan = terbaru)",
                    value: "{date}", input_type: "date",
                    oninput: move |evt: FormEvent| date.set(evt.value()),
                }
                Button {
                    label: "Muat EPIC",
                    onclick: move |_| queried.set(Some(date.read().trim().to_string())),
                }
            }
            match &*epic.read() {
                None => rsx! { p { "Pilih tanggal lalu tekan Muat EPIC." } },
                Some(Err(e)) => rsx! {
                    ErrorSummary { errors: vec![format!("Gagal memuat EPIC: {e}")] }
                },
                Some(Ok(data)) => rsx! {
                    if data.images.is_empty() {
                        Card { p { "Tidak ada gambar untuk tanggal itu." } }
                    }
                    div { style: "display:grid;grid-template-columns:repeat(auto-fill,minmax(240px,1fr));gap:16px;",
                        for image in data.images.iter() {
                            {
                                let nasa_id = format!("epic:{}", image.image);
                                let nasa_key = nasa_id.clone();
                                let is_fav = fav_ids.contains(&nasa_id);
                                let caption = image.caption.clone();
                                let image_url = image.image_url.clone();
                                let date_label = image.date.chars().take(16).collect::<String>();
                                rsx! {
                                    Card {
                                        key: "{nasa_key}",
                                        if let Some(u) = &image.image_url {
                                            img { class: "sh-post-image", src: "{u}", alt: "{caption}" }
                                        }
                                        p { "{caption}" }
                                        p { style: "color:var(--text-muted);", "{date_label}" }
                                        Button {
                                            label: if is_fav { "Favorit" } else { "Favoritkan" },
                                            variant: if is_fav { ButtonVariant::Primary } else { ButtonVariant::Ghost },
                                            onclick: move |_| {
                                                let nasa_id = nasa_id.clone();
                                                let caption = caption.clone();
                                                let image_url = image_url.clone();
                                                let token = session.token.read().clone();
                                                spawn(async move {
                                                    let _ = api_client(token)
                                                        .toggle_favorite(&nasa_id, Some(&caption), image_url.as_deref())
                                                        .await;
                                                    favorites.restart();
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

// ── EONET ──────────────────────────────────────────────────────────────────

#[component]
pub fn EonetPage() -> Element {
    let session = use_context::<Session>();
    let mut status_idx = use_signal(|| 0usize);
    let events = use_resource(move || async move {
        let status = ["open", "closed", "all"][*status_idx.read()];
        api_client(None).eonet(status, 20).await
    });
    let token = session.token.read().clone();
    let mut favorites = use_resource(move || {
        let token = token.clone();
        async move { api_client(token).favorites().await }
    });
    let fav_ids = favorite_ids(&favorites);

    rsx! {
        main { style: "display:grid;gap:16px;",
            h1 { "NASA EONET Explorer" }
            p { style: "color:var(--text-muted);", "Peristiwa bumi alam (badai, gunung api, kebakaran, dll) dari NASA." }
            TabBar {
                labels: vec!["open".to_string(), "closed".to_string(), "all".to_string()],
                active: *status_idx.read(),
                on_select: move |i: usize| status_idx.set(i),
            }
            match &*events.read() {
                None => rsx! { Skeleton { height: "120px".to_string() } },
                Some(Err(e)) => rsx! {
                    ErrorSummary { errors: vec![format!("Gagal memuat EONET: {e}")] }
                },
                Some(Ok(value)) => rsx! {
                    {
                        let arr = value["events"].as_array().cloned().unwrap_or_default();
                        if arr.is_empty() {
                            rsx! { Card { p { "Tidak ada peristiwa." } } }
                        } else {
                            rsx! {
                                for event in arr.iter() {
                                    {
                                        let eid = event["id"].as_str().unwrap_or_default().to_string();
                                        let title = event["title"].as_str().unwrap_or_default().to_string();
                                        let category = event["categories"][0]["title"]
                                            .as_str()
                                            .unwrap_or_default()
                                            .to_string();
                                        let date_label = event["geometry"][0]["date"]
                                            .as_str()
                                            .unwrap_or_default()
                                            .chars()
                                            .take(10)
                                            .collect::<String>();
                                        let nasa_id = format!("eonet:{eid}");
                                        let nasa_key = nasa_id.clone();
                                        let is_fav = fav_ids.contains(&nasa_id);
                                        rsx! {
                                            Card {
                                                key: "{nasa_key}",
                                                strong { "{title}" }
                                                p { style: "color:var(--text-muted);", "{category} · {date_label}" }
                                                Button {
                                                    label: if is_fav { "Favorit" } else { "Favoritkan" },
                                                    variant: if is_fav { ButtonVariant::Primary } else { ButtonVariant::Ghost },
                                                    onclick: move |_| {
                                                        let nasa_id = nasa_id.clone();
                                                        let title = title.clone();
                                                        let token = session.token.read().clone();
                                                        spawn(async move {
                                                            let _ = api_client(token)
                                                                .toggle_favorite(&nasa_id, Some(&title), None)
                                                                .await;
                                                            favorites.restart();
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
                },
            }
        }
    }
}

// ── Search ─────────────────────────────────────────────────────────────────

#[component]
pub fn SearchPage() -> Element {
    let session = use_context::<Session>();
    let mut q = use_signal(String::new);
    let mut queried = use_signal(|| None::<String>);
    let results = use_resource(move || async move {
        match &*queried.read() {
            None => std::future::pending().await,
            Some(text) => {
                let text = text.clone();
                let token = session.token.read().clone();
                api_client(token).search(&text).await
            }
        }
    });

    rsx! {
        main { style: "display:grid;gap:16px;",
            h1 { "Pencarian" }
            Card {
                Input {
                    id: "search-q", label: "Kata kunci",
                    value: "{q}",
                    oninput: move |evt: FormEvent| q.set(evt.value()),
                }
                Button {
                    label: "Cari",
                    onclick: move |_| queried.set(Some(q.read().trim().to_string())),
                }
            }
            match &*results.read() {
                None => rsx! { p { "Ketik kata kunci lalu tekan Cari." } },
                Some(Err(e)) => rsx! {
                    ErrorSummary { errors: vec![format!("Pencarian gagal: {e}")] }
                },
                Some(Ok(data)) => rsx! {
                    if data.posts.is_empty() && data.profiles.is_empty()
                        && data.observations.is_empty() && data.sky_events.is_empty()
                    {
                        Card { p { "Tidak ada hasil." } }
                    }
                    for post in data.posts.iter() {
                        {
                            let snippet: String = post.content.clone().unwrap_or_default().chars().take(140).collect();
                            rsx! {
                                Card {
                                    key: "post-{post.id}",
                                    strong { "{post.title.clone().unwrap_or_default()}" }
                                    p { "{snippet}" }
                                }
                            }
                        }
                    }
                    for profile in data.profiles.iter() {
                        Card {
                            key: "profile-{profile.id}",
                            strong { "{profile.full_name.clone().unwrap_or_default()}" }
                            p { style: "color:var(--text-muted);", "@{profile.username.clone().unwrap_or_default()}" }
                        }
                    }
                    for obs in data.observations.iter() {
                        Card {
                            key: "obs-{obs.id}",
                            strong { "{obs.object_name}" }
                            p { "{obs.shared_notes.clone().unwrap_or_default()}" }
                        }
                    }
                    for event in data.sky_events.iter() {
                        {
                            let date_label = event.date.format("%Y-%m-%d").to_string();
                            rsx! {
                                Card {
                                    key: "sky-{event.id}",
                                    strong { "{event.title}" }
                                    p { style: "color:var(--text-muted);", "{date_label}" }
                                }
                            }
                        }
                    }
                },
            }
        }
    }
}

// ── Detail post ────────────────────────────────────────────────────────────

#[component]
pub fn PostPage(id: String) -> Element {
    let session = use_context::<Session>();
    let post_id = id.clone();
    let mut post = use_resource(move || {
        let post_id = post_id.clone();
        async move { api_client(None).get_post(&post_id).await }
    });
    let comments_id = id.clone();
    let mut comments = use_resource(move || {
        let comments_id = comments_id.clone();
        let token = session.token.read().clone();
        async move { api_client(token).list_comments(&comments_id).await }
    });
    let mut draft = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);

    rsx! {
        main { style: "display:grid;gap:16px;",
            match &*post.read() {
                None => rsx! { Skeleton { height: "140px".to_string() } },
                Some(Err(e)) => rsx! {
                    ErrorSummary { errors: vec![format!("Gagal memuat post: {e}")] }
                },
                Some(Ok(item)) => rsx! {
                    {
                        let author = item.author_username.clone().unwrap_or_else(|| "Pengguna".to_string());
                        let time_label = item.post.created_at.format("%Y-%m-%d %H:%M").to_string();
                        let like_id = item.post.id.clone();
                        rsx! {
                            FeedPostCard {
                                author: "{author}",
                                time_label: "{time_label}",
                                content: "{item.post.content.clone().unwrap_or_default()}",
                                image_url: item.post.image_url.clone(),
                                liked: item.liked_by_me,
                                like_count: item.like_count as u32,
                                on_like: move |_| {
                                    let like_id = like_id.clone();
                                    let token = session.token.read().clone();
                                    spawn(async move {
                                        let _ = api_client(token).toggle_like(&like_id).await;
                                        post.restart();
                                    });
                                },
                                span { "Komentar di bawah" }
                            }
                        }
                    }
                },
            }
            Card {
                h2 { "Komentar" }
                Input {
                    id: "comment-draft", label: "Tulis komentar",
                    value: "{draft}",
                    oninput: move |evt: FormEvent| draft.set(evt.value()),
                }
                if let Some(msg) = error.read().as_ref() {
                    ErrorSummary { errors: vec![msg.clone()] }
                }
                Button {
                    label: "Kirim komentar",
                    onclick: move |_| {
                        let text = draft.read().trim().to_string();
                        if text.is_empty() {
                            return;
                        }
                        let token = session.token.read().clone();
                        let target = id.clone();
                        spawn(async move {
                            match api_client(token).create_comment(&target, &text).await {
                                Ok(_) => {
                                    draft.set(String::new());
                                    error.set(None);
                                    comments.restart();
                                }
                                Err(e) => error.set(Some(e.to_string())),
                            }
                        });
                    },
                }
                match &*comments.read() {
                    None => rsx! { Skeleton { height: "60px".to_string() } },
                    Some(Err(e)) => rsx! { p { "Gagal memuat komentar: {e}" } },
                    Some(Ok(items)) if items.is_empty() => rsx! { p { "Belum ada komentar." } },
                    Some(Ok(items)) => rsx! {
                        for comment in items.iter() {
                            {
                                let created = comment.created_at.format("%Y-%m-%d %H:%M").to_string();
                                rsx! {
                                    div { key: "{comment.id}", style: "border-top:1px solid var(--border);padding:8px 0;",
                                        p { "{comment.content}" }
                                        p { style: "color:var(--text-muted);font-size:.85rem;", "{created}" }
                                    }
                                }
                            }
                        }
                    },
                }
            }
        }
    }
}
