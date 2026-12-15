CREATE TABLE project_action_packs (
    id         TEXT PRIMARY KEY,
    name       TEXT NOT NULL,
    version    TEXT,
    path       TEXT NOT NULL UNIQUE,
    project_id INTEGER REFERENCES projects(id) ON DELETE CASCADE,
    enabled    INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    loaded_at  TEXT,
    error      TEXT
);

ALTER TABLE actions ADD COLUMN source TEXT NOT NULL DEFAULT 'custom'
    CHECK (source IN ('builtin', 'custom', 'project-pack'));
ALTER TABLE actions ADD COLUMN project_id INTEGER REFERENCES projects(id) ON DELETE CASCADE;
ALTER TABLE actions ADD COLUMN pack_id TEXT REFERENCES project_action_packs(id) ON DELETE CASCADE;

UPDATE actions
SET source = CASE WHEN builtin = 1 THEN 'builtin' ELSE 'custom' END;

CREATE INDEX idx_actions_project_id ON actions(project_id);
CREATE INDEX idx_actions_pack_id ON actions(pack_id);
