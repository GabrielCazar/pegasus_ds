CREATE TABLE identities (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE CHECK(length(name) BETWEEN 1 AND 64),
    operator INTEGER NOT NULL DEFAULT 0 CHECK(operator IN (0, 1)),
    active INTEGER NOT NULL DEFAULT 1 CHECK(active IN (0, 1))
) STRICT;
CREATE UNIQUE INDEX sole_operator ON identities(operator) WHERE operator = 1;

CREATE TABLE groups (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE CHECK(length(name) BETWEEN 1 AND 64)
) STRICT;

CREATE TABLE memberships (
    group_id INTEGER NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
    identity_id INTEGER NOT NULL REFERENCES identities(id),
    PRIMARY KEY (group_id, identity_id)
) STRICT;
CREATE INDEX memberships_by_identity ON memberships(identity_id, group_id);

CREATE TABLE attributes (
    identity_id INTEGER NOT NULL REFERENCES identities(id),
    kind TEXT NOT NULL CHECK(kind IN ('display_name', 'department')),
    value TEXT NOT NULL CHECK(length(CAST(value AS BLOB)) BETWEEN 1 AND 256),
    PRIMARY KEY (identity_id, kind)
) STRICT;
