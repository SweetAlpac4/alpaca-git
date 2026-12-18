"""Linux PTY benchmark. Run after cargo build --release, pass an Atom snapshot."""
import contextlib
import hashlib
import http.server
import os
from pathlib import Path
import pty
import select
import shutil
import subprocess
import sys
import tempfile
import termios
import threading
import time

ROOT = Path(__file__).resolve().parents[1]
AF = ROOT / "target/release/alpaca-feed"
clock = time.perf_counter


class Replay(http.server.BaseHTTPRequestHandler):
    calls = 0

    def do_GET(self):
        Replay.calls += 1
        time.sleep(.2)
        self.send_response(200)
        self.send_header("Content-Type", "application/atom+xml")
        self.send_header("Content-Length", str(len(self.server.data)))
        self.end_headers()
        self.wfile.write(self.server.data)

    def log_message(self, *args):
        pass


def memory(pid):
    lines = Path(f"/proc/{pid}/smaps_rollup").read_text().splitlines()
    return [int(line.split()[1]) for line in lines if line.startswith(("Rss:", "Pss:"))]


def ticks(pid):
    return sum(map(int, Path(f"/proc/{pid}/stat").read_text().split()[13:15]))


@contextlib.contextmanager
def terminal(args, env):
    master, slave = pty.openpty()
    termios.tcsetwinsize(slave, (34, 137))
    start = clock()
    p = subprocess.Popen(args, stdin=slave, stdout=slave, stderr=slave, env=env)
    os.close(slave)
    try:
        yield p, master, start
    finally:
        if p.poll() is None:
            p.kill()
            p.wait()
        os.close(master)


def wait_for(fd, marker):
    data = b""
    while marker not in data:
        if not select.select([fd], [], [], 4)[0]:
            raise RuntimeError(data[-800:])
        data += os.read(fd, 65536)


def measure(cmd, env):
    with terminal(cmd, env) as (p, fd, start):
        wait_for(fd, b"SweetAlpac4")
        startup = (clock() - start) * 1000
        time.sleep(.5)
        idle = memory(p.pid)
        before, begin = ticks(p.pid), clock()
        time.sleep(5)
        cpu = (ticks(p.pid)-before)*100/os.sysconf("SC_CLK_TCK")/(clock()-begin)
        prev = Replay.calls
        os.write(fd, b"R")
        end = clock()+1
        samples = []
        while clock() < end:
            samples.append(memory(p.pid))
            if select.select([fd], [], [], .005)[0]:
                os.read(fd, 65536)
        assert Replay.calls == prev+1, (cmd, Replay.calls, prev)
        os.write(fd, b"q")
        assert p.wait(timeout=3) == 0
        return [round(startup, 2), round(cpu, 3), *idle, *map(max, zip(*samples)), cmd[0].stat().st_size]


def environment(home):
    return dict(HOME=str(home), PATH=os.environ["PATH"], LANG="C.UTF-8", TERM="xterm-256color")


def seed(home, port):
    env = environment(home)
    config = home / ".config/alpaca-feed"
    config.mkdir(parents=True)
    (config/"config.toml").write_text('github_username=""\n')
    urls = home/"urls"
    urls.write_text(f'http://127.0.0.1:{port}/feed "~@SweetAlpac4"\n')
    subprocess.run([AF, "--import-newsboat", urls], env=env, check=True)
    return env, urls


def main(home, server):
    env, urls = seed(home, server.server_port)
    nb = [Path(shutil.which("newsboat")), "-u", urls, "-c", home/"cache.db", "-C", "/dev/null"]
    subprocess.run(nb+["-x", "reload"], env=env, check=True)
    with terminal([AF], env) as (p, fd, _):
        wait_for(fd, b"Synced")
        os.write(fd, b"q")
        assert p.wait(timeout=3) == 0
    print("name startup_ms cpu_pct rss_kib pss_kib refresh_rss_kib refresh_pss_kib bytes")
    commands = [[AF], nb]
    if len(sys.argv) > 2:
        commands.insert(0, [Path(sys.argv[2])])
    for _ in range(3):
        for cmd in commands:
            print(cmd[0].name, *measure(cmd, env), flush=True)
        commands = commands[1:] + commands[:1]


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp, http.server.HTTPServer(("127.0.0.1", 0), Replay) as server:
        server.data = Path(sys.argv[1]).read_bytes()
        print(hashlib.sha256(server.data).hexdigest())
        threading.Thread(target=server.serve_forever, daemon=True).start()
        main(Path(tmp), server)
