"""Isolated tmux integration test. Pass a SweetAlpac4 Atom snapshot."""
import http.server
import os
from pathlib import Path
import shlex
import sqlite3
import subprocess
import sys
import tempfile
import threading
import time
from bench import AF, environment, seed

requests = []
status = 200
etag = '"af-test"'
modified = "Wed, 16 Dec 2026 09:54:46 GMT"


class Feed(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        requests.append(self.headers)
        if status == 0:
            time.sleep(5)
            return
        self.send_response(status)
        self.send_header("ETag", etag)
        self.send_header("Last-Modified", modified)
        if status == 429:
            self.send_header("Retry-After", "2")
        self.end_headers()
        if status == 200:
            self.wfile.write(self.server.data)

    def log_message(self, *args):
        pass


def tm(*args, check=True):
    return subprocess.run(["tmux", "-L", f"alpaca-feed-{os.getpid()}", "-f", "/dev/null", *args],
                          check=check, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)


def start(env, *args):
    cmd = shlex.join(["env", "-i", *(f"{k}={v}" for k,v in env.items()), str(AF), *args])
    tm("new-session", "-d", "-x", "137", "-y", "34", "exec "+cmd)


def screen():
    return tm("capture-pane", "-p").stdout


def see(text):
    for _ in range(80):
        output = screen()
        if text in output:
            return output
        time.sleep(.05)
    raise AssertionError((text, output))


def press(*keys):
    tm("send-keys", *keys)
    time.sleep(.08)


def quit_app():
    pid = tm("display-message", "-p", "#{pane_pid}").stdout.strip()
    press("q")
    for _ in range(30):
        if not Path("/proc", pid).exists():
            return
        time.sleep(.05)
    raise AssertionError("still alive")


def main(home, server):
    global status
    env, _ = seed(home, server.server_port)
    start(env)
    preview = see("Synced")
    assert "Issue opened" in preview and "19106" in preview
    if len(sys.argv) > 2:
        Path(sys.argv[2]).write_text(preview)
    db = sqlite3.connect(home/".local/share/alpaca-feed/feed.sqlite3")
    count = db.execute("select count(*) from items").fetchone()
    assert count[0] > 1
    press("b", "m", "j")
    see("2/")
    press("k", "/","Compositor","Enter")
    see("1/1")
    press("Escape")
    press("f", "Push", "Enter")
    assert "Issue opened" not in see("#Push")
    press("Escape")
    tm("resize-window", "-x", "54", "-y", "16")
    time.sleep(.2)
    assert "Preview" not in see("All Activities")
    press("Enter")
    see("Preview")
    press("Escape")
    press("h")
    see("Library")
    press("l")
    tm("resize-window", "-x", "137", "-y", "34")
    see("Preview")
    press("a", "file:///bad", "Enter")
    see("Invalid feed URL")
    press("Escape")
    status = 304
    press("R")
    see("Synced")
    assert len(requests) == 2
    assert requests[-1]["If-None-Match"] == etag and requests[-1]["If-Modified-Since"] == modified
    status = 429
    press("R")
    see("Rate limited")
    press("R")
    assert len(requests) == 3
    time.sleep(2.1)
    status = 200
    data, server.data = server.data, b"broken"
    press("R")
    see("Parsing error")
    assert count == db.execute("select count(*) from items").fetchone()
    quit_app()
    start(env, "--offline")
    see("Offline")
    see("Saved")
    press("R")
    assert len(requests) == 4
    quit_app()
    # Advance the persisted retry clock without waiting for the full network backoff.
    db.execute("update feeds set retry=0")
    db.commit()
    server.data = data
    start(env)
    status = 401
    press("R")
    see("Authentication error")
    db.execute("update feeds set retry=0")
    db.commit()
    quit_app()
    start(env)
    status = 200
    press("R")
    see("Synced")
    assert db.execute("select sum(saved),sum(read) from items").fetchone() == (1, 1)
    server.data = b'<rss version="2.0"><channel><title>Example</title><item><title>Local Story</title></item></channel></rss>'
    press("a", f"http://127.0.0.1:{server.server_port}/rss", "Enter")
    see("Local Story")
    press("e", "!", "Enter")
    see("Example!")
    press("d")
    see("Remove")
    press("Enter")
    assert db.execute("select count(*) from feeds").fetchone() == (1,)
    status = 0
    press("R")
    see("Syncing")
    press("?")
    see("Help")
    press("Escape")
    quit_app()
    print("OK: tmux, resize, navigation, search, filters, 304, 429, parse, offline, auth, recovery, quit")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp, http.server.ThreadingHTTPServer(("127.0.0.1", 0), Feed) as server:
        server.data = Path(sys.argv[1]).read_bytes()
        threading.Thread(target=server.serve_forever, daemon=True).start()
        try:
            main(Path(tmp), server)
        finally:
            tm("kill-server", check=False)
