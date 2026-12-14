ALTER TABLE actions ADD COLUMN shortcut TEXT;

CREATE UNIQUE INDEX idx_actions_shortcut
    ON actions(shortcut)
    WHERE shortcut IS NOT NULL;

UPDATE actions SET shortcut = '1' WHERE slug = 'vscode';
UPDATE actions SET shortcut = '2' WHERE slug = 'dolphin';
UPDATE actions SET shortcut = '3' WHERE slug = 'terminal';
UPDATE actions SET shortcut = '4' WHERE slug = 'opencode';

CREATE TABLE project_hidden_actions (
    project_id  INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    action_slug TEXT NOT NULL REFERENCES actions(slug)
                    ON UPDATE CASCADE ON DELETE CASCADE,
    PRIMARY KEY (project_id, action_slug)
);
