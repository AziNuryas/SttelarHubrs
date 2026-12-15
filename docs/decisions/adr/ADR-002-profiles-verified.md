# ADR-002: Kolom `profiles.verified`

Status: DITERIMA untuk PoC
Tanggal: 2026-12-15

## Konteks
Kode lama meng-insert `verified: false` saat registrasi & OAuth callback,
tetapi kolom tidak ada di schema migrations -> insert gagal di DB bersih.

## Keputusan
Tambahkan kolom `verified boolean not null default false` pada `profiles`
melalui migration baru (`add_profiles_verified`), bukan menghapus dari kode.
Badge terverifikasi UI lama sudah mengasumsikan kolom ini.

## Konsekuensi
- Migration masuk daftar database-audit bagian 7.
- Nilai true hanya boleh diubah admin (grant update terbatas seperti kolom lain).
- Di PoC belum ada UI yang menampilkan badge; kolom disiapkan di Phase 2.
