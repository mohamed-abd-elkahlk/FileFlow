-- Add down migration script here
-- Drop triggers first (avoid dependency errors)
DROP TRIGGER IF EXISTS update_users_timestamp ON users;
DROP TRIGGER IF EXISTS update_roles_timestamp ON roles;

-- Drop trigger function
DROP FUNCTION IF EXISTS update_timestamp();

-- Drop tables in reverse order to avoid foreign key constraint issues
DROP TABLE IF EXISTS user_roles;
DROP TABLE IF EXISTS role_permissions;
DROP TABLE IF EXISTS permissions;
DROP TABLE IF EXISTS roles;
DROP TABLE IF EXISTS users;

-- Drop extension
DROP EXTENSION IF EXISTS "pg_uuidv7";
