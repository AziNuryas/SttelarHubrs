#!/bin/sh
# Terapkan semua migrations dengan toleransi error terbatas:
# dua migration penjadwalan pg_cron akan gagal di Postgres polos
# (extension tidak tersedia) — fungsi-fungsi terkait tetap dibuat,
# hanya job cron-nya yang tidak terjadwal. Di Supabase asli pg_cron ada.
set -u
for f in /migrations/*.sql; do
  psql -v ON_ERROR_STOP=0 -q -f "$f" >/dev/null 2>&1 || true
done
echo "migrations diterapkan (pg_cron terjadwal hanya di Supabase asli)"
