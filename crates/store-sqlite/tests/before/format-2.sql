-- A file of format 2, as the Factkeep of 27 December 2026 wrote it. answers.json holds every answer that it gave.
PRAGMA foreign_keys=OFF;
BEGIN TRANSACTION;
CREATE TABLE commits (
    id INTEGER PRIMARY KEY,
    recorded_at INTEGER NOT NULL,
    author TEXT NOT NULL
) STRICT;
INSERT INTO commits VALUES(1,1772355600000,'{"agent":"writer","person":"ana"}');
INSERT INTO commits VALUES(2,1772452800000,'{"agent":"writer","person":"ana"}');
INSERT INTO commits VALUES(3,1772452800000,'{"agent":"checker","person":"ana"}');
INSERT INTO commits VALUES(4,1772524800000,'{"agent":"checker","person":"ana"}');
INSERT INTO commits VALUES(5,1772697600000,'{"agent":"server","person":"ana"}');
INSERT INTO commits VALUES(6,1772784000000,'{"agent":"writer","person":"ana"}');
CREATE TABLE versions (
    id INTEGER PRIMARY KEY,
    key TEXT NOT NULL,
    version INTEGER NOT NULL,
    commit_id INTEGER NOT NULL,
    fact TEXT NOT NULL,
    UNIQUE (key, commit_id)
) STRICT;
INSERT INTO versions VALUES(1,'spend',1,1,'{"value":1,"text":"Two lines.\n\n- one — é","kind":"observed","status":"supported"}');
INSERT INTO versions VALUES(2,'deep/er/key.with-signs_1',1,1,'{"value":7,"text":"Two lines.\n\n- one — é","kind":"observed","status":"supported"}');
INSERT INTO versions VALUES(3,'plans/may',1,1,'{"value":{"days":[1,2.5],"title":"May"},"text":"Two lines.\n\n- one — é","kind":"observed","status":"supported"}');
INSERT INTO versions VALUES(4,'pace',1,2,'{"value":3,"text":"Two lines.\n\n- one — é","kind":"observed","status":"supported","rests_on":[{"key":"spend","version":1}]}');
INSERT INTO versions VALUES(5,'spend',2,3,'{"value":2,"text":"Two lines.\n\n- one — é","kind":"observed","status":"supported"}');
INSERT INTO versions VALUES(6,'plans/june',1,3,'{"value":6,"text":"Two lines.\n\n- one — é","kind":"observed","status":"supported","rests_on":[{"key":"plans/may","version":1},{"key":"pace","version":1}]}');
INSERT INTO versions VALUES(7,'pace',2,4,'{"value":4,"text":"Two lines.\n\n- one — é","kind":"observed","status":"supported","rests_on":[{"key":"spend","version":2}]}');
INSERT INTO versions VALUES(8,'sys/reviews/plans/may/decision',1,5,'{"value":{"_review":{"act":"approve","by":"ana"}},"text":"Two lines.\n\n- one — é","kind":"asserted","status":"supported","rests_on":[{"key":"plans/may","version":1}]}');
INSERT INTO versions VALUES(9,'plans/may',2,6,'{"value":9,"text":"Two lines.\n\n- one — é","kind":"observed","status":"supported"}');
INSERT INTO versions VALUES(10,'spend',3,6,'{"value":1,"text":"Two lines.\n\n- one — é","kind":"observed","status":"supported"}');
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
CREATE INDEX commits_by_date ON commits (recorded_at);
CREATE INDEX first_versions ON versions (key, commit_id) WHERE version = 1;
COMMIT;
PRAGMA application_id = 1180787572;
PRAGMA user_version = 2;
