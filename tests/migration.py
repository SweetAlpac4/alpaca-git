"""Install into a temporary home twice. Optionally pass an existing Feed database (read-only)."""
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile
from bench import ROOT, environment, terminal, wait_for


def check(home):
    dest = home / ".local/bin"
    db = home / ".local/share/alpaca-feed/feed.sqlite3"
    db.parent.mkdir(parents=True)
    if len(sys.argv) > 1:
        with sqlite3.connect(Path(sys.argv[1]).resolve().as_uri()+"?mode=ro", uri=True) as src:
            with sqlite3.connect(db) as copy:
                src.backup(copy)
                expected = list(copy.iterdump())
    for _ in range(2):
        subprocess.run([sys.executable, ROOT/"install.py", "--home", home], check=True)
        for cmd in [[dest/"alpaca-feed"], [dest/"alpaca-git", "feed"]]:
            with terminal(cmd+["--offline"], environment(home)) as (p, fd, _):
                wait_for(fd, b"Offline")
                os.write(fd, b"q")
                assert p.wait(timeout=3)==0
            if len(sys.argv)>1:
                with sqlite3.connect(db) as copy:
                    assert expected == list(copy.iterdump())
    assert not (home/".local/state/backup").exists()
    print("OK · idempotent install, two entry points, offline and database consistency")


if __name__=="__main__":
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp))
