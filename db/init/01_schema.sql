create schema if not exists "main";

SET search_path TO "main", public;

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

create table if not exists "realm"
(
    id          uuid not null default uuid_generate_v4() primary key,

    created_at  timestamp    not null default current_timestamp,

    name        varchar(255) not null unique,
    description text         not null default ''
);

create table if not exists "role"
(
    id          int8 primary key,
    name        varchar(255) not null,
    description text         not null default ''
);

create table if not exists "user"
(
    id            uuid not null default uuid_generate_v4() primary key,

    realm_id      uuid         references "realm" (id) on delete cascade,
    role_id       int8         not null references "role" (id) on delete set default,

    created_by    uuid references "user" (id) on delete cascade,
    created_at    timestamp    not null default current_timestamp,
    delete_flag   boolean      not null default false,

--     unique within a realm
    username      varchar(50)  not null,
    email         varchar(100) not null unique,
    first_name    varchar(100) not null,
    last_name     varchar(100) not null,
    password_hash varchar(511) not null
);

create table if not exists "client"
(
    id          uuid not null default uuid_generate_v4() primary key,
    realm_id    uuid         not null references "realm" (id) on delete cascade,

    created_at  timestamp    not null default current_timestamp,

    name        varchar(255) not null,
    description text         not null default ''
);

create table if not exists "redirect_url"
(
    id          uuid not null default uuid_generate_v4() primary key,
    client_id   uuid         not null references "client" (id) on delete cascade,

    created_at  timestamp    not null default current_timestamp,

    url         text not null
);

create table if not exists "origin_url"
(
    id          uuid not null default uuid_generate_v4() primary key,
    client_id   uuid         not null references "client" (id) on delete cascade,

    created_at  timestamp    not null default current_timestamp,

    url         text not null
);

create table if not exists "group"
(
    id          uuid not null default uuid_generate_v4() primary key,
    realm_id    uuid         not null references "realm" (id) on delete cascade,

    created_by  uuid         not null references "user" (id) on delete cascade,
    created_at  timestamp    not null default current_timestamp,

    name        varchar(255) not null,
    description text         not null default ''
);

create table if not exists "permission"
(
    id          uuid not null default uuid_generate_v4() primary key,
    realm_id    uuid         not null references "realm" (id) on delete cascade,
    client_id   uuid         not null references "client" (id) on delete cascade,

    created_by  uuid references "user" (id) on delete cascade,
    created_at  timestamp    not null default current_timestamp,

    name        varchar(255) not null,
    description text         not null default ''
);

create table if not exists "user_group"
(
    user_id    uuid      not null references "user" (id) on delete cascade,
    group_id   uuid      not null references "group" (id) on delete cascade,
    primary key (user_id, group_id),

    created_at timestamp not null default current_timestamp,
    created_by uuid      not null references "user" (id) on delete cascade
);

create table if not exists "user_permission"
(
    user_id       uuid      not null references "user" (id) on delete cascade,
    permission_id uuid      not null references "permission" (id) on delete cascade,
    primary key (user_id, permission_id),

    created_at    timestamp not null default current_timestamp,
    created_by    uuid      not null references "user" (id) on delete cascade
);

create table if not exists "group_permission"
(
    group_id      uuid      not null references "group" (id) on delete cascade,
    permission_id uuid      not null references "permission" (id) on delete cascade,
    primary key (group_id, permission_id),

    created_at    timestamp not null default current_timestamp,
    created_by    uuid      not null references "user" (id) on delete cascade
);
