CREATE TABLE IF NOT EXISTS user_data (
    user_uuid UUID PRIMARY KEY REFERENCES user_profile(user_uuid) ON DELETE CASCADE,

    settings JSONB NOT NULL DEFAULT '{"dark_mode": true}'::jsonb,
    workspaces JSONB NOT NULL DEFAULT '{"public": [], "private": []}'::jsonb
);