"""Linux PTY. --online needs gh authentication. Remote checks only make GET/GraphQL reads."""
import os, sys, select, time, tempfile
from pathlib import Path
from bench import environment, clock, memory, terminal
from hub_bench import AG, idle, children, auth
from local_git import fixture


def until(fd, token, pid, timeout=45):
    limit, data, samples = clock()+timeout, b"", []
    while token not in data:
        assert clock()<limit, "No "+str(token)
        if select.select([fd], [], [], .02)[0]:
            data+=os.read(fd,65536)
        samples.append(memory(pid))
    return [round(clock(),5), max(v[1] for v in samples)]


def measure(args, env, marker, readme=False):
    with terminal([AG, *args], env) as (p, fd, start):
        end, peak=until(fd, marker, p.pid)
        first=(end-start)*1000
        if readme:
            os.write(fd,b"j\r")
            _, load=until(fd,b"README.md",p.pid)
            peak=max(peak,load)
        # Wait until the final syntax highlighting pass and all child processes have gone.
        limit=clock()+1
        while clock()<limit:
            if select.select([fd], [], [], .025)[0]:
                os.read(fd,65536)
            peak=max(peak,memory(p.pid)[1])
        usage=idle(p.pid,fd)
        assert not children(p.pid)
        os.write(fd,b"q")
        assert p.wait(timeout=3)==0
        print("readme" if readme else args[0],round(first,2),*usage,peak,flush=True)


if __name__=="__main__":
    print(AG.stat().st_size,"bytes; view ready_ms idle_cpu_pct rss_kib pss_kib load_peak_pss_kib")
    with tempfile.TemporaryDirectory() as tmp:
        home=Path(tmp)
        root,env,_=fixture(home)
        session=environment(home)
        for k in ["DBUS_SESSION_BUS_ADDRESS","XDG_RUNTIME_DIR"]:
            if k in os.environ:
                session[k]=os.environ[k]
        session["GH_CONFIG_DIR"]=os.environ.get("GH_CONFIG_DIR",str(Path.home()/".config/gh"))
        online="--online" in sys.argv
        if online:
            measure(["hub"],session,b"Contribution Garden")
        for _ in range(3):
            measure(["local",root,"--offline"],env,b"Recent commits")
            measure(["--offline"],session,b"Contribution Garden" if online else b"Workspace")
            if online:
                measure(["repos","--repo","SweetAlpac4/alpaca-git"],session,b"Latest commit",True)
