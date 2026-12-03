ALTER TABLE actions ADD COLUMN session_mode TEXT NOT NULL DEFAULT 'none'
    CHECK (session_mode IN ('none', 'latest_session'));

UPDATE actions
SET label = 'OpenCode',
    session_mode = 'latest_session',
    updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
WHERE slug = 'opencode';
