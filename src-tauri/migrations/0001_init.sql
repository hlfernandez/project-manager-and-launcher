CREATE TABLE actions (
    id            INTEGER PRIMARY KEY,
    slug          TEXT NOT NULL UNIQUE,
    label         TEXT NOT NULL,
    kind          TEXT NOT NULL CHECK (kind IN ('direct', 'terminal')),
    argv_json     TEXT NOT NULL,
    requires_json TEXT NOT NULL DEFAULT '[]',
    enabled       INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    builtin       INTEGER NOT NULL DEFAULT 0 CHECK (builtin IN (0, 1)),
    sort_order    INTEGER NOT NULL DEFAULT 0,
    created_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

INSERT INTO actions (slug, label, kind, argv_json, requires_json, builtin, sort_order)
VALUES
    ('vscode',   'VS Code',             'direct',   '["code","-n","{path}"]', '["code"]',     1, 10),
    ('dolphin',  'Dolphin',             'direct',   '["dolphin","{path}"]',   '["dolphin"]',  1, 20),
    ('terminal', 'Terminal',            'terminal', '[]',                     '[]',           1, 30),
    ('opencode', 'Terminal + OpenCode', 'terminal', '["opencode"]',           '["opencode"]', 1, 40);

CREATE TABLE projects (
    id                  INTEGER PRIMARY KEY,
    path                TEXT NOT NULL UNIQUE,
    name                TEXT NOT NULL,
    kind                TEXT NOT NULL DEFAULT 'folder'
                            CHECK (kind IN ('git', 'git-bare', 'folder')),
    tech                TEXT,
    remote_url          TEXT,
    default_branch      TEXT,
    favorite            INTEGER NOT NULL DEFAULT 0 CHECK (favorite IN (0, 1)),
    archived            INTEGER NOT NULL DEFAULT 0 CHECK (archived IN (0, 1)),
    notes               TEXT NOT NULL DEFAULT '',
    default_action_slug TEXT REFERENCES actions(slug)
                            ON UPDATE CASCADE ON DELETE SET NULL,
    created_at          TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at          TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    last_seen_at        TEXT,
    last_opened_at      TEXT,
    open_count          INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE tags (
    id    INTEGER PRIMARY KEY,
    name  TEXT NOT NULL COLLATE NOCASE UNIQUE,
    color TEXT
);

CREATE TABLE project_tags (
    project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    tag_id     INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY (project_id, tag_id)
);

CREATE TABLE scan_roots (
    id           INTEGER PRIMARY KEY,
    path         TEXT NOT NULL UNIQUE,
    max_depth    INTEGER NOT NULL DEFAULT 3,
    enabled      INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    last_scan_at TEXT
);

CREATE TABLE git_cache (
    project_id          INTEGER PRIMARY KEY REFERENCES projects(id) ON DELETE CASCADE,
    branch              TEXT,
    upstream            TEXT,
    ahead               INTEGER NOT NULL DEFAULT 0,
    behind              INTEGER NOT NULL DEFAULT 0,
    dirty_count         INTEGER NOT NULL DEFAULT 0,
    last_commit_at      TEXT,
    last_commit_subject TEXT,
    git_common_dir      TEXT,
    probed_at           TEXT NOT NULL,
    error               TEXT
);

CREATE TABLE launch_events (
    id          INTEGER PRIMARY KEY,
    project_id  INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    action_slug TEXT NOT NULL,
    ok          INTEGER NOT NULL CHECK (ok IN (0, 1)),
    error       TEXT,
    created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

CREATE TABLE settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE INDEX idx_projects_name        ON projects(name COLLATE NOCASE);
CREATE INDEX idx_projects_archived    ON projects(archived, favorite);
CREATE INDEX idx_projects_last_opened ON projects(last_opened_at DESC);
CREATE INDEX idx_project_tags_tag     ON project_tags(tag_id);
CREATE INDEX idx_launch_events_time   ON launch_events(project_id, created_at DESC);

INSERT INTO settings (key, value) VALUES
    ('default_action',       'opencode'),
    ('terminal_emulator',    'auto'),
    ('scan_max_depth',       '3'),
    ('scan_follow_symlinks', 'false'),
    ('probe_ttl_secs',       '300'),
    ('ui.sort',              'last_opened'),
    ('ui.show_archived',     'false'),
    ('confirm_archive',      'true'),
    ('login_path',           '');
