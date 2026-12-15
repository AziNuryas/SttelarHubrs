-- RPC yang dipakai sidebar feed lama tetapi fungsinya tidak ada di repo.
-- Menghitung hashtag dari konten posts (posts publik-baca menurut RLS lama).
create or replace function public.get_trending_hashtags(limit_count int default 5)
returns table (hashtag text, post_count bigint)
language sql
stable
as $$
  select lower(m[1]) as hashtag, count(*)::bigint as post_count
  from public.posts p,
       lateral regexp_matches(coalesce(p.content, ''), '#([A-Za-z0-9_]+)', 'g') as m
  group by lower(m[1])
  order by post_count desc, hashtag asc
  limit greatest(coalesce(limit_count, 5), 0);
$$;

revoke all on function public.get_trending_hashtags(int) from public;
grant execute on function public.get_trending_hashtags(int) to anon, authenticated, service_role;
