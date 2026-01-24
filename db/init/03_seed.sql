SET search_path TO "main", public;

-- ============================================================================
-- ROLES: Foundation of authorization hierarchy
-- ============================================================================
INSERT INTO "role" (id, name, description)
VALUES
    (1, 'SystemAdmin', 'Administrator with full system access across all realms'),
    (2, 'RealmAdmin', 'Administrator with full access within a specific realm'),
    (3, 'Developer', 'Developer role with elevated permissions for client management'),
    (4, 'Support', 'Support staff with read-only and limited modification access');

-- ============================================================================
-- REALMS: Multi-tenant isolation boundaries
-- ============================================================================
INSERT INTO "realm" (id, name, description)
VALUES
    ('a1b2c3d4-e5f6-47a8-b9c0-d1e2f3a4b5c6', 'rustpass', 'Primary production realm for RustPass identity management'),
    ('f7e8d9c0-b1a2-4c3d-8e9f-0a1b2c3d4e5f', 'acme-corp', 'ACME Corporation enterprise authentication realm'),
    ('c4d5e6f7-a8b9-4001-b2c3-d4e5f6a7b8c9', 'startup-inc', 'Startup Inc SaaS application realm'),
    ('b8c9d0e1-f2a3-4567-89ab-cdef01234567', 'financial-services', 'Financial services secure authentication realm'),
    ('d2e3f4a5-b6c7-4890-a1b2-c3d4e5f6a7b8', 'healthcare-portal', 'Healthcare portal HIPAA-compliant realm');

-- ============================================================================
-- ADMINS: System and realm administrators
-- Password for all: "password123" (hashed with argon2id)
-- ============================================================================
INSERT INTO "admin" (id, realm_id, role_id, email, password_hash, first_name, last_name)
VALUES
    -- System admins (role_id = 1)
    ('e1f2a3b4-c5d6-4789-a0b1-c2d3e4f5a6b7', NULL, 1, 'system@rustpass.io', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'System', 'Administrator'),
    ('a2b3c4d5-e6f7-4890-b1c2-d3e4f5a6b7c8', NULL, 1, 'super.admin@rustpass.io', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Sarah', 'Connor'),
    
    -- Realm admins (role_id = 2)
    ('f3a4b5c6-d7e8-4901-c2d3-e4f5a6b7c8d9', 'a1b2c3d4-e5f6-47a8-b9c0-d1e2f3a4b5c6', 2, 'admin@rustpass.io', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Alice', 'Johnson'),
    ('b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0', 'f7e8d9c0-b1a2-4c3d-8e9f-0a1b2c3d4e5f', 2, 'admin@acme-corp.com', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Bob', 'Martinez'),
    ('c5d6e7f8-a9b0-4123-e4f5-a6b7c8d9e0f1', 'c4d5e6f7-a8b9-4001-b2c3-d4e5f6a7b8c9', 2, 'admin@startup-inc.io', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Carol', 'Chen'),
    ('d6e7f8a9-b0c1-4234-f5a6-b7c8d9e0f1a2', 'b8c9d0e1-f2a3-4567-89ab-cdef01234567', 2, 'admin@financial-services.com', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'David', 'Williams'),
    ('e7f8a9b0-c1d2-4345-a6b7-c8d9e0f1a2b3', 'd2e3f4a5-b6c7-4890-a1b2-c3d4e5f6a7b8', 2, 'admin@healthcare-portal.org', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Emma', 'Thompson'),
    
    -- Developer admins (role_id = 3)
    ('f8a9b0c1-d2e3-4456-b7c8-d9e0f1a2b3c4', 'a1b2c3d4-e5f6-47a8-b9c0-d1e2f3a4b5c6', 3, 'developer@rustpass.io', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Frank', 'Rodriguez'),
    ('a9b0c1d2-e3f4-4567-c8d9-e0f1a2b3c4d5', 'f7e8d9c0-b1a2-4c3d-8e9f-0a1b2c3d4e5f', 3, 'dev@acme-corp.com', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Grace', 'Taylor'),
    
    -- Support staff (role_id = 4)
    ('b0c1d2e3-f4a5-4678-d9e0-f1a2b3c4d5e6', 'a1b2c3d4-e5f6-47a8-b9c0-d1e2f3a4b5c6', 4, 'support@rustpass.io', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Henry', 'Anderson');

-- ============================================================================
-- CLIENTS: OAuth2 / OIDC client applications
-- ============================================================================
INSERT INTO "client" (id, realm_id, name, description)
VALUES
    -- RustPass realm clients
    ('c1d2e3f4-a5b6-4789-e0f1-a2b3c4d5e6f7', 'a1b2c3d4-e5f6-47a8-b9c0-d1e2f3a4b5c6', 'RustPass Web Portal', 'Main web application for RustPass identity management'),
    ('d2e3f4a5-b6c7-4890-f1a2-b3c4d5e6f7a8', 'a1b2c3d4-e5f6-47a8-b9c0-d1e2f3a4b5c6', 'RustPass Mobile App', 'Native mobile application for iOS and Android'),
    ('e3f4a5b6-c7d8-4901-a2b3-c4d5e6f7a8b9', 'a1b2c3d4-e5f6-47a8-b9c0-d1e2f3a4b5c6', 'RustPass CLI Tool', 'Command-line interface for developer automation'),
    
    -- ACME Corp realm clients
    ('f4a5b6c7-d8e9-4012-b3c4-d5e6f7a8b9c0', 'f7e8d9c0-b1a2-4c3d-8e9f-0a1b2c3d4e5f', 'ACME Employee Portal', 'Internal employee management and HR system'),
    ('a5b6c7d8-e9f0-4123-c4d5-e6f7a8b9c0d1', 'f7e8d9c0-b1a2-4c3d-8e9f-0a1b2c3d4e5f', 'ACME Customer Dashboard', 'Customer-facing self-service portal'),
    ('b6c7d8e9-f0a1-4234-d5e6-f7a8b9c0d1e2', 'f7e8d9c0-b1a2-4c3d-8e9f-0a1b2c3d4e5f', 'ACME API Gateway', 'RESTful API gateway for third-party integrations'),
    
    -- Startup Inc realm clients
    ('c7d8e9f0-a1b2-4345-e6f7-a8b9c0d1e2f3', 'c4d5e6f7-a8b9-4001-b2c3-d4e5f6a7b8c9', 'Startup SaaS Platform', 'Multi-tenant SaaS application platform'),
    ('d8e9f0a1-b2c3-4456-f7a8-b9c0d1e2f3a4', 'c4d5e6f7-a8b9-4001-b2c3-d4e5f6a7b8c9', 'Startup Analytics Dashboard', 'Real-time analytics and reporting dashboard'),
    
    -- Financial Services realm clients
    ('e9f0a1b2-c3d4-4567-a8b9-c0d1e2f3a4b5', 'b8c9d0e1-f2a3-4567-89ab-cdef01234567', 'Banking Portal', 'Secure online banking platform'),
    ('f0a1b2c3-d4e5-4678-b9c0-d1e2f3a4b5c6', 'b8c9d0e1-f2a3-4567-89ab-cdef01234567', 'Investment Management', 'Portfolio management and trading platform'),
    
    -- Healthcare realm clients
    ('a1b2c3d4-e5f6-4789-c0d1-e2f3a4b5c6d7', 'd2e3f4a5-b6c7-4890-a1b2-c3d4e5f6a7b8', 'Patient Portal', 'HIPAA-compliant patient health records access'),
    ('b2c3d4e5-f6a7-4890-d1e2-f3a4b5c6d7e8', 'd2e3f4a5-b6c7-4890-a1b2-c3d4e5f6a7b8', 'Provider EHR System', 'Electronic health records management system');

-- ============================================================================
-- REDIRECT URLs: OAuth2 authorized redirect URIs
-- ============================================================================
INSERT INTO "redirect_url" (client_id, url)
VALUES
    -- RustPass Web Portal
    ('c1d2e3f4-a5b6-4789-e0f1-a2b3c4d5e6f7', 'https://portal.rustpass.io/auth/callback'),
    ('c1d2e3f4-a5b6-4789-e0f1-a2b3c4d5e6f7', 'https://portal.rustpass.io/oauth2/redirect'),
    ('c1d2e3f4-a5b6-4789-e0f1-a2b3c4d5e6f7', 'http://localhost:8080/auth/callback'),
    
    -- RustPass Mobile App
    ('d2e3f4a5-b6c7-4890-f1a2-b3c4d5e6f7a8', 'rustpass://oauth/callback'),
    ('d2e3f4a5-b6c7-4890-f1a2-b3c4d5e6f7a8', 'https://mobile.rustpass.io/callback'),
    
    -- RustPass CLI
    ('e3f4a5b6-c7d8-4901-a2b3-c4d5e6f7a8b9', 'http://localhost:9999/callback'),
    ('e3f4a5b6-c7d8-4901-a2b3-c4d5e6f7a8b9', 'http://127.0.0.1:9999/callback'),
    
    -- ACME Employee Portal
    ('f4a5b6c7-d8e9-4012-b3c4-d5e6f7a8b9c0', 'https://employees.acme-corp.com/auth/callback'),
    ('f4a5b6c7-d8e9-4012-b3c4-d5e6f7a8b9c0', 'https://employees.acme-corp.com/sso/redirect'),
    
    -- ACME Customer Dashboard
    ('a5b6c7d8-e9f0-4123-c4d5-e6f7a8b9c0d1', 'https://customers.acme-corp.com/login/callback'),
    ('a5b6c7d8-e9f0-4123-c4d5-e6f7a8b9c0d1', 'https://customers.acme-corp.com/oauth/return'),
    
    -- ACME API Gateway
    ('b6c7d8e9-f0a1-4234-d5e6-f7a8b9c0d1e2', 'https://api.acme-corp.com/oauth2/callback'),
    
    -- Startup SaaS Platform
    ('c7d8e9f0-a1b2-4345-e6f7-a8b9c0d1e2f3', 'https://app.startup-inc.io/auth/callback'),
    ('c7d8e9f0-a1b2-4345-e6f7-a8b9c0d1e2f3', 'https://*.startup-inc.io/callback'),
    
    -- Startup Analytics Dashboard
    ('d8e9f0a1-b2c3-4456-f7a8-b9c0d1e2f3a4', 'https://analytics.startup-inc.io/oauth/callback'),
    
    -- Banking Portal
    ('e9f0a1b2-c3d4-4567-a8b9-c0d1e2f3a4b5', 'https://secure.banking-portal.com/auth/return'),
    ('e9f0a1b2-c3d4-4567-a8b9-c0d1e2f3a4b5', 'https://secure.banking-portal.com/login/success'),
    
    -- Investment Management
    ('f0a1b2c3-d4e5-4678-b9c0-d1e2f3a4b5c6', 'https://invest.financial-services.com/callback'),
    
    -- Patient Portal
    ('a1b2c3d4-e5f6-4789-c0d1-e2f3a4b5c6d7', 'https://patients.healthcare-portal.org/auth/callback'),
    
    -- Provider EHR System
    ('b2c3d4e5-f6a7-4890-d1e2-f3a4b5c6d7e8', 'https://ehr.healthcare-portal.org/sso/return');

-- ============================================================================
-- ORIGIN URLs: CORS allowed origins
-- ============================================================================
INSERT INTO "origin_url" (client_id, url)
VALUES
    -- RustPass Web Portal
    ('c1d2e3f4-a5b6-4789-e0f1-a2b3c4d5e6f7', 'https://portal.rustpass.io'),
    ('c1d2e3f4-a5b6-4789-e0f1-a2b3c4d5e6f7', 'http://localhost:8080'),
    ('c1d2e3f4-a5b6-4789-e0f1-a2b3c4d5e6f7', 'http://localhost:3000'),
    
    -- RustPass Mobile App
    ('d2e3f4a5-b6c7-4890-f1a2-b3c4d5e6f7a8', 'https://mobile.rustpass.io'),
    ('d2e3f4a5-b6c7-4890-f1a2-b3c4d5e6f7a8', 'capacitor://localhost'),
    
    -- ACME Employee Portal
    ('f4a5b6c7-d8e9-4012-b3c4-d5e6f7a8b9c0', 'https://employees.acme-corp.com'),
    ('f4a5b6c7-d8e9-4012-b3c4-d5e6f7a8b9c0', 'https://intranet.acme-corp.com'),
    
    -- ACME Customer Dashboard
    ('a5b6c7d8-e9f0-4123-c4d5-e6f7a8b9c0d1', 'https://customers.acme-corp.com'),
    ('a5b6c7d8-e9f0-4123-c4d5-e6f7a8b9c0d1', 'https://www.acme-corp.com'),
    
    -- ACME API Gateway
    ('b6c7d8e9-f0a1-4234-d5e6-f7a8b9c0d1e2', 'https://api.acme-corp.com'),
    
    -- Startup SaaS Platform
    ('c7d8e9f0-a1b2-4345-e6f7-a8b9c0d1e2f3', 'https://app.startup-inc.io'),
    ('c7d8e9f0-a1b2-4345-e6f7-a8b9c0d1e2f3', 'https://staging.startup-inc.io'),
    
    -- Startup Analytics Dashboard
    ('d8e9f0a1-b2c3-4456-f7a8-b9c0d1e2f3a4', 'https://analytics.startup-inc.io'),
    
    -- Banking Portal
    ('e9f0a1b2-c3d4-4567-a8b9-c0d1e2f3a4b5', 'https://secure.banking-portal.com'),
    
    -- Investment Management
    ('f0a1b2c3-d4e5-4678-b9c0-d1e2f3a4b5c6', 'https://invest.financial-services.com'),
    
    -- Patient Portal
    ('a1b2c3d4-e5f6-4789-c0d1-e2f3a4b5c6d7', 'https://patients.healthcare-portal.org'),
    
    -- Provider EHR System
    ('b2c3d4e5-f6a7-4890-d1e2-f3a4b5c6d7e8', 'https://ehr.healthcare-portal.org');

-- ============================================================================
-- USERS: End-users across all realms
-- Password for all: "password123" (hashed with argon2id)
-- ============================================================================
INSERT INTO "user" (id, realm_id, created_by, email, password_hash, first_name, last_name)
VALUES
    -- RustPass realm users
    ('c3d4e5f6-a7b8-4901-f2a3-b4c5d6e7f8a9', 'a1b2c3d4-e5f6-47a8-b9c0-d1e2f3a4b5c6', 'f3a4b5c6-d7e8-4901-c2d3-e4f5a6b7c8d9', 'john.doe@rustpass.io', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'John', 'Doe'),
    ('d4e5f6a7-b8c9-4012-a3b4-c5d6e7f8a9b0', 'a1b2c3d4-e5f6-47a8-b9c0-d1e2f3a4b5c6', 'f3a4b5c6-d7e8-4901-c2d3-e4f5a6b7c8d9', 'jane.smith@rustpass.io', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Jane', 'Smith'),
    ('e5f6a7b8-c9d0-4123-b4c5-d6e7f8a9b0c1', 'a1b2c3d4-e5f6-47a8-b9c0-d1e2f3a4b5c6', 'f3a4b5c6-d7e8-4901-c2d3-e4f5a6b7c8d9', 'mike.wilson@rustpass.io', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Mike', 'Wilson'),
    ('f6a7b8c9-d0e1-4234-c5d6-e7f8a9b0c1d2', 'a1b2c3d4-e5f6-47a8-b9c0-d1e2f3a4b5c6', 'f3a4b5c6-d7e8-4901-c2d3-e4f5a6b7c8d9', 'sarah.brown@rustpass.io', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Sarah', 'Brown'),
    ('a7b8c9d0-e1f2-4345-d6e7-f8a9b0c1d2e3', 'a1b2c3d4-e5f6-47a8-b9c0-d1e2f3a4b5c6', 'f3a4b5c6-d7e8-4901-c2d3-e4f5a6b7c8d9', 'david.lee@rustpass.io', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'David', 'Lee'),
    
    -- ACME Corp realm users
    ('b8c9d0e1-f2a3-4456-e7f8-a9b0c1d2e3f4', 'f7e8d9c0-b1a2-4c3d-8e9f-0a1b2c3d4e5f', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0', 'emily.garcia@acme-corp.com', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Emily', 'Garcia'),
    ('c9d0e1f2-a3b4-4567-f8a9-b0c1d2e3f4a5', 'f7e8d9c0-b1a2-4c3d-8e9f-0a1b2c3d4e5f', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0', 'robert.miller@acme-corp.com', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Robert', 'Miller'),
    ('d0e1f2a3-b4c5-4678-a9b0-c1d2e3f4a5b6', 'f7e8d9c0-b1a2-4c3d-8e9f-0a1b2c3d4e5f', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0', 'jessica.davis@acme-corp.com', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Jessica', 'Davis'),
    ('e1f2a3b4-c5d6-4789-b0c1-d2e3f4a5b6c7', 'f7e8d9c0-b1a2-4c3d-8e9f-0a1b2c3d4e5f', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0', 'william.moore@acme-corp.com', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'William', 'Moore'),
    ('f2a3b4c5-d6e7-4890-c1d2-e3f4a5b6c7d8', 'f7e8d9c0-b1a2-4c3d-8e9f-0a1b2c3d4e5f', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0', 'linda.taylor@acme-corp.com', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Linda', 'Taylor'),
    ('a3b4c5d6-e7f8-4901-d2e3-f4a5b6c7d8e9', 'f7e8d9c0-b1a2-4c3d-8e9f-0a1b2c3d4e5f', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0', 'james.anderson@acme-corp.com', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'James', 'Anderson'),
    ('b4c5d6e7-f8a9-4012-e3f4-a5b6c7d8e9f0', 'f7e8d9c0-b1a2-4c3d-8e9f-0a1b2c3d4e5f', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0', 'maria.thomas@acme-corp.com', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Maria', 'Thomas'),
    
    -- Startup Inc realm users
    ('c5d6e7f8-a9b0-4123-f4a5-b6c7d8e9f0a1', 'c4d5e6f7-a8b9-4001-b2c3-d4e5f6a7b8c9', 'c5d6e7f8-a9b0-4123-e4f5-a6b7c8d9e0f1', 'alex.nguyen@startup-inc.io', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Alex', 'Nguyen'),
    ('d6e7f8a9-b0c1-4234-a5b6-c7d8e9f0a1b2', 'c4d5e6f7-a8b9-4001-b2c3-d4e5f6a7b8c9', 'c5d6e7f8-a9b0-4123-e4f5-a6b7c8d9e0f1', 'olivia.jackson@startup-inc.io', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Olivia', 'Jackson'),
    ('e7f8a9b0-c1d2-4345-b6c7-d8e9f0a1b2c3', 'c4d5e6f7-a8b9-4001-b2c3-d4e5f6a7b8c9', 'c5d6e7f8-a9b0-4123-e4f5-a6b7c8d9e0f1', 'daniel.white@startup-inc.io', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Daniel', 'White'),
    ('f8a9b0c1-d2e3-4456-c7d8-e9f0a1b2c3d4', 'c4d5e6f7-a8b9-4001-b2c3-d4e5f6a7b8c9', 'c5d6e7f8-a9b0-4123-e4f5-a6b7c8d9e0f1', 'sophia.harris@startup-inc.io', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Sophia', 'Harris'),
    
    -- Financial Services realm users
    ('a9b0c1d2-e3f4-4567-d8e9-f0a1b2c3d4e5', 'b8c9d0e1-f2a3-4567-89ab-cdef01234567', 'd6e7f8a9-b0c1-4234-f5a6-b7c8d9e0f1a2', 'christopher.martin@financial-services.com', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Christopher', 'Martin'),
    ('b0c1d2e3-f4a5-4678-e9f0-a1b2c3d4e5f6', 'b8c9d0e1-f2a3-4567-89ab-cdef01234567', 'd6e7f8a9-b0c1-4234-f5a6-b7c8d9e0f1a2', 'amanda.thompson@financial-services.com', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Amanda', 'Thompson'),
    ('c1d2e3f4-a5b6-4789-f0a1-b2c3d4e5f6a7', 'b8c9d0e1-f2a3-4567-89ab-cdef01234567', 'd6e7f8a9-b0c1-4234-f5a6-b7c8d9e0f1a2', 'matthew.garcia@financial-services.com', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Matthew', 'Garcia'),
    
    -- Healthcare realm users
    ('d2e3f4a5-b6c7-4890-a1b2-c3d4e5f6a7b8', 'd2e3f4a5-b6c7-4890-a1b2-c3d4e5f6a7b8', 'e7f8a9b0-c1d2-4345-a6b7-c8d9e0f1a2b3', 'dr.jennifer.rodriguez@healthcare-portal.org', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Jennifer', 'Rodriguez'),
    ('e3f4a5b6-c7d8-4901-b2c3-d4e5f6a7b8c9', 'd2e3f4a5-b6c7-4890-a1b2-c3d4e5f6a7b8', 'e7f8a9b0-c1d2-4345-a6b7-c8d9e0f1a2b3', 'dr.michael.martinez@healthcare-portal.org', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Michael', 'Martinez'),
    ('f4a5b6c7-d8e9-4012-c3d4-e5f6a7b8c9d0', 'd2e3f4a5-b6c7-4890-a1b2-c3d4e5f6a7b8', 'e7f8a9b0-c1d2-4345-a6b7-c8d9e0f1a2b3', 'nurse.elizabeth.hernandez@healthcare-portal.org', '$argon2id$v=19$m=19456,t=2,p=1$0Ql3by7Rg7U3aCZSvSdbDA$KGS/TYZkkyVjaSvlqIIYLGeEvHbyyuaXg1TxE3uqV8c', 'Elizabeth', 'Hernandez');

-- ============================================================================
-- PERMISSIONS: Fine-grained access control
-- ============================================================================
INSERT INTO "permission" (id, realm_id, client_id, name, description, created_by)
VALUES
    -- RustPass Web Portal permissions
    ('c1a2b3c4-d5e6-47f8-a9b0-c1d2e3f4a5b6', 'a1b2c3d4-e5f6-47a8-b9c0-d1e2f3a4b5c6', 'c1d2e3f4-a5b6-4789-e0f1-a2b3c4d5e6f7', 'user:read', 'Read user information and profiles', 'f3a4b5c6-d7e8-4901-c2d3-e4f5a6b7c8d9'),
    ('d2b3c4d5-e6f7-48a9-b0c1-d2e3f4a5b6c7', 'a1b2c3d4-e5f6-47a8-b9c0-d1e2f3a4b5c6', 'c1d2e3f4-a5b6-4789-e0f1-a2b3c4d5e6f7', 'user:write', 'Create and update user accounts', 'f3a4b5c6-d7e8-4901-c2d3-e4f5a6b7c8d9'),
    ('e3c4d5e6-f7a8-49b0-c1d2-e3f4a5b6c7d8', 'a1b2c3d4-e5f6-47a8-b9c0-d1e2f3a4b5c6', 'c1d2e3f4-a5b6-4789-e0f1-a2b3c4d5e6f7', 'user:delete', 'Delete user accounts', 'f3a4b5c6-d7e8-4901-c2d3-e4f5a6b7c8d9'),
    ('f4d5e6f7-a8b9-40c1-d2e3-f4a5b6c7d8e9', 'a1b2c3d4-e5f6-47a8-b9c0-d1e2f3a4b5c6', 'c1d2e3f4-a5b6-4789-e0f1-a2b3c4d5e6f7', 'client:manage', 'Manage OAuth2 clients', 'f3a4b5c6-d7e8-4901-c2d3-e4f5a6b7c8d9'),
    ('b6f7a8b9-c0d1-42e3-f4a5-b6c7d8e9f0a1', 'a1b2c3d4-e5f6-47a8-b9c0-d1e2f3a4b5c6', 'c1d2e3f4-a5b6-4789-e0f1-a2b3c4d5e6f7', 'audit:read', 'View audit logs and system events', 'f3a4b5c6-d7e8-4901-c2d3-e4f5a6b7c8d9'),
    
    -- RustPass Mobile App permissions
    ('c7a8b9c0-d1e2-43f4-a5b6-c7d8e9f0a1b2', 'a1b2c3d4-e5f6-47a8-b9c0-d1e2f3a4b5c6', 'd2e3f4a5-b6c7-4890-f1a2-b3c4d5e6f7a8', 'profile:read', 'Read own profile information', 'f3a4b5c6-d7e8-4901-c2d3-e4f5a6b7c8d9'),
    ('d8b9c0d1-e2f3-44a5-b6c7-d8e9f0a1b2c3', 'a1b2c3d4-e5f6-47a8-b9c0-d1e2f3a4b5c6', 'd2e3f4a5-b6c7-4890-f1a2-b3c4d5e6f7a8', 'profile:update', 'Update own profile information', 'f3a4b5c6-d7e8-4901-c2d3-e4f5a6b7c8d9'),
    ('e9c0d1e2-f3a4-45b6-c7d8-e9f0a1b2c3d4', 'a1b2c3d4-e5f6-47a8-b9c0-d1e2f3a4b5c6', 'd2e3f4a5-b6c7-4890-f1a2-b3c4d5e6f7a8', 'notification:manage', 'Manage notification preferences', 'f3a4b5c6-d7e8-4901-c2d3-e4f5a6b7c8d9'),
    
    -- ACME Employee Portal permissions
    ('f0d1e2f3-a4b5-46c7-d8e9-f0a1b2c3d4e5', 'f7e8d9c0-b1a2-4c3d-8e9f-0a1b2c3d4e5f', 'f4a5b6c7-d8e9-4012-b3c4-d5e6f7a8b9c0', 'employee:read', 'View employee directory', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0'),
    ('a1e2f3a4-b5c6-47d8-e9f0-a1b2c3d4e5f6', 'f7e8d9c0-b1a2-4c3d-8e9f-0a1b2c3d4e5f', 'f4a5b6c7-d8e9-4012-b3c4-d5e6f7a8b9c0', 'employee:manage', 'Manage employee records', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0'),
    ('b2f3a4b5-c6d7-48e9-f0a1-b2c3d4e5f6a7', 'f7e8d9c0-b1a2-4c3d-8e9f-0a1b2c3d4e5f', 'f4a5b6c7-d8e9-4012-b3c4-d5e6f7a8b9c0', 'hr:manage', 'Manage HR processes and workflows', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0'),
    ('c3a4b5c6-d7e8-49f0-a1b2-c3d4e5f6a7b8', 'f7e8d9c0-b1a2-4c3d-8e9f-0a1b2c3d4e5f', 'f4a5b6c7-d8e9-4012-b3c4-d5e6f7a8b9c0', 'payroll:access', 'Access payroll information', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0'),
    
    -- ACME Customer Dashboard permissions
    ('d4b5c6d7-e8f9-40a1-b2c3-d4e5f6a7b8c9', 'f7e8d9c0-b1a2-4c3d-8e9f-0a1b2c3d4e5f', 'a5b6c7d8-e9f0-4123-c4d5-e6f7a8b9c0d1', 'order:read', 'View order history', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0'),
    ('e5c6d7e8-f9a0-41b2-c3d4-e5f6a7b8c9d0', 'f7e8d9c0-b1a2-4c3d-8e9f-0a1b2c3d4e5f', 'a5b6c7d8-e9f0-4123-c4d5-e6f7a8b9c0d1', 'order:create', 'Place new orders', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0'),
    ('f6d7e8f9-a0b1-42c3-d4e5-f6a7b8c9d0e1', 'f7e8d9c0-b1a2-4c3d-8e9f-0a1b2c3d4e5f', 'a5b6c7d8-e9f0-4123-c4d5-e6f7a8b9c0d1', 'support:create', 'Create support tickets', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0'),
    
    -- ACME API Gateway permissions
    ('a7e8f9a0-b1c2-43d4-e5f6-a7b8c9d0e1f2', 'f7e8d9c0-b1a2-4c3d-8e9f-0a1b2c3d4e5f', 'b6c7d8e9-f0a1-4234-d5e6-f7a8b9c0d1e2', 'api:read', 'Read API resources', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0'),
    ('b8f9a0b1-c2d3-44e5-f6a7-b8c9d0e1f2a3', 'f7e8d9c0-b1a2-4c3d-8e9f-0a1b2c3d4e5f', 'b6c7d8e9-f0a1-4234-d5e6-f7a8b9c0d1e2', 'api:write', 'Write API resources', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0'),
    ('c9a0b1c2-d3e4-45f6-a7b8-c9d0e1f2a3b4', 'f7e8d9c0-b1a2-4c3d-8e9f-0a1b2c3d4e5f', 'b6c7d8e9-f0a1-4234-d5e6-f7a8b9c0d1e2', 'api:admin', 'Administrative API access', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0'),
    
    -- Startup SaaS Platform permissions
    ('d0b1c2d3-e4f5-46a7-b8c9-d0e1f2a3b4c5', 'c4d5e6f7-a8b9-4001-b2c3-d4e5f6a7b8c9', 'c7d8e9f0-a1b2-4345-e6f7-a8b9c0d1e2f3', 'workspace:read', 'View workspace content', 'c5d6e7f8-a9b0-4123-e4f5-a6b7c8d9e0f1'),
    ('e1c2d3e4-f5a6-47b8-c9d0-e1f2a3b4c5d6', 'c4d5e6f7-a8b9-4001-b2c3-d4e5f6a7b8c9', 'c7d8e9f0-a1b2-4345-e6f7-a8b9c0d1e2f3', 'workspace:write', 'Edit workspace content', 'c5d6e7f8-a9b0-4123-e4f5-a6b7c8d9e0f1'),
    ('f2d3e4f5-a6b7-48c9-d0e1-f2a3b4c5d6e7', 'c4d5e6f7-a8b9-4001-b2c3-d4e5f6a7b8c9', 'c7d8e9f0-a1b2-4345-e6f7-a8b9c0d1e2f3', 'workspace:admin', 'Administer workspace settings', 'c5d6e7f8-a9b0-4123-e4f5-a6b7c8d9e0f1'),
    ('a3e4f5a6-b7c8-49d0-e1f2-a3b4c5d6e7f8', 'c4d5e6f7-a8b9-4001-b2c3-d4e5f6a7b8c9', 'c7d8e9f0-a1b2-4345-e6f7-a8b9c0d1e2f3', 'billing:manage', 'Manage billing and subscriptions', 'c5d6e7f8-a9b0-4123-e4f5-a6b7c8d9e0f1'),
    
    -- Startup Analytics permissions
    ('b4f5a6b7-c8d9-40e1-f2a3-b4c5d6e7f8a9', 'c4d5e6f7-a8b9-4001-b2c3-d4e5f6a7b8c9', 'd8e9f0a1-b2c3-4456-f7a8-b9c0d1e2f3a4', 'analytics:view', 'View analytics dashboards', 'c5d6e7f8-a9b0-4123-e4f5-a6b7c8d9e0f1'),
    ('c5a6b7c8-d9e0-41f2-a3b4-c5d6e7f8a9b0', 'c4d5e6f7-a8b9-4001-b2c3-d4e5f6a7b8c9', 'd8e9f0a1-b2c3-4456-f7a8-b9c0d1e2f3a4', 'analytics:export', 'Export analytics data', 'c5d6e7f8-a9b0-4123-e4f5-a6b7c8d9e0f1'),
    
    -- Banking Portal permissions
    ('d6b7c8d9-e0f1-42a3-b4c5-d6e7f8a9b0c1', 'b8c9d0e1-f2a3-4567-89ab-cdef01234567', 'e9f0a1b2-c3d4-4567-a8b9-c0d1e2f3a4b5', 'account:read', 'View account balances and transactions', 'd6e7f8a9-b0c1-4234-f5a6-b7c8d9e0f1a2'),
    ('e7c8d9e0-f1a2-43b4-c5d6-e7f8a9b0c1d2', 'b8c9d0e1-f2a3-4567-89ab-cdef01234567', 'e9f0a1b2-c3d4-4567-a8b9-c0d1e2f3a4b5', 'transfer:create', 'Initiate fund transfers', 'd6e7f8a9-b0c1-4234-f5a6-b7c8d9e0f1a2'),
    ('f8d9e0f1-a2b3-44c5-d6e7-f8a9b0c1d2e3', 'b8c9d0e1-f2a3-4567-89ab-cdef01234567', 'e9f0a1b2-c3d4-4567-a8b9-c0d1e2f3a4b5', 'loan:apply', 'Apply for loans and credit', 'd6e7f8a9-b0c1-4234-f5a6-b7c8d9e0f1a2'),
    
    -- Investment Management permissions
    ('a9e0f1a2-b3c4-45d6-e7f8-a9b0c1d2e3f4', 'b8c9d0e1-f2a3-4567-89ab-cdef01234567', 'f0a1b2c3-d4e5-4678-b9c0-d1e2f3a4b5c6', 'portfolio:read', 'View investment portfolio', 'd6e7f8a9-b0c1-4234-f5a6-b7c8d9e0f1a2'),
    ('b0f1a2b3-c4d5-46e7-f8a9-b0c1d2e3f4a5', 'b8c9d0e1-f2a3-4567-89ab-cdef01234567', 'f0a1b2c3-d4e5-4678-b9c0-d1e2f3a4b5c6', 'trade:execute', 'Execute trades and orders', 'd6e7f8a9-b0c1-4234-f5a6-b7c8d9e0f1a2');

    -- Patient Portal permissions

    -- Provider EHR permissions

-- ============================================================================
-- USER PERMISSIONS: Assign permissions to users
-- Demonstrates realistic permission assignments across realms
-- ============================================================================
INSERT INTO "user_permission" (user_id, permission_id, created_by)
VALUES
    -- John Doe (RustPass) - Power user with multiple permissions
    ('c3d4e5f6-a7b8-4901-f2a3-b4c5d6e7f8a9', 'c7a8b9c0-d1e2-43f4-a5b6-c7d8e9f0a1b2', 'f3a4b5c6-d7e8-4901-c2d3-e4f5a6b7c8d9'),
    ('c3d4e5f6-a7b8-4901-f2a3-b4c5d6e7f8a9', 'd8b9c0d1-e2f3-44a5-b6c7-d8e9f0a1b2c3', 'f3a4b5c6-d7e8-4901-c2d3-e4f5a6b7c8d9'),
    
    -- Jane Smith (RustPass) - Standard user
    ('d4e5f6a7-b8c9-4012-a3b4-c5d6e7f8a9b0', 'c7a8b9c0-d1e2-43f4-a5b6-c7d8e9f0a1b2', 'f3a4b5c6-d7e8-4901-c2d3-e4f5a6b7c8d9'),
    ('d4e5f6a7-b8c9-4012-a3b4-c5d6e7f8a9b0', 'd8b9c0d1-e2f3-44a5-b6c7-d8e9f0a1b2c3', 'f3a4b5c6-d7e8-4901-c2d3-e4f5a6b7c8d9'),
    
    -- Mike Wilson (RustPass) - Read-only auditor
    ('e5f6a7b8-c9d0-4123-b4c5-d6e7f8a9b0c1', 'b6f7a8b9-c0d1-42e3-f4a5-b6c7d8e9f0a1', 'f3a4b5c6-d7e8-4901-c2d3-e4f5a6b7c8d9'),
    ('e5f6a7b8-c9d0-4123-b4c5-d6e7f8a9b0c1', 'c7a8b9c0-d1e2-43f4-a5b6-c7d8e9f0a1b2', 'f3a4b5c6-d7e8-4901-c2d3-e4f5a6b7c8d9'),
    
    -- Sarah Brown (RustPass) - Limited mobile user
    ('f6a7b8c9-d0e1-4234-c5d6-e7f8a9b0c1d2', 'c7a8b9c0-d1e2-43f4-a5b6-c7d8e9f0a1b2', 'f3a4b5c6-d7e8-4901-c2d3-e4f5a6b7c8d9'),
    ('f6a7b8c9-d0e1-4234-c5d6-e7f8a9b0c1d2', 'd8b9c0d1-e2f3-44a5-b6c7-d8e9f0a1b2c3', 'f3a4b5c6-d7e8-4901-c2d3-e4f5a6b7c8d9'),
    ('f6a7b8c9-d0e1-4234-c5d6-e7f8a9b0c1d2', 'e9c0d1e2-f3a4-45b6-c7d8-e9f0a1b2c3d4', 'f3a4b5c6-d7e8-4901-c2d3-e4f5a6b7c8d9'),
    
    -- David Lee (RustPass) - Developer with elevated access
    ('a7b8c9d0-e1f2-4345-d6e7-f8a9b0c1d2e3', 'e3c4d5e6-f7a8-49b0-c1d2-e3f4a5b6c7d8', 'f3a4b5c6-d7e8-4901-c2d3-e4f5a6b7c8d9'),

    -- Emily Garcia (ACME) - HR Manager
    ('b8c9d0e1-f2a3-4456-e7f8-a9b0c1d2e3f4', 'f0d1e2f3-a4b5-46c7-d8e9-f0a1b2c3d4e5', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0'),
    ('b8c9d0e1-f2a3-4456-e7f8-a9b0c1d2e3f4', 'a1e2f3a4-b5c6-47d8-e9f0-a1b2c3d4e5f6', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0'),
    ('b8c9d0e1-f2a3-4456-e7f8-a9b0c1d2e3f4', 'b2f3a4b5-c6d7-48e9-f0a1-b2c3d4e5f6a7', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0'),
    ('b8c9d0e1-f2a3-4456-e7f8-a9b0c1d2e3f4', 'c3a4b5c6-d7e8-49f0-a1b2-c3d4e5f6a7b8', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0'),
    
    -- Robert Miller (ACME) - Regular employee
    ('c9d0e1f2-a3b4-4567-f8a9-b0c1d2e3f4a5', 'f0d1e2f3-a4b5-46c7-d8e9-f0a1b2c3d4e5', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0'),
    
    -- Jessica Davis (ACME) - Customer service rep
    ('d0e1f2a3-b4c5-4678-a9b0-c1d2e3f4a5b6', 'd4b5c6d7-e8f9-40a1-b2c3-d4e5f6a7b8c9', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0'),
    ('d0e1f2a3-b4c5-4678-a9b0-c1d2e3f4a5b6', 'e5c6d7e8-f9a0-41b2-c3d4-e5f6a7b8c9d0', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0'),
    ('d0e1f2a3-b4c5-4678-a9b0-c1d2e3f4a5b6', 'f6d7e8f9-a0b1-42c3-d4e5-f6a7b8c9d0e1', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0'),
    
    -- William Moore (ACME) - API Developer
    ('e1f2a3b4-c5d6-4789-b0c1-d2e3f4a5b6c7', 'a7e8f9a0-b1c2-43d4-e5f6-a7b8c9d0e1f2', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0'),
    ('e1f2a3b4-c5d6-4789-b0c1-d2e3f4a5b6c7', 'b8f9a0b1-c2d3-44e5-f6a7-b8c9d0e1f2a3', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0'),
    ('e1f2a3b4-c5d6-4789-b0c1-d2e3f4a5b6c7', 'c9a0b1c2-d3e4-45f6-a7b8-c9d0e1f2a3b4', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0'),
    
    -- Linda Taylor (ACME) - Sales team member
    ('f2a3b4c5-d6e7-4890-c1d2-e3f4a5b6c7d8', 'd4b5c6d7-e8f9-40a1-b2c3-d4e5f6a7b8c9', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0'),
    
    -- James Anderson (ACME) - Support specialist
    ('a3b4c5d6-e7f8-4901-d2e3-f4a5b6c7d8e9', 'f6d7e8f9-a0b1-42c3-d4e5-f6a7b8c9d0e1', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0'),
    
    -- Maria Thomas (ACME) - Marketing
    ('b4c5d6e7-f8a9-4012-e3f4-a5b6c7d8e9f0', 'd4b5c6d7-e8f9-40a1-b2c3-d4e5f6a7b8c9', 'b4c5d6e7-f8a9-4012-d3e4-f5a6b7c8d9e0'),
    
    -- Alex Nguyen (Startup) - Workspace admin
    ('c5d6e7f8-a9b0-4123-f4a5-b6c7d8e9f0a1', 'd0b1c2d3-e4f5-46a7-b8c9-d0e1f2a3b4c5', 'c5d6e7f8-a9b0-4123-e4f5-a6b7c8d9e0f1'),
    ('c5d6e7f8-a9b0-4123-f4a5-b6c7d8e9f0a1', 'e1c2d3e4-f5a6-47b8-c9d0-e1f2a3b4c5d6', 'c5d6e7f8-a9b0-4123-e4f5-a6b7c8d9e0f1'),
    ('c5d6e7f8-a9b0-4123-f4a5-b6c7d8e9f0a1', 'f2d3e4f5-a6b7-48c9-d0e1-f2a3b4c5d6e7', 'c5d6e7f8-a9b0-4123-e4f5-a6b7c8d9e0f1'),
    ('c5d6e7f8-a9b0-4123-f4a5-b6c7d8e9f0a1', 'a3e4f5a6-b7c8-49d0-e1f2-a3b4c5d6e7f8', 'c5d6e7f8-a9b0-4123-e4f5-a6b7c8d9e0f1'),
    ('c5d6e7f8-a9b0-4123-f4a5-b6c7d8e9f0a1', 'b4f5a6b7-c8d9-40e1-f2a3-b4c5d6e7f8a9', 'c5d6e7f8-a9b0-4123-e4f5-a6b7c8d9e0f1'),
    ('c5d6e7f8-a9b0-4123-f4a5-b6c7d8e9f0a1', 'c5a6b7c8-d9e0-41f2-a3b4-c5d6e7f8a9b0', 'c5d6e7f8-a9b0-4123-e4f5-a6b7c8d9e0f1'),
    
    -- Olivia Jackson (Startup) - Content editor
    ('d6e7f8a9-b0c1-4234-a5b6-c7d8e9f0a1b2', 'd0b1c2d3-e4f5-46a7-b8c9-d0e1f2a3b4c5', 'c5d6e7f8-a9b0-4123-e4f5-a6b7c8d9e0f1'),
    ('d6e7f8a9-b0c1-4234-a5b6-c7d8e9f0a1b2', 'e1c2d3e4-f5a6-47b8-c9d0-e1f2a3b4c5d6', 'c5d6e7f8-a9b0-4123-e4f5-a6b7c8d9e0f1'),
    ('d6e7f8a9-b0c1-4234-a5b6-c7d8e9f0a1b2', 'b4f5a6b7-c8d9-40e1-f2a3-b4c5d6e7f8a9', 'c5d6e7f8-a9b0-4123-e4f5-a6b7c8d9e0f1'),
    
    -- Daniel White (Startup) - Billing manager
    ('e7f8a9b0-c1d2-4345-b6c7-d8e9f0a1b2c3', 'a3e4f5a6-b7c8-49d0-e1f2-a3b4c5d6e7f8', 'c5d6e7f8-a9b0-4123-e4f5-a6b7c8d9e0f1'),
    ('e7f8a9b0-c1d2-4345-b6c7-d8e9f0a1b2c3', 'd0b1c2d3-e4f5-46a7-b8c9-d0e1f2a3b4c5', 'c5d6e7f8-a9b0-4123-e4f5-a6b7c8d9e0f1'),
    
    -- Sophia Harris (Startup) - Analytics viewer
    ('f8a9b0c1-d2e3-4456-c7d8-e9f0a1b2c3d4', 'b4f5a6b7-c8d9-40e1-f2a3-b4c5d6e7f8a9', 'c5d6e7f8-a9b0-4123-e4f5-a6b7c8d9e0f1'),
    ('f8a9b0c1-d2e3-4456-c7d8-e9f0a1b2c3d4', 'c5a6b7c8-d9e0-41f2-a3b4-c5d6e7f8a9b0', 'c5d6e7f8-a9b0-4123-e4f5-a6b7c8d9e0f1'),
    
    -- Christopher Martin (Financial) - Banking user
    ('a9b0c1d2-e3f4-4567-d8e9-f0a1b2c3d4e5', 'd6b7c8d9-e0f1-42a3-b4c5-d6e7f8a9b0c1', 'd6e7f8a9-b0c1-4234-f5a6-b7c8d9e0f1a2'),
    ('a9b0c1d2-e3f4-4567-d8e9-f0a1b2c3d4e5', 'e7c8d9e0-f1a2-43b4-c5d6-e7f8a9b0c1d2', 'd6e7f8a9-b0c1-4234-f5a6-b7c8d9e0f1a2'),
    
    -- Amanda Thompson (Financial) - Investment advisor
    ('b0c1d2e3-f4a5-4678-e9f0-a1b2c3d4e5f6', 'a9e0f1a2-b3c4-45d6-e7f8-a9b0c1d2e3f4', 'd6e7f8a9-b0c1-4234-f5a6-b7c8d9e0f1a2'),
    ('b0c1d2e3-f4a5-4678-e9f0-a1b2c3d4e5f6', 'b0f1a2b3-c4d5-46e7-f8a9-b0c1d2e3f4a5', 'd6e7f8a9-b0c1-4234-f5a6-b7c8d9e0f1a2'),

    -- Matthew Garcia (Financial) - Loan officer
    ('c1d2e3f4-a5b6-4789-f0a1-b2c3d4e5f6a7', 'd6b7c8d9-e0f1-42a3-b4c5-d6e7f8a9b0c1', 'd6e7f8a9-b0c1-4234-f5a6-b7c8d9e0f1a2'),
    ('c1d2e3f4-a5b6-4789-f0a1-b2c3d4e5f6a7', 'f8d9e0f1-a2b3-44c5-d6e7-f8a9b0c1d2e3', 'd6e7f8a9-b0c1-4234-f5a6-b7c8d9e0f1a2'),
    
    -- Dr. Jennifer Rodriguez (Healthcare) - Physician with full EHR access
    ('d2e3f4a5-b6c7-4890-a1b2-c3d4e5f6a7b8', 'b6f7a8b9-c0d1-42e3-f4a5-b6c7d8e9f0a1', 'e7f8a9b0-c1d2-4345-a6b7-c8d9e0f1a2b3'),
    ('d2e3f4a5-b6c7-4890-a1b2-c3d4e5f6a7b8', 'c7a8b9c0-d1e2-43f4-a5b6-c7d8e9f0a1b2', 'e7f8a9b0-c1d2-4345-a6b7-c8d9e0f1a2b3'),

    -- Dr. Michael Martinez (Healthcare) - Specialist
    ('e3f4a5b6-c7d8-4901-b2c3-d4e5f6a7b8c9', 'b6f7a8b9-c0d1-42e3-f4a5-b6c7d8e9f0a1', 'e7f8a9b0-c1d2-4345-a6b7-c8d9e0f1a2b3'),
    ('e3f4a5b6-c7d8-4901-b2c3-d4e5f6a7b8c9', 'c7a8b9c0-d1e2-43f4-a5b6-c7d8e9f0a1b2', 'e7f8a9b0-c1d2-4345-a6b7-c8d9e0f1a2b3'),
    
    -- Nurse Elizabeth Hernandez (Healthcare) - Limited patient access
    ('f4a5b6c7-d8e9-4012-c3d4-e5f6a7b8c9d0', 'e3c4d5e6-f7a8-49b0-c1d2-e3f4a5b6c7d8', 'e7f8a9b0-c1d2-4345-a6b7-c8d9e0f1a2b3');
