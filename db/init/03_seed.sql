SET search_path TO "main", public;

INSERT INTO "role" (id, name, description)
VALUES (1, 'SystemAdmin', 'Administrator with full system access'),
       (2, 'Admin', 'Administrator with full access within a realm'),
       (3, 'User', 'Regular user with limited access to only their own data');

INSERT INTO "realm" (id, name, description)
VALUES ('00000000-0000-0000-0000-000000000001', 'rustpass', 'The best realm there is.');

INSERT INTO "user" (id, realm_id, role_id, created_by, username, email, password_hash, first_name, last_name)
VALUES ('00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', 1, NULL, 'admin', 'admin@rust.rs', 'password_hash', 'Admin', 'User');

INSERT INTO "group" (id, realm_id, created_by, name, description)
VALUES ('00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', 'BigBoss', 'group with elevated permissions'),
       ('00000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', 'Users', 'Regular user group with standard permissions');

INSERT INTO "permission" (id, realm_id, name, description, created_by)
VALUES ('00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', 'manage_users', 'Permission to manage user', '00000000-0000-0000-0000-000000000001'),
       ('00000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-000000000001', 'view_reports', 'Permission to view reports', '00000000-0000-0000-0000-000000000001'),
       ('00000000-0000-0000-0000-000000000003', '00000000-0000-0000-0000-000000000001', 'edit_settings', 'Permission to edit settings', '00000000-0000-0000-0000-000000000001');

INSERT INTO "user_group" (user_id, group_id, created_by)
VALUES ('00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001'),
       ('00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-000000000001');

INSERT INTO "group_permission" (group_id, permission_id, created_by)
VALUES ('00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001'),
       ('00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-000000000001'),
       ('00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000003', '00000000-0000-0000-0000-000000000001'),
       ('00000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-000000000001');

INSERT INTO "user_permission" (user_id, permission_id, created_by)
VALUES ('00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001'),
       ('00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-000000000001'),
       ('00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000003', '00000000-0000-0000-0000-000000000001');

INSERT INTO "realm" (name, description)
VALUES ('example_realm', 'An example realm for demonstration purposes.');
