CREATE TABLE scope (
    id INTEGER PRIMARY KEY,
    root BLOB NOT NULL,
    volume BLOB NOT NULL CHECK(length(volume)=8),
    chain BLOB NOT NULL,
    policy BLOB NOT NULL,
    current INTEGER REFERENCES generation(id),
    UNIQUE(root,volume,chain,policy)
) STRICT;
CREATE TABLE generation (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    owner INTEGER NOT NULL REFERENCES scope(id),
    started INTEGER NOT NULL DEFAULT (unixepoch()),
    finished INTEGER,
    coverage TEXT CHECK(coverage IN ('complete','partial')),
    seen INTEGER NOT NULL DEFAULT 0,
    bytes TEXT NOT NULL DEFAULT '0',
    skipped INTEGER NOT NULL DEFAULT 0,
    errors INTEGER NOT NULL DEFAULT 0,
    removed INTEGER,
    reused INTEGER NOT NULL DEFAULT 0
) STRICT;
CREATE TABLE entry (
    gen INTEGER NOT NULL REFERENCES generation(id) ON DELETE CASCADE,
    id INTEGER NOT NULL,
    parent INTEGER NOT NULL,
    path BLOB NOT NULL,
    name BLOB NOT NULL,
    object BLOB NOT NULL CHECK(length(object)=16),
    bytes INTEGER NOT NULL CHECK(bytes>=0),
    allocated INTEGER NOT NULL CHECK(allocated>=0),
    born INTEGER NOT NULL,
    accessed INTEGER NOT NULL,
    written INTEGER NOT NULL,
    changed INTEGER NOT NULL,
    flags INTEGER NOT NULL,
    links INTEGER NOT NULL,
    directory INTEGER NOT NULL,
    delta TEXT NOT NULL CHECK(delta IN ('added','changed','moved','unchanged','observed')),
    previous INTEGER,
    PRIMARY KEY(gen,id),
    UNIQUE(gen,path)
) STRICT;
CREATE INDEX by_parent ON entry(gen,parent,name,id);
CREATE INDEX by_name ON entry(gen,name,id);
CREATE INDEX by_size ON entry(gen,bytes,id);
CREATE INDEX by_identity ON entry(gen,object,born);
CREATE INDEX by_previous ON entry(gen,previous);
CREATE INDEX by_change ON entry(gen,delta);
CREATE TABLE gap (
    gen INTEGER NOT NULL REFERENCES generation(id) ON DELETE CASCADE,
    parent INTEGER NOT NULL,
    reason TEXT NOT NULL,
    count INTEGER NOT NULL,
    PRIMARY KEY(gen,parent,reason)
) STRICT;
CREATE INDEX by_reason ON gap(gen,reason);
