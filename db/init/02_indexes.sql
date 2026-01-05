SET search_path TO "main", public;


-- realm indexes
CREATE INDEX IF NOT EXISTS idx_realm_upper_realm_id
    ON "realm" (upper_realm_id);


-- user indexes
CREATE INDEX IF NOT EXISTS idx_user_realm_id
    ON "user" (realm_id);

CREATE INDEX IF NOT EXISTS idx_user_role_id
    ON "user" (role_id);

CREATE UNIQUE INDEX IF NOT EXISTS ux_user_username_lower
    ON "user" (lower(username));

CREATE UNIQUE INDEX IF NOT EXISTS ux_user_email_lower
    ON "user" (lower(email));


-- group indexes
CREATE INDEX IF NOT EXISTS idx_group_realm_id
    ON "group" (realm_id);

CREATE INDEX IF NOT EXISTS idx_group_realm_name
    ON "group" (realm_id, name);


-- permission indexes
CREATE INDEX IF NOT EXISTS idx_permission_realm_id
    ON "permission" (realm_id);

CREATE INDEX IF NOT EXISTS idx_permission_realm_name
    ON "permission" (realm_id, name);


-- user_group indexes
CREATE INDEX IF NOT EXISTS idx_user_group_group_id
    ON "user_group" (group_id);

CREATE INDEX IF NOT EXISTS idx_user_group_created_by
    ON "user_group" (user_id);


-- user_permission indexes
CREATE INDEX IF NOT EXISTS idx_user_permission_permission_id
    ON "user_permission" (permission_id);

CREATE INDEX IF NOT EXISTS idx_user_permission_user_id
    ON "user_permission" (user_id);


-- group_permission indexes
CREATE INDEX IF NOT EXISTS idx_group_permission_permission_id
    ON "group_permission" (permission_id);

CREATE INDEX IF NOT EXISTS idx_group_permission_group_id
    ON "group_permission" (group_id);
