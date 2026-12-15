-- StellarHub 2.0: tabel sosial yang dipakai kode lama tetapi belum pernah
-- masuk migrations (audit database bagian 2). Idempotent: aman diulang.
-- Prasyarat: baseline lama (profiles, posts) sudah diterapkan.

create table if not exists public.follows (
  follower_id uuid not null references public.profiles(id) on delete cascade,
  following_id uuid not null references public.profiles(id) on delete cascade,
  created_at timestamptz not null default now(),
  primary key (follower_id, following_id),
  check (follower_id <> following_id)
);

create table if not exists public.likes (
  id uuid primary key default gen_random_uuid(),
  post_id uuid not null references public.posts(id) on delete cascade,
  user_id uuid not null references public.profiles(id) on delete cascade,
  created_at timestamptz not null default now(),
  unique (post_id, user_id)
);

create table if not exists public.comments (
  id uuid primary key default gen_random_uuid(),
  post_id uuid not null references public.posts(id) on delete cascade,
  user_id uuid not null references public.profiles(id) on delete cascade,
  content text not null check (length(btrim(content)) > 0),
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

create table if not exists public.post_images (
  id uuid primary key default gen_random_uuid(),
  post_id uuid not null references public.posts(id) on delete cascade,
  url text not null,
  order_index int not null default 0,
  unique (post_id, order_index)
);

create table if not exists public.bookmarks (
  id uuid primary key default gen_random_uuid(),
  user_id uuid not null references public.profiles(id) on delete cascade,
  post_id uuid references public.posts(id) on delete cascade,
  bookmark_type text not null default 'post' check (bookmark_type in ('post', 'nasa')),
  created_at timestamptz not null default now()
);

create table if not exists public.blocked_users (
  user_id uuid not null references public.profiles(id) on delete cascade,
  blocked_user_id uuid not null references public.profiles(id) on delete cascade,
  created_at timestamptz not null default now(),
  primary key (user_id, blocked_user_id),
  check (user_id <> blocked_user_id)
);

create table if not exists public.user_preferences (
  id uuid primary key default gen_random_uuid(),
  user_id uuid not null unique references public.profiles(id) on delete cascade,
  theme text not null default 'dark' check (theme in ('dark', 'light')),
  notif_nasa_updates boolean not null default true,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

create index if not exists idx_comments_post_created on public.comments (post_id, created_at);
create index if not exists idx_likes_post on public.likes (post_id);
create index if not exists idx_follows_following on public.follows (following_id);
create index if not exists idx_bookmarks_user on public.bookmarks (user_id, created_at desc);
create index if not exists idx_post_images_post_order on public.post_images (post_id, order_index);

-- updated_at trigger memakai fungsi dari baseline lama.
drop trigger if exists update_comments_updated_at on public.comments;
create trigger update_comments_updated_at
  before update on public.comments
  for each row execute function public.update_updated_at_column();

drop trigger if exists update_user_preferences_updated_at on public.user_preferences;
create trigger update_user_preferences_updated_at
  before update on public.user_preferences
  for each row execute function public.update_updated_at_column();

-- RLS: mengikuti pola baseline (publik baca yang memang publik di UI lama,
-- mutasi hanya pemilik; bookmarks/blocked/preferences privat penuh).
alter table public.follows enable row level security;
alter table public.likes enable row level security;
alter table public.comments enable row level security;
alter table public.post_images enable row level security;
alter table public.bookmarks enable row level security;
alter table public.blocked_users enable row level security;
alter table public.user_preferences enable row level security;

drop policy if exists follows_select_public on public.follows;
create policy follows_select_public on public.follows
  for select using (true);
drop policy if exists follows_insert_own on public.follows;
create policy follows_insert_own on public.follows
  for insert to authenticated with check (auth.uid() = follower_id);
drop policy if exists follows_delete_own on public.follows;
create policy follows_delete_own on public.follows
  for delete to authenticated using (auth.uid() = follower_id);

drop policy if exists likes_select_public on public.likes;
create policy likes_select_public on public.likes
  for select using (true);
drop policy if exists likes_insert_own on public.likes;
create policy likes_insert_own on public.likes
  for insert to authenticated with check (auth.uid() = user_id);
drop policy if exists likes_delete_own on public.likes;
create policy likes_delete_own on public.likes
  for delete to authenticated using (auth.uid() = user_id);

drop policy if exists comments_select_public on public.comments;
create policy comments_select_public on public.comments
  for select using (true);
drop policy if exists comments_insert_own on public.comments;
create policy comments_insert_own on public.comments
  for insert to authenticated with check (auth.uid() = user_id);
drop policy if exists comments_update_own on public.comments;
create policy comments_update_own on public.comments
  for update to authenticated using (auth.uid() = user_id) with check (auth.uid() = user_id);
drop policy if exists comments_delete_own on public.comments;
create policy comments_delete_own on public.comments
  for delete to authenticated using (auth.uid() = user_id);

drop policy if exists post_images_select_public on public.post_images;
create policy post_images_select_public on public.post_images
  for select using (true);
drop policy if exists post_images_write_own_posts on public.post_images;
create policy post_images_write_own_posts on public.post_images
  for all to authenticated
  using (exists (select 1 from public.posts p where p.id = post_id and p.user_id = auth.uid()))
  with check (exists (select 1 from public.posts p where p.id = post_id and p.user_id = auth.uid()));

drop policy if exists bookmarks_own_all on public.bookmarks;
create policy bookmarks_own_all on public.bookmarks
  for all to authenticated
  using (auth.uid() = user_id) with check (auth.uid() = user_id);

drop policy if exists blocked_own_all on public.blocked_users;
create policy blocked_own_all on public.blocked_users
  for all to authenticated
  using (auth.uid() = user_id) with check (auth.uid() = user_id);

drop policy if exists preferences_own_all on public.user_preferences;
create policy preferences_own_all on public.user_preferences
  for all to authenticated
  using (auth.uid() = user_id) with check (auth.uid() = user_id);

-- Unik bookmark per user/post/type bila post terisi (NULLS NOT DISTINCT: PG15+).
create unique index if not exists bookmarks_user_post_type_uniq
  on public.bookmarks (user_id, post_id, bookmark_type)
  nulls not distinct;
