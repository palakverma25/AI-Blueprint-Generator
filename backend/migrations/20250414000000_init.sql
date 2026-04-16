CREATE TYPE project_status AS ENUM ('pending', 'running', 'completed', 'failed');

CREATE TABLE projects (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    prompt TEXT NOT NULL,
    status project_status NOT NULL DEFAULT 'pending',
    error_message TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE blueprint_outputs (
    project_id UUID PRIMARY KEY REFERENCES projects(id) ON DELETE CASCADE,
    features JSONB,
    architecture JSONB,
    db_schema JSONB,
    apis JSONB,
    frontend JSONB,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_projects_status ON projects(status);
