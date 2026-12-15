# Phase 0 Audit Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [x]`) syntax for tracking. Mode dipilih pemilik: native inline di sesi ini.

**Goal:** Hasilkan inventaris lengkap proyek lama StellarHUB sebagai fondasi rewrite Rust (Dioxus+Axum+Supabase Postgres), tanpa implementasi besar.

**Architecture:** Audit read-only atas `/home/einsteinn/Proyek/StellarHUB` (Next.js 16 + Supabase). Output dokumen di repo baru `StellarHubRust/docs/audit/`. Setiap klaim harus bisa ditelusur ke file:baris atau nama tabel/fungsi.

**Tech Stack:** Audit statis (grep/read), Markdown. Target rewrite: Rust, Dioxus, Axum, Tokio, SQLx, Serde, Tower, Tracing, Validator, PostgreSQL/Supabase.

**Spec:** `docs/superpowers-spec-stellarhub2.md` + Master Plan StellarHub 2.0 dari pemilik.

## Global Constraints
- Bahasa dokumen: Indonesia.
- Tidak ada kode produk di Phase 0; tidak ada perubahan di repo lama.
- Tidak ada secret hardcoded; env lama hanya disebut namanya, bukan nilainya.
- Tabel sensitif wajib RLS di target; temuan lama dicatat apa adanya.
- EPIC/EONET = fitur baru (di lama tidak terimplementasi).

## Review Focus
- Tabel dipakai kode tapi absen di migrations -> risiko DB baru tidak jalan.
- Kolom drift (`profiles.verified`) -> insert gagal di skema bersih.
- User cache di localStorage (`stellarhub_user`) -> jangan ditiru di Dioxus.
- Rate limiter in-memory -> di Rust harus shared (Redis) untuk multi-instance.
- Upload publik bucket `images` -> validasi tipe/ukuran wajib di Axum.

---
### Task 1: Repository & tech audit
**Files:** Create `docs/audit/repository-audit.md`
- [x] Inventaris stack, script, CI, env, struktur folder, ukuran file besar.
- [x] Verifikasi: file memuat tabel stack + daftar env + temuan dead code (`/api/news` stub).

### Task 2: Feature audit
**Files:** Create `docs/audit/feature-audit.md`
- [x] Tabel modul: ada / parsial / baru, bukti file, keputusan porting (rewrite, bukan copy).
- [x] Verifikasi: EPIC/EONET ditandai BARU; OAuth Google/GitHub tercatat.

### Task 3: Database audit + ERD + data dictionary
**Files:** Create `docs/audit/database-audit.md`
- [x] Daftar tabel migrasi vs tabel kode yang hilang, PK/FK/index/RLS/RPC/trigger/storage.
- [x] ERD Mermaid + dictionary per tabel + daftar migration yang harus dibuat.
- [x] Verifikasi: 15 nama `.from()` terpetakan; yang hilang ditandai eksplisit.

### Task 4: Security audit
**Files:** Create `docs/audit/security-audit.md`
- [x] Auth/session, RLS, upload, rate-limit, secret handling, XSS/CSRF surface.
- [x] Verifikasi: temuan berstatus OK / RISIKO / HARUS DIPERBAIKI di Rust.

### Task 5: UI/UX audit
**Files:** Create `docs/audit/ui-ux-audit.md`
- [x] Inventaris halaman/komponen, design token lama, pola loading/error/empty, utang (file raksasa).
- [x] Verifikasi: daftar halaman = 20 route `page.tsx`; target design system Dioxus terpetakan.

### Task 6: Risk register + gerbang Phase 1
**Files:** Create `docs/audit/risk-register.md`
- [x] Risiko dari master plan divalidasi terhadap bukti kode.
- [x] Kriteria masuk Phase 1 PoC dinyatakan.
