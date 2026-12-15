-- Align nasa_likes with the other user-owned tables so account deletion does
-- not fail for users who liked NASA content.
-- Production has nasa_likes.user_id -> profiles(id) without ON DELETE CASCADE.
-- Deleting auth.users cascades to profiles, then that FK blocked the delete.
do $migration$
begin
  if to_regclass('public.nasa_likes') is not null
     and to_regclass('public.profiles') is not null then
    alter table public.nasa_likes
      drop constraint if exists nasa_likes_user_id_fkey;

    alter table public.nasa_likes
      add constraint nasa_likes_user_id_fkey
      foreign key (user_id) references public.profiles(id) on delete cascade;
  end if;
end
$migration$;
