
CREATE TABLE category (
    id text NOT NULL,
    name text NOT NULL,
    "order" integer DEFAULT 1 NOT NULL,
    is_delete boolean DEFAULT false NOT NULL,
    create_time timestamp with time zone DEFAULT CURRENT_TIMESTAMP NOT NULL,
    update_time timestamp with time zone NOT NULL
);


CREATE TABLE download_history (
    id text NOT NULL,
    openid text NOT NULL,
    resource_id text NOT NULL,
    create_time timestamp with time zone DEFAULT CURRENT_TIMESTAMP NOT NULL,
    update_time timestamp with time zone NOT NULL
);



CREATE TABLE file_type (
    id text NOT NULL,
    name text NOT NULL,
    "order" integer DEFAULT 1 NOT NULL,
    icon text,
    is_delete boolean DEFAULT false NOT NULL,
    create_time timestamp with time zone DEFAULT CURRENT_TIMESTAMP NOT NULL,
    update_time timestamp with time zone NOT NULL
);


CREATE TABLE login_info (
    id integer NOT NULL,
    code text NOT NULL,
    device_info jsonb NOT NULL,
    create_time timestamp with time zone DEFAULT CURRENT_TIMESTAMP NOT NULL,
    ip text
);



CREATE TABLE resource (
    id text NOT NULL,
    name text NOT NULL,
    intro text,
    category_id text NOT NULL,
    file_type_id text NOT NULL,
    file_size text,
    file_id text NOT NULL,
    "order" integer DEFAULT 999 NOT NULL,
    is_delete boolean DEFAULT false NOT NULL,
    create_time timestamp with time zone DEFAULT CURRENT_TIMESTAMP NOT NULL,
    update_time timestamp with time zone NOT NULL
);



CREATE TABLE users (
    id text NOT NULL,
    openid text NOT NULL,
    create_time timestamp with time zone DEFAULT CURRENT_TIMESTAMP NOT NULL,
    last_login_time timestamp with time zone NOT NULL,
    nick_name text DEFAULT '普通用户'::text NOT NULL,
    avatar_url text DEFAULT '/images/defaultAvatar.png'::text NOT NULL,
    share_qr text,
    user_role text DEFAULT 'guest'::text NOT NULL,
);



COPY public.category (id, name, "order", is_delete, create_time, update_time) FROM stdin;
674d06b5-1977-4c9a-a3c1-85ea32c8fc0f	事业单位	1	f	2025-11-19 18:45:26.66+08	2025-11-19 18:43:30.84+08
6b7f1127-17be-4bf0-a9e0-f7c4f1e68943	老师招聘	2	f	2025-11-19 18:45:26.66+08	2025-11-19 18:44:02.328+08
2fd50da4-3d33-4822-baec-15246bb7ca2f	公务员	    3	f	2025-11-19 18:45:26.66+08	2025-11-19 18:44:02.529+08
8fc160e8-ceab-4952-a4fa-8e69824bc236	医疗卫生	4	f	2025-11-19 18:45:26.66+08	2025-11-19 18:44:02.712+08
c975917e-9fbe-4e91-8ff4-240fc9f81e7a	国企招聘	5	f	2025-11-19 18:45:26.66+08	2025-11-19 18:44:02.912+08
80914368-e0f4-446b-b9ee-da8ff49c670d	备考资料	7	f	2025-11-19 18:45:26.66+08	2025-11-19 18:45:00.77+08
d97c5c37-b304-4f07-929b-5ed61a9b4205	考试真题	6	f	2025-11-19 18:45:26.66+08	2025-11-19 18:44:03.129+08