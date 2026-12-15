-- Stub skema Supabase untuk Postgres polos lokal (compose dev saja).
-- Di produksi Supabase asli sudah menyediakan semua ini; abaikan file ini.
create role anon nologin;
create role authenticated nologin;
create role service_role nologin bypassrls;
create schema if not exists auth;
create schema if not exists extensions;
create extension if not exists pgcrypto with schema extensions;
create or replace function extensions.uuid_generate_v4()
  returns uuid language sql as $$ select gen_random_uuid() $$;
create table if not exists auth.users (
  id uuid primary key,
  email text,
  raw_user_meta_data jsonb not null default '{}'::jsonb
);
-- auth.uid() seperti Supabase asli: baca GUC request.jwt.claims.
create or replace function auth.uid()
  returns uuid language sql as $$
    select (nullif(current_setting('request.jwt.claims', true), '')::jsonb ->> 'sub')::uuid
  $$;
create publication supabase_realtime;
