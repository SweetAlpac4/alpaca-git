#!/usr/bin/python3
"""Install a release executable or stage a standalone source kit for offline restore."""
import argparse
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parent
BINARY = ROOT / "target/release/alpaca-feed"
FILES = [ROOT / name for name in ("Cargo.toml", "Cargo.lock", "default.toml")]
FILES += sorted((ROOT / "src").glob("*.rs"))


def launcher(home):
    if BINARY.is_file() and all(src.stat().st_mtime_ns <= BINARY.stat().st_mtime_ns for src in FILES):
        return BINARY.read_bytes()
    digest = hashlib.sha256()
    for src in FILES:
        digest.update(src.read_bytes())
    version = digest.hexdigest()[:16]
    kit = home / ".local/share/alpaca-feed" / version
    if not (kit / "src").resolve().is_relative_to(home):
        raise ValueError("Folder source di luar home")
    (kit / "src").mkdir(parents=True, exist_ok=True)
    for src in FILES:
        dest = kit / src.relative_to(ROOT)
        if dest.is_symlink() or (dest.exists() and dest.read_bytes() != src.read_bytes()):
            raise ValueError(f"Berkas source lokal berubah: {dest}")
        if not dest.exists():
            shutil.copyfile(src, dest)
    print("Kit siap. Pemakaian pertama memerlukan Cargo dan dependensi build.")
    return f'''#!/bin/sh
set -eu
src="$HOME/.local/share/alpaca-feed/{version}"
out="${{XDG_CACHE_HOME:-$HOME/.cache}}/alpaca-feed/{version}"
if [ ! -x "$out/release/alpaca-feed" ]; then
    command -v cargo >/dev/null || {{ echo 'Pasang cargo, rustc, pkg-config dan libsqlite3-dev.' >&2; exit 1; }}
    cargo build --locked --release --manifest-path "$src/Cargo.toml" --target-dir "$out"
fi
exec "$out/release/alpaca-feed" "$@"
'''.encode()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--home", type=Path, default=Path.home())
    parser.add_argument("--install-deps", action="store_true")
    args = parser.parse_args()
    home = args.home.resolve()
    target = home / ".local/bin/alpaca-feed"
    if not target.parent.resolve().is_relative_to(home):
        raise ValueError("Folder peluncur di luar home")
    if args.install_deps:
        subprocess.run(["cargo", "build", "--release", "--locked", "--target-dir", "target"],
                       check=True, cwd=ROOT)
        content = BINARY.read_bytes()
    else:
        content = launcher(home)
    target.parent.mkdir(parents=True, exist_ok=True)
    if target.is_symlink() or target.exists():
        if not target.is_symlink() and target.read_bytes() == content and os.access(target, os.X_OK):
            return
        base = home / ".local/state/backup"
        if not base.resolve().is_relative_to(home):
            raise ValueError("Folder cadangan di luar home")
        base.mkdir(parents=True, exist_ok=True)
        old = Path(tempfile.mkdtemp(prefix="before-restore-alpaca-feed-", dir=base)) / target.relative_to(home)
        old.parent.mkdir(parents=True)
        shutil.copy2(target, old, follow_symlinks=False)
        print(f"Salinan lama di {old}")
    with tempfile.NamedTemporaryFile(dir=target.parent, delete=False) as tmp:
        tmp.write(content)
        os.fchmod(tmp.fileno(), 0o755)
    os.replace(tmp.name, target)
    print(f"Siap: {target}")


if __name__ == "__main__":
    main()
