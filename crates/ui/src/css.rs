//! Stylesheet design system, dibangun dari token (bukan hex tersebar).

use crate::tokens::{color, font, motion, radius, spacing, TOUCH_TARGET_MIN};

pub fn base_css() -> String {
    format!(
        r#"
:root {{
  color-scheme: dark;
  --bg: {BG}; --bg-surface: {SURFACE}; --bg-elevated: {ELEVATED};
  --text: {TEXT}; --text-muted: {TEXT_MUTED}; --text-faint: {TEXT_FAINT};
  --accent: {ACCENT}; --accent-2: {ACCENT_2};
  --success: {SUCCESS}; --danger: {DANGER}; --warning: {WARNING};
  --border: {BORDER};
  --grad-primary: linear-gradient(135deg,#6d28d9,#0ea5e9);
  --grad-text: linear-gradient(120deg,#c4b5fd,{ACCENT},{ACCENT_2});
  --r-sm: {R_SM}; --r-md: {R_MD}; --r-lg: {R_LG};
  --font: {FONT_BODY}; --font-heading: {FONT_HEADING};
  --touch: {TOUCH};
}}
[data-theme="light"] {{
  color-scheme: light;
  --bg: {LBG}; --bg-surface: {LSURFACE}; --bg-elevated: {LELEVATED};
  --text: {LTEXT}; --text-muted: {LTEXT_MUTED};
  --border: {LBORDER};
}}
* {{ box-sizing: border-box; }}
body {{
  background: var(--bg); color: var(--text);
  font-family: var(--font); margin: 0;
}}
h1, h2, h3 {{ font-family: var(--font-heading); }}
a {{ color: var(--accent-2); }}
a:focus-visible, button:focus-visible, input:focus-visible, [tabindex]:focus-visible {{
  outline: 2px solid var(--accent); outline-offset: 2px;
}}
button {{ cursor: pointer; font-family: inherit; }}
button:disabled {{ cursor: not-allowed; opacity: .55; }}

.sh-button {{
  min-height: var(--touch); padding: 0 {LG};
  border: 0; border-radius: var(--r-md);
  font-weight: 700; font-size: 1rem;
  transition: transform {FAST}ms ease, filter {FAST}ms ease, opacity {FAST}ms ease;
}}
.sh-button:hover:not(:disabled) {{ transform: translateY(-1px); filter: brightness(1.15); }}
.sh-button:active:not(:disabled) {{ transform: translateY(0); }}
.sh-button-primary {{ background: var(--grad-primary); color: #fff; }}
.sh-button-ghost {{
  background: transparent; color: var(--text);
  border: 1px solid var(--border);
}}
.sh-button-danger {{ background: #b91c1c; color: #fff; }}

.sh-icon-button {{
  min-width: var(--touch); min-height: var(--touch);
  display: inline-flex; align-items: center; justify-content: center;
  background: transparent; color: var(--text);
  border: 1px solid var(--border); border-radius: var(--r-md);
  transition: background-color {FAST}ms ease;
}}
.sh-icon-button:hover:not(:disabled) {{ background: var(--bg-elevated); }}

.sh-field {{ display: block; margin-bottom: {MD}; }}
.sh-field-label {{
  display: block; font-weight: 600; margin-bottom: {SM}; color: var(--text);
}}
.sh-input {{
  width: 100%; min-height: var(--touch);
  background: var(--bg-surface); color: var(--text);
  border: 1px solid var(--border); border-radius: var(--r-md);
  padding: 0 {MD}; font-size: 1rem;
}}
.sh-input[aria-invalid="true"] {{ border-color: var(--danger); }}
.sh-field-error {{ color: var(--danger); font-size: .875rem; margin-top: {XS}; }}
.sh-error-summary {{
  border: 1px solid var(--danger); border-radius: var(--r-md);
  padding: {MD}; margin-bottom: {LG}; background: var(--bg-surface);
}}

.sh-card {{
  background: var(--bg-surface); color: var(--text);
  border: 1px solid var(--border); border-radius: var(--r-lg);
  padding: {LG};
}}
.sh-avatar-fallback {{
  display: inline-flex; align-items: center; justify-content: center;
  border-radius: 30%; color: #fff; font-weight: 800; flex: none;
  font-family: var(--font-heading);
}}
.sh-badge {{
  display: inline-flex; align-items: center; min-height: 24px;
  padding: 0 {SM}; border-radius: var(--r-sm);
  font-size: .8rem; font-weight: 700; border: 1px solid var(--border);
}}
.sh-badge-accent {{ background: var(--accent); color: #0b1020; border-color: transparent; }}
.sh-badge-success {{ background: var(--success); color: #052e22; border-color: transparent; }}
.sh-badge-danger {{ background: var(--danger); color: #2b0606; border-color: transparent; }}
.sh-badge-warning {{ background: var(--warning); color: #332200; border-color: transparent; }}

.sh-skeleton {{
  border-radius: var(--r-md);
  background: linear-gradient(100deg, var(--bg-elevated) 40%, var(--bg-surface) 50%, var(--bg-elevated) 60%);
  background-size: 200% 100%;
  animation: sh-shimmer {SLOW}ms ease-in-out infinite alternate;
}}
@keyframes sh-shimmer {{ from {{ background-position: 120% 0; }} to {{ background-position: -20% 0; }} }}

.sh-tabbar {{ display: flex; gap: {SM}; flex-wrap: wrap; }}
.sh-tab {{
  min-height: var(--touch); padding: 0 {MD};
  background: transparent; color: var(--text-muted);
  border: 1px solid var(--border); border-radius: var(--r-md); font-weight: 600;
}}
.sh-tab[aria-selected="true"] {{ color: var(--text); background: var(--bg-elevated); border-color: var(--accent); }}

.sh-nav {{
  display: flex; gap: {LG}; align-items: center; flex-wrap: wrap;
  padding: {MD} {LG}; margin-bottom: {LG};
  border-bottom: 1px solid var(--border);
}}
.sh-post-image {{ max-width: 100%; border-radius: var(--r-lg); display: block; }}

@media (prefers-reduced-motion: reduce) {{
  *, *::before, *::after {{
    animation-duration: 0.01ms !important;
    animation-iteration-count: 1 !important;
    transition-duration: 0.01ms !important;
    scroll-behavior: auto !important;
  }}
}}
"#,
        BG = color::BG,
        SURFACE = color::SURFACE,
        ELEVATED = color::ELEVATED,
        TEXT = color::TEXT,
        TEXT_MUTED = color::TEXT_MUTED,
        TEXT_FAINT = color::TEXT_FAINT,
        ACCENT = color::ACCENT,
        ACCENT_2 = color::ACCENT_2,
        SUCCESS = color::SUCCESS,
        DANGER = color::DANGER,
        WARNING = color::WARNING,
        BORDER = color::BORDER,
        LBG = color::LIGHT_BG,
        LSURFACE = color::LIGHT_SURFACE,
        LELEVATED = color::LIGHT_ELEVATED,
        LTEXT = color::LIGHT_TEXT,
        LTEXT_MUTED = color::LIGHT_TEXT_MUTED,
        LBORDER = color::LIGHT_BORDER,
        R_SM = radius::SM,
        R_MD = radius::MD,
        R_LG = radius::LG,
        FONT_BODY = font::BODY,
        FONT_HEADING = font::HEADING,
        TOUCH = TOUCH_TARGET_MIN,
        XS = spacing::XS,
        SM = spacing::SM,
        MD = spacing::MD,
        LG = spacing::LG,
        FAST = motion::FAST_MS,
        SLOW = motion::SLOW_MS,
    )
}
