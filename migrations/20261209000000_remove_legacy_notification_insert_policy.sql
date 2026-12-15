-- Remove the legacy self-insert policy discovered during production
-- post-deploy verification. PostgreSQL ORs permissive policies, so leaving
-- this policy would bypass the social-only type/actor constraints.
drop policy if exists "notifications_insert_own" on public.notifications;
