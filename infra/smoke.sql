\set ON_ERROR_STOP on
DO $$
BEGIN
  IF current_user <> 'rt_app' OR current_database() <> 'roadtripping'
    OR has_schema_privilege(current_user, 'public', 'CREATE')
    OR NOT has_schema_privilege(current_user, 'public', 'USAGE')
    OR has_database_privilege(current_user, current_database(), 'CREATE')
    OR EXISTS (SELECT FROM pg_roles WHERE rolname = current_user
               AND (rolsuper OR rolcreatedb OR rolcreaterole OR rolbypassrls))
  THEN RAISE EXCEPTION 'Unexpected development database role or grants';
  END IF;
END $$;
SELECT current_database(), current_user, current_setting('server_version');
