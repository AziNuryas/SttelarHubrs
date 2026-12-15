-- Deliver due Sky Event reminders through in-app notifications.
-- Forward-only migration: do not edit after applying to production.

create extension if not exists pg_cron;

create or replace function public.fire_sky_event_reminders()
returns integer
language plpgsql
security definer
set search_path = pg_catalog, public
as $function$
declare
  delivered_count integer;
begin
  -- Claim due reminders under row locks. SKIP LOCKED makes overlapping cron
  -- executions independent. The insert + sent_at update are one statement
  -- inside this function's transaction: any error rolls both back.
  with due as materialized (
    select r.id, r.user_id, r.title, r.note
    from public.sky_event_reminders as r
    where r.sent_at is null
      and r.remind_at <= pg_catalog.now()
    order by r.remind_at, r.id
    for update skip locked
  ),
  inserted as (
    insert into public.notifications (user_id, actor_id, type, message, is_read)
    select d.user_id,
           null,
           'sky_event',
           coalesce(d.title, 'Sky event') || ' — ' || coalesce(d.note, 'lihat Tonight''s Sky'),
           false
    from due as d
    returning user_id
  ),
  marked as (
    update public.sky_event_reminders as r
    set sent_at = pg_catalog.now()
    from due as d
    where r.id = d.id
    returning r.id
  )
  select pg_catalog.count(*)::integer
  into delivered_count
  from inserted;

  return coalesce(delivered_count, 0);
end;
$function$;

-- The function is intended to be invoked only by the trusted pg_cron job.
revoke all on function public.fire_sky_event_reminders() from public;
revoke all on function public.fire_sky_event_reminders() from anon;
revoke all on function public.fire_sky_event_reminders() from authenticated;
grant execute on function public.fire_sky_event_reminders() to postgres;

-- Reschedule by exact job name so re-applying this migration does not leave
-- duplicate jobs. pg_cron executes the command as the scheduling role.
do $schedule$
declare
  existing_job record;
begin
  for existing_job in
    select jobid
    from cron.job
    where jobname = 'stellarhub-sky-event-reminders'
  loop
    perform cron.unschedule(existing_job.jobid);
  end loop;

  perform cron.schedule(
    'stellarhub-sky-event-reminders',
    '*/5 * * * *',
    'select public.fire_sky_event_reminders();'
  );
end;
$schedule$;
