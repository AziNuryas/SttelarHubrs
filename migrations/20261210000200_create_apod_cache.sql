-- Persistent cache for NASA APOD responses. Keeps the last successful payload
-- per normalized query key so a NASA outage or a cold start still has data.
-- Only the server route writes here through the service-role key.
create table if not exists public.apod_cache (
  cache_key text primary key,
  payload jsonb not null,
  fetched_at timestamptz not null default now()
);

alter table public.apod_cache enable row level security;

-- No client access: anon/authenticated may not read or write the cache.
revoke all on public.apod_cache from anon, authenticated;
grant select, insert, update, delete on public.apod_cache to service_role;

comment on table public.apod_cache is 'Last successful NASA APOD payload per normalized query key';
