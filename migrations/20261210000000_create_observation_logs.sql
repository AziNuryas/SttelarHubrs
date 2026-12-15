-- Astro observation logs: private-first owner records with a sanitized shared view.
-- Forward-only. The feed link (posts.observation_log_id) is added separately because
-- the base feed schema is not part of this repository's migration set.

create table if not exists public.observation_logs (
  id uuid primary key default gen_random_uuid(),
  user_id uuid not null references auth.users(id) on delete cascade,
  object_name text not null check (length(btrim(object_name)) > 0),
  object_catalog_id text,
  object_type text,
  observed_at timestamptz not null,
  location_name text,
  latitude double precision,
  longitude double precision,
  share_exact_location boolean not null default false,
  bortle_scale smallint check (bortle_scale between 1 and 9),
  seeing text,
  transparency text,
  private_notes text,
  shared_notes text,
  equipment text,
  image_url text,
  exif jsonb,
  visibility text not null default 'private' check (visibility in ('private', 'shared')),
  post_id uuid unique,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  constraint observation_logs_coords_pair check (
    (latitude is null and longitude is null) or (latitude is not null and longitude is not null)
  ),
  constraint observation_logs_exact_coords check (
    not share_exact_location or (latitude is not null and longitude is not null)
  )
);

create index if not exists observation_logs_user_observed_idx
  on public.observation_logs (user_id, observed_at desc);

create index if not exists observation_logs_shared_observed_idx
  on public.observation_logs (visibility, observed_at desc)
  where visibility = 'shared';

alter table public.observation_logs enable row level security;

drop policy if exists "own observation logs" on public.observation_logs;
create policy "own observation logs" on public.observation_logs
  for select to authenticated
  using (auth.uid() = user_id);

drop policy if exists "insert own observation log" on public.observation_logs;
create policy "insert own observation log" on public.observation_logs
  for insert to authenticated
  with check (auth.uid() = user_id and visibility = 'private');

drop policy if exists "update own observation log" on public.observation_logs;
create policy "update own observation log" on public.observation_logs
  for update to authenticated
  using (auth.uid() = user_id)
  with check (auth.uid() = user_id);

drop policy if exists "delete own observation log" on public.observation_logs;
create policy "delete own observation log" on public.observation_logs
  for delete to authenticated
  using (auth.uid() = user_id);

revoke all on public.observation_logs from anon;
grant select, insert, update, delete on public.observation_logs to authenticated;

-- Guard direct writes to post_id/visibility: only the SECURITY DEFINER RPCs below
-- may flip a log to shared or attach its feed post.
create or replace function public.guard_observation_log_mutations()
returns trigger
language plpgsql
as $$
begin
  if new.post_id is not null
     and coalesce(current_setting('app.observation_share', true), 'off') <> 'on' then
    raise exception 'observation_logs.post_id can only be set by share_observation()'
      using errcode = '42501';
  end if;

  if tg_op = 'UPDATE'
     and new.visibility is distinct from old.visibility
     and coalesce(current_setting('app.observation_share', true), 'off') <> 'on' then
    raise exception 'observation visibility can only change through share_observation()/unshare_observation()'
      using errcode = '42501';
  end if;

  new.updated_at := now();
  return new;
end;
$$;

drop trigger if exists observation_logs_guard_mutations on public.observation_logs;
create trigger observation_logs_guard_mutations
  before insert or update on public.observation_logs
  for each row execute function public.guard_observation_log_mutations();

-- Sanitized public view: never exposes private_notes/exif and nulls coordinates
-- unless the owner explicitly opted into exact location.
create or replace view public.shared_observation_logs
with (security_invoker = false)
as
select
  l.id,
  l.user_id,
  l.object_name,
  l.object_catalog_id,
  l.object_type,
  l.observed_at,
  l.location_name,
  case when l.share_exact_location then l.latitude else null end as latitude,
  case when l.share_exact_location then l.longitude else null end as longitude,
  l.bortle_scale,
  l.seeing,
  l.transparency,
  l.shared_notes,
  l.equipment,
  l.image_url,
  l.created_at,
  l.updated_at
from public.observation_logs l
where l.visibility = 'shared';

grant select on public.shared_observation_logs to anon, authenticated;

create or replace function public.share_observation(log_id uuid)
returns uuid
language plpgsql
security definer
set search_path = pg_catalog, public
as $$
declare
  v_log public.observation_logs;
  v_post uuid;
begin
  select * into v_log
  from public.observation_logs
  where id = log_id and user_id = auth.uid();

  if not found then
    raise exception 'observation log not found' using errcode = 'P0002';
  end if;

  perform set_config('app.observation_share', 'on', true);

  if v_log.post_id is not null then
    update public.observation_logs
       set visibility = 'shared'
     where id = v_log.id and visibility <> 'shared';
    return v_log.post_id;
  end if;

  insert into public.posts (user_id, title, content, image_url, observation_log_id)
  values (
    auth.uid(),
    'Observasi: ' || v_log.object_name,
    coalesce(nullif(btrim(v_log.shared_notes), ''), 'Catatan observasi: ' || v_log.object_name)
      || E'\n\nLihat detail: /observations/' || v_log.id,
    v_log.image_url,
    v_log.id
  )
  returning id into v_post;

  update public.observation_logs
     set visibility = 'shared', post_id = v_post
   where id = v_log.id;

  return v_post;
end;
$$;

create or replace function public.unshare_observation(log_id uuid)
returns void
language plpgsql
security definer
set search_path = pg_catalog, public
as $$
declare
  v_post uuid;
begin
  select post_id into v_post
  from public.observation_logs
  where id = log_id and user_id = auth.uid()
  for update;

  if not found then
    raise exception 'observation log not found' using errcode = 'P0002';
  end if;

  perform set_config('app.observation_share', 'on', true);

  if v_post is not null then
    delete from public.posts where id = v_post;
  end if;

  update public.observation_logs
     set visibility = 'private', post_id = null
   where id = log_id;
end;
$$;

revoke all on function public.share_observation(uuid) from public, anon;
revoke all on function public.unshare_observation(uuid) from public, anon;
grant execute on function public.share_observation(uuid) to authenticated;
grant execute on function public.unshare_observation(uuid) to authenticated;