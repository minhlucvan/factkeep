-- The index of one space. All of it follows from the store, so it is never changed step by step: whoever changes a line
-- here raises `FORMAT` in derive.rs, and every server builds its index anew.

CREATE TABLE about (
    one INTEGER PRIMARY KEY CHECK (one = 1),
    -- Up to which commit everything of the store is in here.
    upto INTEGER NOT NULL,
    -- Whether that was the newest commit when it was read. Before this, nothing may be answered.
    whole INTEGER NOT NULL,
    -- The last record that was taken: where it stood, and the SHA-256 of all that the store says about it as of `upto`.
    witness TEXT,
    hash TEXT
) STRICT;
INSERT INTO about (one, upto, whole) VALUES (1, 0, 0);

-- The newest state of each fact, wherever it stands.
CREATE TABLE things (
    id INTEGER PRIMARY KEY,
    page TEXT NOT NULL UNIQUE,
    -- Not unique, because two facts can change places in one commit.
    key TEXT NOT NULL,
    version INTEGER NOT NULL,
    commit_id INTEGER NOT NULL,
    -- The commit up to which the index had read when it learned of this state.
    heard INTEGER NOT NULL,
    -- The title without capitals and accents, for the order. Nothing for what no list shows.
    title TEXT,
    -- What lists say, as JSON. Nothing for what no list shows.
    small TEXT,
    -- Who approved it last, and which version, as JSON.
    yes TEXT,
    -- Whether a person refused this version. That takes no yes to an earlier one away.
    refused INTEGER NOT NULL DEFAULT 0
) STRICT;
CREATE INDEX things_by_key ON things (key);
CREATE INDEX things_by_heard ON things (heard);

-- Addresses that a fact left, with its last version there. Another fact may have stood there too.
CREATE TABLE addresses (
    key TEXT NOT NULL,
    thing INTEGER NOT NULL REFERENCES things (id),
    version INTEGER NOT NULL,
    PRIMARY KEY (key, thing)
) STRICT, WITHOUT ROWID;
CREATE INDEX addresses_by_thing ON addresses (thing);

-- What a fact rests on. The address and the version stay as they are written.
CREATE TABLE rests (
    thing INTEGER NOT NULL REFERENCES things (id),
    key TEXT NOT NULL,
    version INTEGER NOT NULL,
    -- The source, if there is one.
    source INTEGER REFERENCES things (id),
    -- Whether the source has another version now.
    moved INTEGER NOT NULL,
    PRIMARY KEY (thing, key, version)
) STRICT, WITHOUT ROWID;
CREATE INDEX rests_by_source ON rests (source);
CREATE INDEX rests_by_key ON rests (key);

-- Links as they are written, each once for every word under which it is looked for.
CREATE TABLE links (
    thing INTEGER NOT NULL REFERENCES things (id),
    written TEXT NOT NULL,
    wanted TEXT NOT NULL,
    PRIMARY KEY (thing, written, wanted)
) STRICT, WITHOUT ROWID;
CREATE INDEX links_by_wanted ON links (wanted);

-- The words of the pages, cut by words.rs. The number of a row is that of the thing.
CREATE VIRTUAL TABLE words USING fts5 (
    title, address, text, content = '', contentless_delete = 1, tokenize = 'ascii'
);

-- Every word once, to find those that contain a part.
CREATE TABLE terms (id INTEGER PRIMARY KEY, word TEXT NOT NULL UNIQUE) STRICT;
CREATE VIRTUAL TABLE inside USING fts5 (
    word, content = 'terms', content_rowid = 'id', tokenize = 'trigram case_sensitive 1'
);

-- Pages with files whose words nobody has read yet. Reading them takes long, so it comes after everything else, and a
-- search says how many wait.
CREATE TABLE unread (
    thing INTEGER PRIMARY KEY REFERENCES things (id),
    -- The files, as JSON. Words count only if they were read from these.
    files TEXT NOT NULL,
    -- How often their bytes were not there.
    tries INTEGER NOT NULL DEFAULT 0
) STRICT;

-- The lines of these files, to say where a word stands. The numbers of one page follow each other.
CREATE TABLE file_lines (
    id INTEGER PRIMARY KEY,
    thing INTEGER NOT NULL REFERENCES things (id),
    -- The file, in a folder.
    file TEXT,
    at TEXT NOT NULL,
    says TEXT NOT NULL
) STRICT;
CREATE INDEX file_lines_by_thing ON file_lines (thing);
CREATE VIRTUAL TABLE line_words USING fts5 (
    says, content = '', contentless_delete = 1, tokenize = 'ascii'
);

-- What a fact says and who wrote it, as whoever finds facts over MCP compares them. Only for those that a list of facts
-- shows, so also for what is no page, and not for the trash.
CREATE TABLE says (
    thing INTEGER PRIMARY KEY REFERENCES things (id),
    -- A list of names, as JSON.
    writers TEXT NOT NULL,
    says TEXT NOT NULL
) STRICT;

-- What nobody can read, and why.
CREATE TABLE unreadable (
    key TEXT PRIMARY KEY,
    problem TEXT NOT NULL,
    -- A commit that is not before the one that wrote it.
    heard INTEGER NOT NULL
) STRICT, WITHOUT ROWID;
