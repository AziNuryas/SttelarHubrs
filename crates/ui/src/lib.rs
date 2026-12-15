//! StellarHub 2.0 design system (Dioxus).
//!
//! Phase 3 batch 1: token (warna gelap/terang, font, spacing, radius, motion),
//! stylesheet dari token, dan komponen: Button, IconButton, Input,
//! ErrorSummary, Card, Avatar, Badge, Skeleton, TabBar, FeedPostCard.
//! Dibangun dengan panduan skill ui-ux-pro-max (dark-mode-oled + UX forms);
//! palet generik dataset ditolak, identitas deep-space master plan yang dipakai.
//! Lihat `docs/design/design-system.md`.

pub mod components;
pub mod css;
pub mod tokens;

pub use components::{
    Avatar, Badge, BadgeTone, Button, ButtonVariant, Card, ErrorSummary, FeedPostCard, IconButton,
    Input, Skeleton, TabBar,
};
pub use css::base_css;
