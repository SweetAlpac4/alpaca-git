"""End-to-end Local Git test. All writes and remotes are under TemporaryDirectory."""
from pathlib import Path
import os, shlex, subprocess, tempfile
from bench import AF, environment
from smoke import tm, press, see, screen, quit_app

AG = AF.with_name("alpaca-git")


def fixture(home):
    root = home / "orchard"
    env = environment(home)
    env.update(GIT_CONFIG_NOSYSTEM="1", GIT_ALLOW_PROTOCOL="file")
    def git(*args):
        return subprocess.check_output(["git", *args], cwd=root, env=env, text=True).strip()
    root.mkdir()
    git("init", "-q", "-b", "main")
    git("config", "user.email", "local@example.invalid")
    git("config", "user.name", "Local Test")
    git("init", "-q", "--bare", str(home/"origin.git"))
    git("remote", "add", "origin", str(home/"origin.git"))
    for i, subject in enumerate([
        "Create the first working tree",
        "Use the selected branch when loading source files",
        "Remember the most recent repository without a background scan",
        "Keep the selected activity visible when a long commit title wraps across multiple lines",
    ]):
        (root/"README.md").write_text(f"# Orchard\nRevision {i}\n")
        git("add","README.md")
        git("commit","-qm",subject)
        if i==2:
            git("push","-qu","origin","main")
    (root/"README.md").write_text("# Updated\n")
    (root/"[notes] file.md").write_text("notes\n")
    return root, env, git


def run(home):
    root, env, git = fixture(home)
    cmd=shlex.join(["env","-i",*(f"{k}={v}" for k,v in env.items()), str(AG), "local",str(root)])
    tm("new-session","-d","-x","137","-y","35","exec "+cmd)
    see("Unpushed")
    see("Synced")
    see("Unstaged")
    press("Enter")
    see("+# Updated")
    press("Escape")
    see("Unstaged")
    press("Space","j","Space","s")
    see("Stage complete")
    assert len(git("diff","--cached","--name-only").splitlines())==2
    press("u")
    see("Confirm")
    press("Escape")
    assert len(git("diff","--cached","--name-only").splitlines())==2
    press("u","y")
    see("Unstage complete")
    assert len(git("diff","--cached","--name-only").splitlines())==1
    press("j","s")
    see("Stage complete")
    press("c")
    see("Ctrl+n")
    press("Review changes","Enter")
    see("Confirm")
    press("y")
    see("Commit complete")
    assert git("log","-1","--format=%s")=="Review changes"
    press("p")
    see("Confirm")
    press("y")
    see("Push complete")
    assert git("rev-parse","HEAD")==git("rev-parse","@{u}")
    for key,action in [("P","Pull"),("f","Fetch")]:
        press(key)
        see("Confirm")
        press("y")
        see(action+" complete")
    press("b")
    see("n new branch")
    press("n","topic","Enter","y")
    see("Create and switch branch complete")
    assert git("branch","--show-current")=="topic"
    (root/"new.txt").write_text("work\n")
    press("r")
    see("new.txt")
    press("Z","shelf","Enter","y")
    see("Save stash complete")
    assert not (root/"new.txt").exists(), (git("status","--short"),git("stash","list"))
    press("z")
    see("shelf")
    press("a","y")
    see("Apply stash complete")
    assert (root/"new.txt").exists()
    press("z")
    see("shelf")
    press("x","Escape")
    see("Recent commits")
    assert git("stash","list")
    press("z")
    see("shelf")
    press("x","y")
    see("Drop stash complete")
    assert not git("stash","list")
    press("b")
    see("n new branch")
    if "›   main" not in screen():
        press("j")
    press("Enter","y")
    see("Switch branch complete")
    assert git("branch","--show-current")=="main"
    tm("resize-window","-x","47","-y","19")
    press(":","history","Enter")
    see("Recent commits")
    tm("resize-window","-x","130","-y","35")
    press("L")
    see("Keybindings:")
    press("q")
    see("Recent commits")
    quit_app()
    print("OK · staging, unstage, commit, push/pull/fetch, branches, stashes, narrow, LazyGit return")


if __name__=="__main__":
    with tempfile.TemporaryDirectory() as tmp:
        try:
            run(Path(tmp))
        finally:
            tm("kill-server",check=False)
