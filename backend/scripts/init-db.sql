-- Bootstrap database roles before the dedicated migration job runs.
-- Schema changes belong exclusively in ordered SQLx migrations.

\getenv app_db_password APP_DB_PASSWORD
CREATE ROLE crucible_app LOGIN PASSWORD :'app_db_password';

ALTER ROLE crucible_app LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOINHERIT;
REVOKE CREATE ON SCHEMA public FROM PUBLIC;
REVOKE CREATE ON SCHEMA public FROM crucible_app;
GRANT USAGE ON SCHEMA public TO crucible_app;
SELECT format('REVOKE CREATE, TEMP ON DATABASE %I FROM PUBLIC', current_database())
\gexec
SELECT format(
    'REVOKE CREATE, TEMP ON DATABASE %I FROM crucible_app',
    current_database()
)
\gexec
