//! Halaman feed: daftar post + compose + like (Phase 6 client).
//! Token dibaca dari Session context saat halaman dimuat; alur demo:
//! halaman Masuk (token) -> navigasi ke Feed.

use dioxus::prelude::*;

use stellarhub_ui::{Button, Card, ErrorSummary, FeedPostCard, Input, Skeleton};

use crate::{api_client, Session};

#[component]
pub fn FeedPage() -> Element {
    let session = use_context::<Session>();
    let token = session.token.read().clone();
    let mut feed = use_resource(move || {
        let token = token.clone();
        async move { api_client(token).feed(20, 0).await }
    });
    let mut draft = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);

    rsx! {
        main { style: "display:grid;gap:16px;",
            h1 { "Feed" }
            Card {
                Input {
                    id: "compose",
                    label: "Tulis postingan",
                    value: "{draft}",
                    oninput: move |evt: FormEvent| draft.set(evt.value()),
                }
                Button {
                    label: "Kirim postingan",
                    onclick: move |_| {
                        let text = draft.read().trim().to_string();
                        if text.is_empty() {
                            return;
                        }
                        let token = session.token.read().clone();
                        spawn(async move {
                            match api_client(token).create_post(&text).await {
                                Ok(_) => {
                                    draft.set(String::new());
                                    error.set(None);
                                    feed.restart();
                                }
                                Err(e) => error.set(Some(e.to_string())),
                            }
                        });
                    },
                }
                if let Some(msg) = error.read().as_ref() {
                    ErrorSummary { errors: vec![msg.clone()] }
                }
            }
            match &*feed.read() {
                None => rsx! {
                    Skeleton { height: "120px".to_string() }
                    Skeleton { height: "120px".to_string() }
                },
                Some(Err(e)) => rsx! {
                    ErrorSummary { errors: vec![format!("Gagal memuat feed: {e}")] }
                    p { "Sudah menyimpan token di halaman Masuk? Server jalan di port 8080?" }
                },
                Some(Ok(posts)) if posts.is_empty() => rsx! {
                    Card { p { "Belum ada postingan. Jadilah yang pertama." } }
                },
                Some(Ok(posts)) => rsx! {
                    for post in posts.iter() {
                        {
                            let post_id = post.post.id.clone();
                            let post_key = post_id.clone();
                            let token2 = session.token.read().clone();
                            let mut feed2 = feed;
                            let liked = post.liked_by_me;
                            let like_count = post.like_count;
                            let time_label = post.post.created_at.format("%Y-%m-%d %H:%M").to_string();
                            let author = post.author_username.clone().unwrap_or_else(|| "Pengguna".to_string());
                            rsx! {
                                FeedPostCard {
                                    key: "{post_key}",
                                    author: "{author}",
                                    time_label: "{time_label}",
                                    content: "{post.post.content.clone().unwrap_or_default()}",
                                    image_url: post.post.image_url.clone(),
                                    liked,
                                    like_count: like_count as u32,
                                    on_like: move |_| {
                                        let post_id = post_id.clone();
                                        let token = token2.clone();
                                        spawn(async move {
                                            let _ = api_client(token).toggle_like(&post_id).await;
                                            feed2.restart();
                                        });
                                    },
                                    span { style: "color:var(--text-muted);", "{post.comment_count} komentar" }
                                }
                            }
                        }
                    }
                },
            }
        }
    }
}
