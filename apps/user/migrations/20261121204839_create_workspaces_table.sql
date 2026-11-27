CREATE TABLE IF NOT EXISTS workspaces (
    ref_uuid UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    visible BOOLEAN NOT NULL DEFAULT true,

    owner UUID NOT NULL REFERENCES user_profile(user_uuid) ON DELETE CASCADE,

    title VARCHAR(255) NOT NULL DEFAULT 'Untitled Workspace',
    description TEXT NOT NULL DEFAULT '',

    config JSONB NOT NULL DEFAULT '{"shares": [], "state": {}}'::jsonb,
    data JSONB NOT NULL DEFAULT '{"nodes": [], "output": []}'::jsonb
);