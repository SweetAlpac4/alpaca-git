"""Run from a Git worktree on Linux. --online uses the current gh session read-only."""
from bench import AF, terminal, environment, clock, ticks, memory, wait_for
from pathlib import Path
import os, select, subprocess, sys, tempfile, time

AG = AF.with_name("alpaca-git")


def idle(pid, fd):
    rss, pss = memory(pid)
    start, before = clock(), ticks(pid)
    while clock() < start + 5:
        if select.select([fd], [], [], max(0, start+5-clock()))[0]:
            os.read(fd, 65536)
    cpu = (ticks(pid)-before)*100/os.sysconf("SC_CLK_TCK")/(clock()-start)
    return round(cpu, 3), rss, pss


def children(pid):
    return [int(c) for task in Path(f"/proc/{pid}/task").glob("*/children")
            if task.exists() for c in task.read_text().split()]


def hub(env, online):
    with terminal([AG]+([] if online else ["--offline"]), env) as (p, fd, start):
        wait_for(fd, b"Alpaca")
        ms = round(1000*(clock()-start), 2)
        if online:
            end = clock()+55
            output = b""
            peak = []
            while b"nnected" not in output and clock() < end:
                peak.append(memory(p.pid))
                if select.select([fd], [], [], .02)[0]:
                    output += os.read(fd, 65536)
            assert b"nnected" in output, "profile did not load"
            print("hub sync peak", *map(max,zip(*peak)))
        print("hub", "online" if online else "offline", ms, *idle(p.pid, fd), flush=True)
        assert not children(p.pid)
        os.write(fd, b"q")
        assert p.wait(timeout=3) == 0


def local(env):
    with terminal(["setsid","-c", AG, "local", "--offline"], env) as (p, fd, _):
        wait_for(fd, b"Recent commits")
        os.write(fd,b"L")
        end = clock()+2
        while clock() < end:
            if select.select([fd], [], [], .1)[0]:
                os.read(fd, 65536)
        child, = children(p.pid)
        assert Path(f"/proc/{child}/comm").read_text().strip() == "lazygit"
        print("lazygit", *idle(child, fd), "wrapper", *memory(p.pid), flush=True)
        os.write(fd, b"q")
        wait_for(fd,b"Recent commits")
        # The previous cards become visible before the async post-LazyGit status returns.
        while select.select([fd], [], [], .20)[0]:
            os.read(fd,65536)
        assert not Path(f"/proc/{child}").exists() and not children(p.pid)
        os.write(fd,b"q")
        # Keep draining frames as the terminal switches back and refreshes the worktree.
        end = clock()+4
        while p.poll() is None and clock()<end:
            if select.select([fd], [], [], .1)[0]:
                try:
                    os.read(fd,65536)
                except OSError:
                    break
        assert p.wait(timeout=1)==0


def auth():
    samples = []
    with subprocess.Popen(["gh","api","user","--jq",".login"],stdout=subprocess.DEVNULL) as p:
        while p.poll() is None:
            try:
                samples.append(memory(p.pid))
            except (OSError, ProcessLookupError):
                break
            time.sleep(.005)
        assert p.wait() == 0
        print("gh peak", *map(max, zip(*(s for s in samples if len(s)==2))), flush=True)


if __name__ == "__main__":
    print("hub bytes", AG.stat().st_size, "startup_ms cpu_pct rss_kib pss_kib")
    with tempfile.TemporaryDirectory() as tmp:
        env = environment(Path(tmp))
        online = "--online" in sys.argv
        if online:
            env.update({k: os.environ[k] for k in ["DBUS_SESSION_BUS_ADDRESS", "XDG_RUNTIME_DIR"] if k in os.environ})
            env["GH_CONFIG_DIR"] = os.environ.get("GH_CONFIG_DIR", str(Path.home()/".config/gh"))
        for _ in range(3):
            if online:
                hub(env, True)
                auth()
            hub(env, False)
        for _ in range(3):
            local(env)
