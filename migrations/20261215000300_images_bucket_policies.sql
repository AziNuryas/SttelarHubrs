-- Bucket storage `images`: publik baca, tulis hanya pemilik dengan prefix
-- folder `user_id/...`. Dijaga: di Postgres polos tanpa schema storage,
-- migration ini hanya mencatat notice dan selesai.
do $$
begin
  if exists (select 1 from information_schema.schemata where schema_name = 'storage') then
    insert into storage.buckets (id, name, public)
    values ('images', 'images', true)
    on conflict (id) do update set public = excluded.public;

    drop policy if exists images_public_read on storage.objects;
    create policy images_public_read on storage.objects
      for select to public
      using (bucket_id = 'images');

    drop policy if exists images_insert_own_folder on storage.objects;
    create policy images_insert_own_folder on storage.objects
      for insert to authenticated
      with check (
        bucket_id = 'images'
        and (storage.foldername(name))[1] = auth.uid()::text
      );

    drop policy if exists images_update_own_folder on storage.objects;
    create policy images_update_own_folder on storage.objects
      for update to authenticated
      using (bucket_id = 'images' and (storage.foldername(name))[1] = auth.uid()::text)
      with check (bucket_id = 'images' and (storage.foldername(name))[1] = auth.uid()::text);

    drop policy if exists images_delete_own_folder on storage.objects;
    create policy images_delete_own_folder on storage.objects
      for delete to authenticated
      using (bucket_id = 'images' and (storage.foldername(name))[1] = auth.uid()::text);
  else
    raise notice 'schema storage tidak ada; images bucket policies dilewati.';
  end if;
end $$;
