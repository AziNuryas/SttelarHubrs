-- Link observation logs to feed posts.
--
-- The repository does not track the base `posts` schema, so the schema changes
-- below are guarded: on a database that has `public.posts` (production/remote)
-- they apply; on a bare local DB without `posts` they skip with a notice.

create or replace function public.guard_post_observation_link()
returns trigger
language plpgsql
as $$
begin
  if new.observation_log_id is not null
     and coalesce(current_setting('app.observation_share', true), 'off') <> 'on' then
    raise exception 'posts.observation_log_id can only be set by share_observation()'
      using errcode = '42501';
  end if;
  return new;
end;
$$;

do $$
begin
  if exists (
    select 1 from information_schema.tables
    where table_schema = 'public' and table_name = 'posts'
  ) then
    alter table public.posts add column if not exists observation_log_id uuid;

    if not exists (
      select 1 from pg_constraint where conname = 'posts_observation_log_id_key'
    ) then
      alter table public.posts
        add constraint posts_observation_log_id_key unique (observation_log_id);
    end if;

    if not exists (
      select 1 from pg_constraint where conname = 'posts_observation_log_id_fkey'
    ) then
      alter table public.posts
        add constraint posts_observation_log_id_fkey
        foreign key (observation_log_id) references public.observation_logs(id)
        on delete cascade;
    end if;

    drop trigger if exists posts_guard_observation_link on public.posts;
    create trigger posts_guard_observation_link
      before insert or update on public.posts
      for each row execute function public.guard_post_observation_link();
  else
    raise notice 'public.posts not found; skipping observation link migration.';
  end if;
end;
$$;