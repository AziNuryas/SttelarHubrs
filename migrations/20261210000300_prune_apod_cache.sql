-- Keep `apod_cache` small: drop payloads that have not been refreshed for a
-- while. The live keys (`thumbs=true` / `default`) are rewritten on every
-- successful NASA fetch, so only rarely requested date keys age out.
create or replace function public.prune_apod_cache(retention_days integer default 30)
returns integer
language plpgsql
security definer
set search_path = pg_catalog, public
as $function$
declare
  deleted_count integer;
begin
  delete from public.apod_cache
  where fetched_at < pg_catalog.now() - pg_catalog.make_interval(days => greatest(retention_days, 1));

  get diagnostics deleted_count = row_count;
  return deleted_count;
end;
$function$;

-- Only the trusted pg_cron job may run the cleanup.
revoke all on function public.prune_apod_cache(integer) from public;
revoke all on function public.prune_apod_cache(integer) from anon;
revoke all on function public.prune_apod_cache(integer) from authenticated;
grant execute on function public.prune_apod_cache(integer) to postgres;

-- Reschedule by exact job name so re-applying this migration does not leave
-- duplicate jobs. pg_cron executes the command as the scheduling role.
do $schedule$
declare
  existing_job record;
begin
  for existing_job in
    select jobid
    from cron.job
    where jobname = 'stellarhub-apod-cache-prune'
  loop
    perform cron.unschedule(existing_job.jobid);
  end loop;

  perform cron.schedule(
    'stellarhub-apod-cache-prune',
    '17 3 * * *',
    'select public.prune_apod_cache();'
  );
end;
$schedule$;
