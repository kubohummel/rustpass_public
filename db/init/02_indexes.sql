SET search_path TO "main", public;


-- admin indexes
CREATE INDEX IF NOT EXISTS idx_user_realm_id
    ON "admin" (realm_id);

CREATE UNIQUE INDEX IF NOT EXISTS ux_user_email_lower
    ON "admin" (lower(email));

-- user indexes
CREATE INDEX IF NOT EXISTS idx_user_realm_id
    ON "user" (realm_id);

CREATE UNIQUE INDEX IF NOT EXISTS ux_user_email_lower
    ON "user" (lower(email));


-- permission indexes
CREATE INDEX IF NOT EXISTS idx_permission_realm_id
    ON "permission" (realm_id);

CREATE INDEX IF NOT EXISTS idx_permission_realm_name
    ON "permission" (realm_id, name);


-- user_permission indexes
CREATE INDEX IF NOT EXISTS idx_user_permission_permission_id
    ON "user_permission" (permission_id);

CREATE INDEX IF NOT EXISTS idx_user_permission_user_id
    ON "user_permission" (user_id);


-- client indexes
CREATE INDEX IF NOT EXISTS idx_client_realm_id
    ON "client" (realm_id);

-- redirect_url indexes
CREATE INDEX IF NOT EXISTS idx_redirect_url_client_id_url
    ON "redirect_url" (client_id, url);

-- origin_url indexes
CREATE INDEX IF NOT EXISTS idx_origin_url_client_id_url
    ON "origin_url" (client_id, url);