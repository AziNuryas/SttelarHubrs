-- ADR-002: kolom verified dipakai kode lama (OAuth/register insert false)
-- tetapi absen di skema. Tanpa grant UPDATE ke authenticated:
-- user biasa tidak bisa menyetel sendiri; hanya service_role/admin via SQL.
alter table public.profiles
  add column if not exists verified boolean not null default false;

comment on column public.profiles.verified is 'Badge terverifikasi; hanya diubah admin/service_role.';
