//! Komponen design system (Phase 3 batch 1).
//! Aturan dari skill ui-ux-pro-max yang diterapkan di sini:
//! target sentuh >= 44px, `focus-visible` terlihat, error form memakai
//! `role=alert`/`aria-describedby` (bukan warna saja), `autocomplete`
//! untuk field auth, ikon bermakna wajib nama aksesibel, tanpa emoji ikon.

use dioxus::prelude::*;

use crate::tokens::{initials, palette_for_name};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Ghost,
    Danger,
}

impl ButtonVariant {
    fn class(self) -> &'static str {
        match self {
            ButtonVariant::Primary => "sh-button sh-button-primary",
            ButtonVariant::Ghost => "sh-button sh-button-ghost",
            ButtonVariant::Danger => "sh-button sh-button-danger",
        }
    }
}

#[component]
pub fn Button(
    label: String,
    #[props(default)] variant: ButtonVariant,
    #[props(default)] disabled: bool,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
) -> Element {
    rsx! {
        button {
            class: variant.class(),
            disabled,
            onclick: move |evt| {
                if let Some(handler) = &onclick {
                    handler.call(evt);
                }
            },
            "{label}"
        }
    }
}

/// Tombol ikon: `aria_label` wajib (nama aksesibel), isi = glyph/SVG pemanggil.
#[component]
pub fn IconButton(
    aria_label: String,
    #[props(default)] disabled: bool,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    rsx! {
        button {
            class: "sh-icon-button",
            "aria-label": aria_label,
            disabled,
            onclick: move |evt| {
                if let Some(handler) = &onclick {
                    handler.call(evt);
                }
            },
            {children}
        }
    }
}

/// Field form: label terhubung `for/id`, error inline dengan
/// `aria-describedby` (panduan skill "Error Placement").
#[component]
pub fn Input(
    id: String,
    label: String,
    value: String,
    #[props(default)] input_type: String,
    #[props(default)] autocomplete: String,
    #[props(default)] error: Option<String>,
    #[props(default)] oninput: Option<EventHandler<FormEvent>>,
) -> Element {
    let error_id = format!("{id}-error");
    let has_error = error.is_some();
    rsx! {
        div { class: "sh-field",
            label {
                class: "sh-field-label",
                r#for: "{id}",
                "{label}"
            }
            input {
                id: "{id}",
                class: "sh-input",
                r#type: if input_type.is_empty() { "text" } else { "{input_type}" },
                autocomplete: "{autocomplete}",
                value: "{value}",
                "aria-invalid": if has_error { "true" } else { "false" },
                "aria-describedby": if has_error { "{error_id}" } else { "" },
                oninput: move |evt| {
                    if let Some(handler) = &oninput {
                        handler.call(evt);
                    }
                },
            }
            if let Some(err) = error {
                p { class: "sh-field-error", id: "{error_id}", role: "alert", "{err}" }
            }
        }
    }
}

/// Ringkasan error yang bisa difokus ("Focusable Error Summary", skill ux).
#[component]
pub fn ErrorSummary(errors: Vec<String>) -> Element {
    if errors.is_empty() {
        return rsx! {};
    }
    rsx! {
        div {
            class: "sh-error-summary",
            role: "alert",
            tabindex: "-1",
            h2 { id: "error-summary-title", "Ada masalah" }
            ul {
                for err in errors {
                    li { key: "{err}", "{err}" }
                }
            }
        }
    }
}

#[component]
pub fn Card(children: Element) -> Element {
    rsx! {
        div { class: "sh-card", {children} }
    }
}

/// Avatar: gambar bila ada, fallback inisial gradien deterministik bila tidak.
#[component]
pub fn Avatar(
    name: String,
    #[props(default)] url: Option<String>,
    #[props(default)] size: u32,
) -> Element {
    let px = if size == 0 { 40 } else { size };
    let radius = px / 3;
    if let Some(u) = url.filter(|s| !s.is_empty()) {
        return rsx! {
            img {
                src: "{u}",
                alt: "{name}",
                width: "{px}",
                height: "{px}",
                style: "border-radius:{radius}px;object-fit:cover;",
            }
        };
    }
    let (from, to) = palette_for_name(&name);
    let font_size = px / 2;
    rsx! {
        div {
            class: "sh-avatar-fallback",
            "aria-label": "{name}",
            role: "img",
            style: "width:{px}px;height:{px}px;font-size:{font_size}px;background:linear-gradient(135deg,{from},{to});",
            "{initials(&name)}"
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BadgeTone {
    #[default]
    Neutral,
    Accent,
    Success,
    Danger,
    Warning,
}

#[component]
pub fn Badge(label: String, #[props(default)] tone: BadgeTone) -> Element {
    let class = match tone {
        BadgeTone::Neutral => "sh-badge",
        BadgeTone::Accent => "sh-badge sh-badge-accent",
        BadgeTone::Success => "sh-badge sh-badge-success",
        BadgeTone::Danger => "sh-badge sh-badge-danger",
        BadgeTone::Warning => "sh-badge sh-badge-warning",
    };
    rsx! {
        span { class: "{class}", "{label}" }
    }
}

/// Placeholder loading (wajib ada di samping state error/empty).
#[component]
pub fn Skeleton(#[props(default)] width: String, #[props(default)] height: String) -> Element {
    let w = if width.is_empty() {
        "100%".to_string()
    } else {
        width
    };
    let h = if height.is_empty() {
        "16px".to_string()
    } else {
        height
    };
    rsx! {
        div {
            class: "sh-skeleton",
            "aria-hidden": "true",
            style: "width:{w};height:{h};",
        }
    }
}

/// Tab bar presentational; state aktif milik pemanggil.
#[component]
pub fn TabBar(
    labels: Vec<String>,
    active: usize,
    #[props(default)] on_select: Option<EventHandler<usize>>,
) -> Element {
    rsx! {
        div { class: "sh-tabbar", role: "tablist",
            for (i, label) in labels.into_iter().enumerate() {
                button {
                    key: "{i}",
                    class: "sh-tab",
                    role: "tab",
                    "aria-selected": if i == active { "true" } else { "false" },
                    onclick: move |_| {
                        if let Some(handler) = &on_select {
                            handler.call(i);
                        }
                    },
                    "{label}"
                }
            }
        }
    }
}

/// Kartu post presentational (Phase 3). Interaksi sosial penuh Phase 5;
/// komponen ini hanya menerima props + callback, tanpa akses data.
#[component]
pub fn FeedPostCard(
    author: String,
    time_label: String,
    content: String,
    #[props(default)] image_url: Option<String>,
    #[props(default)] liked: bool,
    #[props(default)] like_count: u32,
    #[props(default)] on_like: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    rsx! {
        Card {
            div { style: "display:flex;gap:12px;align-items:center;margin-bottom:12px;",
                Avatar { name: "{author}" }
                div {
                    strong { "{author}" }
                    div { style: "color:var(--text-muted);font-size:.85rem;", "{time_label}" }
                }
            }
            p { "{content}" }
            if let Some(u) = image_url.filter(|s| !s.is_empty()) {
                img { class: "sh-post-image", src: "{u}", alt: "Gambar postingan {author}" }
            }
            {children}
            div { style: "margin-top:12px;",
                button {
                    class: "sh-button sh-button-ghost",
                    "aria-pressed": if liked { "true" } else { "false" },
                    onclick: move |evt| {
                        if let Some(handler) = &on_like {
                            handler.call(evt);
                        }
                    },
                    if liked { "Disukai ({like_count})" } else { "Sukai ({like_count})" }
                }
            }
        }
    }
}
