#!/usr/bin/env python3
"""Build and stage both commands before replacing either executable."""
import argparse
from pathlib import Path
import os
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parent
NAMES = ("alpaca-feed", "alpaca-git")


def install(home):
    dest = home / ".local/bin"
    state = home / ".local/state/backup"
    for directory in (dest, state):
        if not directory.resolve().is_relative_to(home):
            raise ValueError(f"Outside destination home: {directory}")
    subprocess.run(["cargo", "build", "--release", "--locked", "--bins"], cwd=ROOT, check=True)
    release = ROOT / os.environ.get("CARGO_TARGET_DIR", "target") / "release"
    dest.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=dest) as tmp:
        stage = Path(tmp)
        pending = {}
        for name in NAMES:
            binary = stage/name
            shutil.copyfile(release/name, binary)
            binary.chmod(0o755)
            subprocess.run([binary, "--help"], check=True, stdout=subprocess.DEVNULL)
            target = dest/name
            if target.is_symlink() or target.exists():
                if not target.is_symlink():
                    if not target.is_file():
                        raise ValueError(f"Not a regular file: {target}")
                    if target.read_bytes() == binary.read_bytes() and os.access(target, os.X_OK):
                        continue
                state.mkdir(parents=True, exist_ok=True)
                backup = Path(tempfile.mkdtemp(prefix="before-restore-alpaca-git-",dir=state))/target.relative_to(home)
                backup.parent.mkdir(parents=True)
                shutil.copy2(target, backup, follow_symlinks=False)
                print(f"Cadangan {backup}")
            pending[target] = binary
        subprocess.run([stage/"alpaca-git", "feed", "--help"], check=True, stdout=subprocess.DEVNULL)
        for target, binary in pending.items():
            os.replace(binary, target)
            print(f"Siap {target}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--home", type=Path, default=Path.home())
    try:
        install(parser.parse_args().home.expanduser().resolve())
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        raise SystemExit(f"Instalasi gagal. {error}")
