"""Compare two builds with the same cached feed and a PTY, including scroll."""
from pathlib import Path
from statistics import median, quantiles
import os
import select
import sys
import tempfile
import threading
from http.server import HTTPServer

from bench import AF, Replay, clock, environment, seed, terminal, wait_for


def run(exe, home):
    with terminal([exe, "--offline"], environment(home)) as (proc, fd, _):
        # Both builds flush the Ratatui frame with a reset and cursor hide.
        end = b"\x1b[0m\x1b[?25l"
        wait_for(fd, end)
        assert not select.select([fd], [], [], .25)[0], "unexpected idle redraw"
        latencies = []
        for key in (b"j"*20 + b"k"*20)*5:
            start = clock()
            os.write(fd, bytes([key]))
            wait_for(fd, end)
            latencies.append(1000*(clock()-start))
        os.write(fd, b"q")
        assert proc.wait(timeout=2) == 0
        return latencies


def compare(old, home):
    samples = {old: [], AF: []}
    for pair in [(old, AF), (AF, old)] * 2:
        for exe in pair:
            samples[exe].extend(run(exe, home))
    for exe, values in samples.items():
        print(exe, len(values), "median ms", round(median(values), 3),
              "p95 ms", round(quantiles(values, n=100)[94], 3))

if __name__ == "__main__":
    old, sample = map(Path, sys.argv[1:])
    with tempfile.TemporaryDirectory() as tmp, HTTPServer(("127.0.0.1", 0), Replay) as server:
        server.data = sample.read_bytes()
        threading.Thread(target=server.serve_forever, daemon=True).start()
        env, _ = seed(Path(tmp), server.server_port)
        with terminal([AF], env) as (proc, fd, _):
            wait_for(fd, b"Synced")
            os.write(fd, b"q")
            assert proc.wait(timeout=2) == 0
        compare(old, tmp)
