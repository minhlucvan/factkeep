CREATE TABLE commits (
    id INTEGER PRIMARY KEY,
    recorded_at INTEGER NOT NULL,
    author TEXT NOT NULL
) STRICT;
CREATE INDEX commits_by_date ON commits (recorded_at);

CREATE TABLE versions (
    id INTEGER PRIMARY KEY,
    key TEXT NOT NULL,
    version INTEGER NOT NULL,
    commit_id INTEGER NOT NULL,
    fact TEXT NOT NULL,
    UNIQUE (key, commit_id)
) STRICT;
CREATE INDEX first_versions ON versions (key, commit_id) WHERE version = 1;

-- INSERT OR REPLACE removes a row without a delete trigger, so the insert triggers must refuse it.
CREATE TRIGGER commits_follow BEFORE INSERT ON commits
WHEN NEW.id IS NOT 1 + coalesce((SELECT max(id) FROM commits), 0)
    OR NEW.recorded_at < (SELECT recorded_at FROM commits ORDER BY id DESC LIMIT 1)
BEGIN SELECT RAISE(ABORT, 'history is only added to'); END;
CREATE TRIGGER versions_follow BEFORE INSERT ON versions
WHEN NEW.commit_id IS NOT (SELECT max(id) FROM commits)
    OR NEW.version IS NOT 1 + coalesce(
        (SELECT version FROM versions WHERE key = NEW.key ORDER BY commit_id DESC LIMIT 1), 0)
    OR EXISTS (SELECT 1 FROM versions WHERE key = NEW.key AND commit_id = NEW.commit_id)
    OR EXISTS (SELECT 1 FROM versions WHERE id = NEW.id)
BEGIN SELECT RAISE(ABORT, 'history is only added to'); END;

CREATE TRIGGER commits_stay BEFORE UPDATE ON commits
BEGIN SELECT RAISE(ABORT, 'history is only added to'); END;
CREATE TRIGGER commits_remain BEFORE DELETE ON commits
BEGIN SELECT RAISE(ABORT, 'history is only added to'); END;
CREATE TRIGGER versions_stay BEFORE UPDATE ON versions
BEGIN SELECT RAISE(ABORT, 'history is only added to'); END;
CREATE TRIGGER versions_remain BEFORE DELETE ON versions
BEGIN SELECT RAISE(ABORT, 'history is only added to'); END;
