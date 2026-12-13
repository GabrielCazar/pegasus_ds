#!/usr/bin/env bash
set -euo pipefail
umask 077

# Use somente com um QCOW2 novo que seja o segundo disco da VM isolada.
phase=${1:?informe prepare ou verify}
test "$(getenforce)" = Enforcing
test "$(blockdev --getsize64 /dev/vdb)" = 21474836480
key_file=/mnt/lab/vm-test.key
test "$(stat -c %s "$key_file")" = 64
if [[ "$phase" == prepare ]]; then
    test -z "$(wipefs --noheadings /dev/vdb)"
    cryptsetup luksFormat --batch-mode --type luks2 --key-file "$key_file" /dev/vdb
else
    test "$phase" = verify
fi
cryptsetup open --key-file "$key_file" /dev/vdb pegasuscrash
if [[ "$phase" == prepare ]]; then
    mkfs.ext4 -q /dev/mapper/pegasuscrash
fi
mkdir -p /srv/pegasus-crash
mount /dev/mapper/pegasuscrash /srv/pegasus-crash
python3 - "$phase" <<'PY'
import os
import sqlite3
import sys
import time
from pathlib import Path

root = Path("/srv/pegasus-crash")
database = root / "probe.sqlite3"
journal = root / "probe.sqlite3-journal"
if sys.argv[1] == "verify":
    assert journal.stat().st_size > 512
    with sqlite3.connect(f"file:{database}?mode=rw", uri=True) as db:
        assert db.execute("PRAGMA integrity_check").fetchone() == ("ok",)
        assert db.execute("SELECT id, value FROM probe").fetchall() == [(1, b"confirmed")]
    assert not journal.exists()
    print("PASS_VM_CRASH_ROLLBACK", flush=True)
    sys.exit(0)

with sqlite3.connect(database) as db:
    assert db.execute("PRAGMA journal_mode=DELETE").fetchone() == ("delete",)
    db.execute("PRAGMA synchronous=EXTRA")
    db.execute("CREATE TABLE probe(id INTEGER PRIMARY KEY, value BLOB)")
    db.execute("INSERT INTO probe VALUES (1, ?)", (b"confirmed",))
    db.commit()
    os.sync()
    db.execute("PRAGMA cache_size=8")
    db.execute("BEGIN IMMEDIATE")
    db.execute("UPDATE probe SET value = zeroblob(65536)")
    db.executemany("INSERT INTO probe(value) VALUES (zeroblob(65536))", [()] * 32)
    assert journal.stat().st_size > 512
    os.sync()
    with open("/dev/ttyS0", "w") as serial:
        serial.write("VM_CRASH_READY\n")
    time.sleep(120)
    raise RuntimeError("hipervisor não interrompeu a VM")
PY
umount /srv/pegasus-crash
cryptsetup close pegasuscrash
