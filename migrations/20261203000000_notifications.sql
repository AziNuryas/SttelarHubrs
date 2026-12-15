-- Notifications (end-to-end) — aman dijalankan bila tabel sudah ada.
create table if not exists public.notifications (
  id uuid primary key default gen_random_uuid(),
  user_id uuid not null references auth.users(id) on delete cascade,   -- penerima
  actor_id uuid references auth.users(id) on delete set null,          -- pelaku (null = sistem)
  type text not null,                                                  -- 'like' | 'comment' | 'follow' | 'sky_event' | 'reminder'
  post_id uuid,
  comment_id uuid,
  message text,
  is_read boolean not null default false,
  created_at timestamptz not null default now()
);

create index if not exists notifications_user_created_idx on public.notifications (user_id, created_at desc);
create index if not exists notifications_user_unread_idx on public.notifications (user_id) where (not is_read);

alter table public.notifications enable row level security;

-- Baca / ubah / hapus hanya notifikasi milik sendiri.
drop policy if exists "read own notifications" on public.notifications;
create policy "read own notifications" on public.notifications for select using (auth.uid() = user_id);

drop policy if exists "update own notifications" on public.notifications;
create policy "update own notifications" on public.notifications for update using (auth.uid() = user_id);

drop policy if exists "delete own notifications" on public.notifications;
create policy "delete own notifications" on public.notifications for delete using (auth.uid() = user_id);

-- Insert dari pengguna: hanya sebagai aktor, tidak ke diri sendiri (like/comment/follow).
drop policy if exists "insert as actor" on public.notifications;
create policy "insert as actor" on public.notifications for insert
  with check (auth.uid() = actor_id and auth.uid() <> user_id);

-- Insert sistem / pengingat ke diri sendiri (actor null): hanya untuk pengguna terotentikasi.
-- Catatan: insert dari scheduler/Edge Function sebaiknya memakai service_role (melewati RLS).
drop policy if exists "insert system reminder" on public.notifications;
create policy "insert system reminder" on public.notifications for insert
  with check (actor_id is null and auth.uid() = user_id);

-- Realtime.
alter table public.notifications replica identity full;
do $$
begin
  if not exists (select 1 from pg_publication_tables where pubname = 'supabase_realtime' and schemaname='public' and tablename='notifications') then
    alter publication supabase_realtime add table public.notifications;
  end if;
end $$;
