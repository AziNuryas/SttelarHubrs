-- Tonight's Sky / Sky Events — pengingat notifikasi (Fase 2 scaffolding).
create table if not exists public.sky_event_reminders (
  id uuid primary key default gen_random_uuid(),
  user_id uuid not null references auth.users(id) on delete cascade,
  event_key text not null,            -- id event stabil, mis. 'meteor-perseids-2026-08-12' / 'lunar-eclipse-...'
  kind text not null,                 -- 'meteor-shower' | 'lunar-eclipse' | 'solar-eclipse' | 'opposition' | 'moon-phase'
  title text not null,
  event_at timestamptz not null,
  remind_at timestamptz not null,     -- kapan pengingat dikirim (mis. event_at - interval '24 hours')
  sent_at timestamptz,                -- diisi scheduler setelah notifikasi terkirim
  note text,
  created_at timestamptz not null default now(),
  unique (user_id, event_key)
);

create index if not exists sky_reminders_due_idx on public.sky_event_reminders (remind_at) where (sent_at is null);

alter table public.sky_event_reminders enable row level security;

drop policy if exists "own reminders" on public.sky_event_reminders;
create policy "own reminders" on public.sky_event_reminders for all
  using (auth.uid() = user_id) with check (auth.uid() = user_id);
-- Scheduler (service_role / pg_cron) melewati RLS untuk membaca & mengisi sent_at.

-- ─────────────────────────────────────────────────────────────────────────
-- Fase 2 (opsional, jalankan manual setelah Supabase CLI terhubung + token):
-- Kirim pengingat ke tabel notifications saat remind_at tiba.
--
-- create extension if not exists pg_cron;
--
-- -- Fungsi: pindahkan pengingat jatuh tempo -> notifications (actor null = sistem).
-- create or replace function public.fire_sky_event_reminders()
-- returns void language plpgsql security definer as $$
-- begin
--   insert into public.notifications (user_id, actor_id, type, message, is_read)
--   select r.user_id, null, 'sky_event',
--          coalesce(r.title, 'Sky event') || ' — ' || coalesce(r.note, 'lihat Tonight''s Sky'),
--          false
--   from public.sky_event_reminders r
--   where r.sent_at is null and r.remind_at <= now();
--
--   update public.sky_event_reminders set sent_at = now()
--   where sent_at is null and remind_at <= now();
-- end $$;
--
-- -- Jadwalkan tiap 5 menit:
-- select cron.schedule('sky-event-reminders', '*/5 * * * *', 'select public.fire_sky_event_reminders();');
--
-- Catatan keamanan: fungsi security definer + policy "insert system reminder"
-- (actor_id is null) memungkinkan pengiriman sistem; untuk produksi pertimbangkan
-- memanggil dari Edge Function dengan service_role.
