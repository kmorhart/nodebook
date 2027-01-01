CREATE TABLE IF NOT EXISTS workspaces (
    ref_uuid UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    visible BOOLEAN NOT NULL DEFAULT true,

    owner UUID NOT NULL REFERENCES user_profile(user_uuid) ON DELETE CASCADE,

    title VARCHAR(255) NOT NULL DEFAULT 'Untitled Workspace',
    description TEXT NOT NULL DEFAULT '',

    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT now(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT now(),

    config JSONB NOT NULL DEFAULT '{"shares": [], "state": {}}'::jsonb,
    data JSONB NOT NULL DEFAULT '{"nodes": [], "output": []}'::jsonb
);

CREATE OR REPLACE FUNCTION update_updated_at()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ language 'plpgsql';

CREATE TRIGGER workspaces_updated_at
BEFORE UPDATE ON workspaces
FOR EACH ROW
EXECUTE FUNCTION update_updated_at();