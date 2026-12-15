-- Forward-only migration: constrain authenticated notification inserts.
-- Replaces the broad actor/system insert policies with one social-only policy,
-- so authenticated clients cannot fabricate system or arbitrary notifications.
-- Trusted service-role and SECURITY DEFINER (table owner) paths still bypass RLS.
-- DEPLOYMENT ORDER: apply 20261207000000_schedule_sky_event_reminders.sql first
-- and verify its pg_cron job is active. This policy intentionally blocks the
-- legacy client-side sky_event insert fallback; without the scheduler live,
-- due reminders will not be delivered.

drop policy if exists "insert as actor" on public.notifications;
drop policy if exists "insert system reminder" on public.notifications;
drop policy if exists "insert social notifications as actor" on public.notifications;

create policy "insert social notifications as actor" on public.notifications
  for insert to authenticated
  with check (
    auth.uid() = actor_id
    and auth.uid() <> user_id
    and type in ('like', 'comment', 'follow')
  );
