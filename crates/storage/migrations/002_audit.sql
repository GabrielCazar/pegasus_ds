CREATE TABLE audit (
    sequence INTEGER PRIMARY KEY AUTOINCREMENT,
    timestamp_utc INTEGER NOT NULL DEFAULT (unixepoch()),
    request_id TEXT NOT NULL,
    actor_id INTEGER,
    operation TEXT NOT NULL,
    identity_id INTEGER,
    group_id INTEGER,
    outcome TEXT NOT NULL CHECK(outcome IN ('committed', 'denied', 'rejected')),
    reason TEXT NOT NULL
) STRICT;
CREATE TRIGGER audit_no_update BEFORE UPDATE ON audit
BEGIN
    SELECT RAISE(ABORT, 'audit append-only');
END;
CREATE TRIGGER audit_no_delete BEFORE DELETE ON audit
BEGIN
    SELECT RAISE(ABORT, 'audit append-only');
END;
