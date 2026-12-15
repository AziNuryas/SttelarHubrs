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

.sh-post-image {{ max-width: 100%; border-radius: var(--r-lg); display: block; }}

/* Navbar melayang di tengah: pill kaca fixed (gaya .ln-pill proyek lama).
   Live layer: glass blur + tint gradien + shine + rim (skill glassmorphism). */
.sh-topnav-wrap {{
  position: fixed; top: 0; left: 0; right: 0; z-index: 1000;
  display: flex; flex-direction: column; align-items: center;
  padding: 14px 16px 0; pointer-events: none;
  animation: sh-nav-drop .6s cubic-bezier(.16,1,.3,1) both;
}}
@keyframes sh-nav-drop {{ from {{ opacity: 0; transform: translateY(-18px); }} to {{ opacity: 1; transform: translateY(0); }} }}
.sh-topnav-pill {{
  position: relative; pointer-events: auto;
  border-radius: 22px; width: 100%; max-width: 1060px;
  box-shadow: 0 0 0 1px rgba(255,255,255,.07), 0 8px 32px rgba(0,0,0,.5), inset 0 1px 0 rgba(255,255,255,.07);
}}
.sh-topnav-glass {{
  position: absolute; inset: 0; border-radius: inherit; z-index: 0;
  backdrop-filter: blur(28px) saturate(220%) brightness(.55) contrast(1.1);
  -webkit-backdrop-filter: blur(28px) saturate(220%) brightness(.55) contrast(1.1);
}}
.sh-topnav-tint {{
  position: absolute; inset: 0; z-index: 1; border-radius: inherit;
  background: linear-gradient(135deg, rgba(20,24,58,.86) 0%, rgba(7,9,26,.92) 48%, rgba(12,16,42,.88) 100%);
}}
[data-theme="light"] .sh-topnav-tint {{ background: linear-gradient(135deg, rgba(255,255,255,.92), rgba(238,242,255,.95)); }}
.sh-topnav-shine {{
  position: absolute; inset: 0; z-index: 2; border-radius: inherit; pointer-events: none;
  background: linear-gradient(180deg, rgba(255,255,255,.13) 0%, rgba(255,255,255,.03) 18%, transparent 42%);
}}
.sh-topnav-rim {{
  position: absolute; inset: 0; z-index: 3; border-radius: inherit; pointer-events: none;
  border: 1px solid rgba(255,255,255,.1);
}}
[data-theme="light"] .sh-topnav-rim {{ border-color: rgba(15,23,42,.1); }}
.sh-topnav-bar {{
  position: relative; z-index: 4;
  display: flex; align-items: center; gap: 6px;
  padding: 9px 12px; min-height: 58px;
}}
.sh-topnav-logo {{ display: flex; align-items: center; gap: 10px; text-decoration: none; flex-shrink: 0; margin-right: 6px; }}
.sh-topnav-logo-box {{
  width: 36px; height: 36px; border-radius: 11px; flex-shrink: 0;
  display: flex; align-items: center; justify-content: center;
  background: linear-gradient(135deg,#6366f1,#0ea5e9);
  box-shadow: 0 0 20px rgba(99,102,241,.4), inset 0 1px 0 rgba(255,255,255,.22);
  color: #fff; font-family: var(--font-heading); font-weight: 700; font-size: 17px;
  transition: transform .3s cubic-bezier(.175,.885,.32,1.4);
}}
.sh-topnav-logo:hover .sh-topnav-logo-box {{ transform: scale(1.08) rotate(-4deg); }}
.sh-topnav-logo-text {{ display: flex; flex-direction: column; line-height: 1; }}
.sh-topnav-logo-name {{ font-weight: 700; font-size: 1rem; letter-spacing: -.02em; color: var(--text); }}
.sh-topnav-logo-sub {{ font-size: 8.5px; color: var(--text-muted); text-transform: uppercase; letter-spacing: .18em; margin-top: 3px; font-weight: 600; }}
.sh-topnav-divider {{ width: 1px; height: 22px; flex-shrink: 0; margin: 0 6px; background: linear-gradient(to bottom, transparent, rgba(255,255,255,.16), transparent); }}
.sh-topnav-links {{ display: none; align-items: center; gap: 2px; flex: 1; justify-content: center; }}
@media (min-width: 900px) {{ .sh-topnav-links {{ display: flex; }} }}
.sh-topnav-link {{
  position: relative; display: flex; align-items: center;
  padding: 7px 11px; border-radius: 12px;
  font-size: 13px; font-weight: 600; color: rgba(186,194,232,.78);
  text-decoration: none; white-space: nowrap;
  transition: color {FAST}ms ease, background {FAST}ms ease;
}}
.sh-topnav-link:hover {{ color: #fff; background: rgba(255,255,255,.07); }}
[data-theme="light"] .sh-topnav-link {{ color: #475569; }}
[data-theme="light"] .sh-topnav-link:hover {{ color: #0f172a; background: rgba(15,23,42,.05); }}
.sh-topnav-link.is-active {{
  color: #fff; background: rgba(99,102,241,.16);
  box-shadow: inset 0 0 0 1px rgba(129,140,248,.38);
}}
[data-theme="light"] .sh-topnav-link.is-active {{ color: #3730a3; background: rgba(99,102,241,.1); }}
.sh-topnav-actions {{ display: flex; align-items: center; gap: 8px; margin-left: auto; flex-shrink: 0; }}
.sh-topnav-cta {{
  display: inline-flex; align-items: center; padding: 9px 18px; border-radius: 12px;
  background: #fff; color: #07090f !important; font-size: 13px; font-weight: 700;
  text-decoration: none; white-space: nowrap;
  transition: transform {FAST}ms ease, box-shadow {FAST}ms ease;
}}
.sh-topnav-cta:hover {{ transform: translateY(-1px); box-shadow: 0 6px 18px rgba(255,255,255,.18); }}
.sh-topnav-ham {{
  display: none; flex-direction: column; justify-content: center; align-items: center; gap: 5px;
  width: 38px; height: 38px; border-radius: 11px; flex-shrink: 0;
  border: 1px solid rgba(255,255,255,.12); background: rgba(255,255,255,.05); cursor: pointer;
}}
@media (max-width: 899px) {{
  .sh-topnav-ham {{ display: flex; }}
  .sh-topnav-actions {{ margin-left: 0; }}
}}
.sh-topnav-ham span {{ display: block; width: 18px; height: 1.5px; border-radius: 2px; background: var(--text); transition: transform .3s cubic-bezier(.16,1,.3,1), opacity .3s; }}
.sh-topnav-ham.is-open span:nth-child(1) {{ transform: translateY(6.5px) rotate(45deg); }}
.sh-topnav-ham.is-open span:nth-child(2) {{ opacity: 0; transform: scaleX(0); }}
.sh-topnav-ham.is-open span:nth-child(3) {{ transform: translateY(-6.5px) rotate(-45deg); }}
@media (max-width: 560px) {{ .sh-topnav-logo-text {{ display: none; }} }}
.sh-topnav-drawer {{
  position: relative; pointer-events: auto; width: 100%; max-width: 1060px;
  margin-top: 8px; border-radius: 20px; overflow: hidden;
  background: linear-gradient(135deg, rgba(16,19,44,.97), rgba(6,8,24,.98));
  border: 1px solid rgba(255,255,255,.1);
  box-shadow: 0 16px 48px rgba(0,0,0,.6);
  padding: 8px; display: flex; flex-direction: column; gap: 2px;
}}
[data-theme="light"] .sh-topnav-drawer {{ background: rgba(255,255,255,.97); }}
.sh-topnav-drawer-link {{
  display: flex; align-items: center; padding: 11px 14px; border-radius: 12px;
  font-size: 14px; font-weight: 600; color: rgba(186,194,232,.85); text-decoration: none;
}}
.sh-topnav-drawer-link:hover, .sh-topnav-drawer-link.is-active {{ background: rgba(255,255,255,.07); color: #fff; }}
[data-theme="light"] .sh-topnav-drawer-link {{ color: #334155; }}
[data-theme="light"] .sh-topnav-drawer-link:hover {{ color: #0f172a; background: rgba(15,23,42,.05); }}

/* Layout halaman: konten di tengah; padding-top = tinggi nav fixed (aturan skill). */
#main {{ padding: 96px 16px 56px; }}
#main > main, #main > section {{
  width: 100%; max-width: 1100px; margin-inline: auto;
}}
h1 {{ font-size: 2rem; line-height: 1.15; margin: .4em 0 .5em; }}
p {{ line-height: 1.65; }}

.sh-hero {{ text-align: center; padding: 28px 20px 40px; }}
.sh-hero-title {{
  font-size: clamp(2rem, 5vw, 3.4rem); font-family: var(--font-heading);
  background: var(--grad-text); -webkit-background-clip: text; background-clip: text;
  color: transparent; margin: 0 0 16px; line-height: 1.12;
}}
.sh-hero-sub {{ color: var(--text-muted); font-size: 1.12rem; max-width: 640px; margin: 0 auto 28px; }}
.sh-hero-cta {{ display: flex; gap: 12px; justify-content: center; flex-wrap: wrap; }}
.sh-link-btn {{ display: inline-flex; align-items: center; text-decoration: none; }}
.sh-feature-grid {{
  display: grid; grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
  gap: 16px; margin-top: 40px;
}}
.sh-feature-grid h3 {{ margin-top: 0; }}
@media (max-width: 640px) {{
  .sh-hero {{ padding: 36px 8px 28px; }}
}}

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
