-- Local development only. The official image runs this once on an empty volume.
\set ON_ERROR_STOP on
\getenv app_password RT_APP_PASSWORD
CREATE ROLE rt_app LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE PASSWORD :'app_password';
REVOKE ALL ON DATABASE roadtripping FROM PUBLIC;
GRANT CONNECT ON DATABASE roadtripping TO rt_app;
REVOKE ALL ON SCHEMA public FROM PUBLIC;
GRANT USAGE ON SCHEMA public TO rt_app;
-- Each migration explicitly grants required rights to rt_app.
