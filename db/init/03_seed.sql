SET search_path TO "main", public;

INSERT INTO "role" (id, name, description)
VALUES (-1, 'superuser', 'Superuser with all permissions'),
       (1, 'owner', 'Owner of a realm with elevated permissions'),
       (2, 'admin', 'Administrator with full access'),
       (3, 'user', 'Regular user with limited access');

INSERT INTO "realm" (id, name, description)
VALUES (-1, 'rustpass', 'The best realm there is.');

INSERT INTO "user" (id, realm_id, role_id, created_by, username, email, password_hash, first_name, last_name)
VALUES (-1, -1, -1, NULL, 'admin', 'admin@rust.rs', '$argon2id$v=19$m=19456,t=2,p=1$Vh7qWJE2Vv4SMECOv/mGiQ$J3dNoO7KmbTuznt2yrz/YzuoM9OEouQXLtSwcinpyJU', 'tvoja', 'mamka');

INSERT INTO "group" (id, realm_id, created_by, name, description)
VALUES (-1, -1, -1, 'BigBoss', 'group with elevated permissions'),
       (-2, -1, -1, 'Users', 'Regular user group with standard permissions');

INSERT INTO "permission" (id, realm_id, name, description, created_by)
VALUES (-1, -1, 'manage_users', 'Permission to manage user', -1),
       (-2, -1, 'view_reports', 'Permission to view reports', -1),
       (-3, -1, 'edit_settings', 'Permission to edit settings', -1);

INSERT INTO "user_group" (user_id, group_id, created_by)
VALUES (-1, 1, -1),
       (-1, 2, -1);

INSERT INTO "group_permission" (group_id, permission_id, created_by)
VALUES (-1, -1, -1),
       (-1, -2, -1),
       (-1, -3, -1),
       (-2, -2, -1);

INSERT INTO "user_permission" (user_id, permission_id, created_by)
VALUES (-1, -1, -1),
       (-1, -2, -1),
       (-1, -3, -1);
