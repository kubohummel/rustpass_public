SET search_path
TO "main", public;

INSERT INTO "role"
    (id, name, description)
VALUES
    (1, 'SystemAdmin', 'Administrator with full system access'),
    (2, 'Admin', 'Administrator with full access within a realm');

INSERT INTO "realm"
    (id, name, description)
VALUES
    ('00000000-0000-0000-0000-000000000001', 'rustpass', 'The best realm there is.');

INSERT INTO "admin"
    (id, role_id, email, password_hash, first_name, last_name)
VALUES
    ('00000000-0000-0000-0000-000000000001', 1, 'rustpass.bot@gmail.com', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Admin', 'User');

INSERT INTO "user"
    (id, realm_id, created_by, email, password_hash, first_name, last_name)
VALUES
    ('00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', 'rustpass.bot@gmail.com', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Admin', 'User');

INSERT INTO "client"
    (id, realm_id, name, description)
VALUES
    ('00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', 'ExampleClient', 'An example client application.');

INSERT INTO "permission"
    (id, realm_id, client_id, name, description, created_by)
VALUES
    ('00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', 'manage_users', 'Permission to manage user', '00000000-0000-0000-0000-000000000001'),
    ('00000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', 'view_reports', 'Permission to view reports', '00000000-0000-0000-0000-000000000001'),
    ('00000000-0000-0000-0000-000000000003', '00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', 'edit_settings', 'Permission to edit settings', '00000000-0000-0000-0000-000000000001');


INSERT INTO "user_permission"
    (user_id, permission_id, created_by)
VALUES
    ('00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001'),
    ('00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-000000000001'),
    ('00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000003', '00000000-0000-0000-0000-000000000001');

INSERT INTO "realm"
    (name, description)
VALUES
    ('example_realm', 'An example realm for demonstration purposes.');

INSERT INTO "redirect_url"
    (client_id, url)
VALUES
    ('00000000-0000-0000-0000-000000000001', 'https://example.com/oauth2/callback'),
    ('00000000-0000-0000-0000-000000000001', 'https://example.org/redirect');

INSERT INTO "origin_url"
    (client_id, url)
VALUES
    ('00000000-0000-0000-0000-000000000001', 'https://example.com'),
    ('00000000-0000-0000-0000-000000000001', 'https://example.org');
