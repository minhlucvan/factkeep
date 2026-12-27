-- From format 2 to 3. It changes no row that is there.
ALTER TABLE versions ADD COLUMN made TEXT;
CREATE INDEX versions_by_commit ON versions (commit_id, key);

-- A fact that stood at `from_key` stands at `to_key` from this commit on. `version` is the last one it had before.
CREATE TABLE moves (
    id INTEGER PRIMARY KEY,
    commit_id INTEGER NOT NULL,
    from_key TEXT NOT NULL,
    to_key TEXT NOT NULL,
    version INTEGER NOT NULL
) STRICT;
CREATE INDEX moves_from ON moves (from_key, id);
CREATE INDEX moves_to ON moves (to_key, id);
CREATE INDEX moves_by_commit ON moves (commit_id, id);

-- INSERT OR REPLACE removes a row without a delete trigger, so the insert triggers must refuse it.
CREATE TRIGGER moves_follow BEFORE INSERT ON moves
WHEN NEW.commit_id IS NOT (SELECT max(id) FROM commits)
    OR EXISTS (SELECT 1 FROM moves WHERE id = NEW.id)
BEGIN SELECT RAISE(ABORT, 'history is only added to'); END;
CREATE TRIGGER moves_stay BEFORE UPDATE ON moves
BEGIN SELECT RAISE(ABORT, 'history is only added to'); END;
CREATE TRIGGER moves_remain BEFORE DELETE ON moves
BEGIN SELECT RAISE(ABORT, 'history is only added to'); END;

-- The next version follows what was written here last, or what came or left with a higher one.
DROP TRIGGER IF EXISTS versions_follow;
CREATE TRIGGER versions_follow BEFORE INSERT ON versions
WHEN NEW.commit_id IS NOT (SELECT max(id) FROM commits)
    OR NEW.version IS NOT 1 + max(
        coalesce((SELECT version FROM versions WHERE key = NEW.key ORDER BY commit_id DESC LIMIT 1), 0),
        coalesce((SELECT version FROM moves WHERE from_key = NEW.key ORDER BY id DESC LIMIT 1), 0),
        coalesce((SELECT version FROM moves WHERE to_key = NEW.key ORDER BY id DESC LIMIT 1), 0))
    OR EXISTS (SELECT 1 FROM versions WHERE key = NEW.key AND commit_id = NEW.commit_id)
    OR EXISTS (SELECT 1 FROM versions WHERE id = NEW.id)
BEGIN SELECT RAISE(ABORT, 'history is only added to'); END;
