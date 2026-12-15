-- Baseline for the core social schema that predates tracked migrations:
-- profiles, posts, nasa_likes, and the helpers their triggers/policies need.
--
-- Derived from the production schema dump so a fresh database can be built
-- from `supabase/migrations` alone. Everything is guarded, so applying this to
-- production (where the objects already exist) is a no-op apart from
-- re-creating the policies/triggers below with the same definitions.
--
-- Forward-only migration: do not edit after applying to production.

-- ── Helpers ────────────────────────────────────────────────────────────────

create or replace function public.update_updated_at_column()
returns trigger
language plpgsql
set search_path = public
as $$
begin
  new.updated_at = now();
  return new;
end;
$$;

-- ── Tables ─────────────────────────────────────────────────────────────────

create table if not exists public.profiles (
  id uuid not null,
  username varchar(50),
  full_name varchar(100),
  avatar_url text,
  bio text,
  location varchar(100),
  website text,
  created_at timestamptz default now(),
  updated_at timestamptz default now(),
  role text default 'user',
  constraint profiles_pkey primary key (id),
  constraint profiles_username_key unique (username),
  constraint profiles_id_fkey foreign key (id) references auth.users (id) on delete cascade
);

create table if not exists public.posts (
  id uuid not null default extensions.uuid_generate_v4(),
  user_id uuid,
  title varchar(200),
  content text,
  image_url text,
  category varchar(50),
  created_at timestamptz default now(),
  updated_at timestamptz default now(),
  constraint posts_pkey primary key (id),
  constraint posts_user_id_fkey foreign key (user_id) references public.profiles (id) on delete cascade
);

create table if not exists public.nasa_likes (
  id uuid not null default extensions.uuid_generate_v4(),
  user_id uuid,
  nasa_id text not null,
  nasa_title text,
  nasa_image text,
  created_at timestamptz default now(),
  constraint nasa_likes_pkey primary key (id),
  constraint nasa_likes_user_nasa_unique unique (user_id, nasa_id),
  constraint nasa_likes_user_id_fkey foreign key (user_id) references public.profiles (id) on delete cascade
);

-- Reconcile tables that already existed without every column (for example a
-- hand-made local `posts` table). Fresh tables above already have them.
alter table public.profiles
  add column if not exists username varchar(50),
  add column if not exists full_name varchar(100),
  add column if not exists avatar_url text,
  add column if not exists bio text,
  add column if not exists location varchar(100),
  add column if not exists website text,
  add column if not exists created_at timestamptz default now(),
  add column if not exists updated_at timestamptz default now(),
  add column if not exists role text default 'user';

alter table public.posts
  add column if not exists user_id uuid,
  add column if not exists title varchar(200),
  add column if not exists content text,
  add column if not exists image_url text,
  add column if not exists category varchar(50),
  add column if not exists created_at timestamptz default now(),
  add column if not exists updated_at timestamptz default now();

alter table public.nasa_likes
  add column if not exists user_id uuid,
  add column if not exists nasa_id text,
  add column if not exists nasa_title text,
  add column if not exists nasa_image text,
  add column if not exists created_at timestamptz default now();

-- ── Indexes ────────────────────────────────────────────────────────────────

-- ── Functions that read the tables ────────────────────────────────────────
-- `is_admin` is a SQL function, so its body is validated at creation time and
-- must come after `profiles` exists.

create or replace function public.is_admin()
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (
    select 1
    from public.profiles
    where id = (select auth.uid())
      and role = 'admin'
  );
$$;

create or replace function public.handle_new_user()
returns trigger
language plpgsql
security definer
set search_path = public
as $$
begin
  insert into public.profiles (id, username, full_name, avatar_url)
  values (
    new.id,
    coalesce(new.raw_user_meta_data->>'username', split_part(new.email, '@', 1)),
    coalesce(new.raw_user_meta_data->>'full_name', split_part(new.email, '@', 1)),
    coalesce(new.raw_user_meta_data->>'avatar_url', '')
  );
  return new;
end;
$$;

-- ── Indexes ────────────────────────────────────────────────────────────────

create index if not exists idx_posts_created_at on public.posts (created_at desc);
create index if not exists idx_posts_user_id on public.posts (user_id);
create index if not exists idx_posts_content_gin
  on public.posts using gin (to_tsvector('english'::regconfig, content));

-- ── Triggers ───────────────────────────────────────────────────────────────

drop trigger if exists update_posts_updated_at on public.posts;
create trigger update_posts_updated_at
  before update on public.posts
  for each row execute function public.update_updated_at_column();

drop trigger if exists update_profiles_updated_at on public.profiles;
create trigger update_profiles_updated_at
  before update on public.profiles
  for each row execute function public.update_updated_at_column();

-- New auth users get a profile row. The trigger lives in the auth schema, so
-- it is not part of the public schema dump.
drop trigger if exists on_auth_user_created on auth.users;
create trigger on_auth_user_created
  after insert on auth.users
  for each row execute function public.handle_new_user();

-- ── Row level security ─────────────────────────────────────────────────────

alter table public.profiles enable row level security;
alter table public.posts enable row level security;
alter table public.nasa_likes enable row level security;

drop policy if exists "Public profiles are viewable by everyone" on public.profiles;
create policy "Public profiles are viewable by everyone"
  on public.profiles for select using (true);

drop policy if exists "Users can update own profile" on public.profiles;
create policy "Users can update own profile"
  on public.profiles for update using (auth.uid() = id);

drop policy if exists "profiles_insert_own" on public.profiles;
create policy "profiles_insert_own"
  on public.profiles for insert to authenticated with check (auth.uid() = id);

drop policy if exists "profiles_delete_own" on public.profiles;
create policy "profiles_delete_own"
  on public.profiles for delete to authenticated using (auth.uid() = id);

drop policy if exists "Authenticated users can create posts" on public.posts;
create policy "Authenticated users can create posts"
  on public.posts for insert with check (auth.uid() = user_id);

drop policy if exists "Posts are viewable by everyone" on public.posts;
create policy "Posts are viewable by everyone"
  on public.posts for select using (true);

drop policy if exists "Users can update own posts" on public.posts;
create policy "Users can update own posts"
  on public.posts for update using (auth.uid() = user_id);

drop policy if exists "Users can delete own posts" on public.posts;
create policy "Users can delete own posts"
  on public.posts for delete using (auth.uid() = user_id);

drop policy if exists "posts_delete_admin" on public.posts;
create policy "posts_delete_admin"
  on public.posts for delete to authenticated using (public.is_admin());

drop policy if exists "nasa_likes_select_own" on public.nasa_likes;
create policy "nasa_likes_select_own"
  on public.nasa_likes for select to authenticated using (auth.uid() = user_id);

drop policy if exists "nasa_likes_insert_own" on public.nasa_likes;
create policy "nasa_likes_insert_own"
  on public.nasa_likes for insert to authenticated with check (auth.uid() = user_id);

drop policy if exists "nasa_likes_delete_own" on public.nasa_likes;
create policy "nasa_likes_delete_own"
  on public.nasa_likes for delete to authenticated using (auth.uid() = user_id);

-- ── Grants ─────────────────────────────────────────────────────────────────

grant all on table public.posts to anon, authenticated, service_role;
grant all on table public.nasa_likes to anon, authenticated, service_role;
grant select, insert, references, delete, trigger, truncate
  on table public.profiles to anon, authenticated;
grant all on table public.profiles to service_role;
grant update (username, full_name, avatar_url, bio, location, website, updated_at)
  on table public.profiles to authenticated;

revoke all on function public.handle_new_user() from public;
grant all on function public.handle_new_user() to service_role;

revoke all on function public.is_admin() from public;
grant all on function public.is_admin() to authenticated;
grant all on function public.is_admin() to service_role;
