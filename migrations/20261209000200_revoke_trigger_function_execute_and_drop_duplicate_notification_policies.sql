-- Trigger-only functions must not be callable through the Data API.
-- Trigger execution does not require EXECUTE, so revoking it from API roles
-- keeps signups/notifications working while closing the /rpc surface.
do $migration$
begin
  if to_regprocedure('public.handle_new_user()') is not null then
    execute 'revoke all on function public.handle_new_user() from public, anon, authenticated';
  end if;

  if to_regprocedure('public.notify_on_like()') is not null then
    execute 'revoke all on function public.notify_on_like() from public, anon, authenticated';
  end if;

  if to_regprocedure('public.notify_on_comment()') is not null then
    execute 'revoke all on function public.notify_on_comment() from public, anon, authenticated';
  end if;

  if to_regprocedure('public.notify_on_follow()') is not null then
    execute 'revoke all on function public.notify_on_follow() from public, anon, authenticated';
  end if;
end
$migration$;

-- These legacy policies duplicate "read/update/delete own notifications"
-- with identical expressions, so PostgreSQL evaluates both per row.
drop policy if exists "Users can view own notifications" on public.notifications;
drop policy if exists "Users can update own notifications" on public.notifications;
drop policy if exists "Users can delete own notifications" on public.notifications;
