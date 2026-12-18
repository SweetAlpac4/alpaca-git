"""Isolated tmux integration. No GitHub credentials, network, or actual remote writes."""
from datetime import date, timedelta
import json
import os
from pathlib import Path
import shlex
import subprocess
import tempfile
import time
from smoke import tm, see, press, quit_app, screen

BINARY = Path(__file__).resolve().parents[1] / "target/release/alpaca-git"
FAKE = r'''#!/usr/bin/python3
import sys, os, json
from pathlib import Path
home = Path(os.environ['HOME'])
a = sys.argv[1:]
if a[:2] == ['api','user']:
    print((home/'user').read_text())
elif a[:2] == ['api','-X'] or a[:2] == ['auth','switch']:
    with (home/'sent').open('a') as f:
        print(json.dumps([a,sys.stdin.read()]),file=f)
    if a[0]=='auth': (home/'user').write_text(a[-1])
elif a[1].startswith('user/repos'):
    print('[{"full_name":"cat/work","description":"PRIVATE-BODY"}]')
elif a[1]=='repos/cat/work':
    print(json.dumps(dict(full_name='cat/work',description='Project guide',visibility='public',default_branch='main',language='Rust',forks_count=3,stargazers_count=11,updated_at='2026-12-16T00:00:00Z')))
elif a[1].startswith('repos/cat/work/commits?'):
    print(json.dumps([dict(sha='1234567890',commit=dict(author=dict(name='Cat',date='2026-12-16T12:30:00Z'),message='Display the selected branch'))]))
elif a[1].startswith('repos/cat/work/branches?'):
    print('[{"name":"topic/new","commit":{"sha":"fedcba"}}]')
elif a[1]=='repos/cat/work/contents/?ref=topic%2Fnew':
    print('[{"name":"src","type":"dir","path":"src"}]')
elif a[1]=='repos/cat/work/contents/src?ref=topic%2Fnew':
    print('[{"name":"sample.rs","type":"file","path":"src/sample.rs"}]')
elif a[1]=='repos/cat/work/contents/src/sample.rs?ref=topic%2Fnew':
    print('{"name":"sample.rs","content":"Zm4gbWFpbigpIHt9Cg=="}')
elif a[1]=='repos/cat/work/readme?ref=main':
    import base64
    text='# Overview\n\n**A guide**\n\n- [x] Task\n\n[Website](https://example.org)'
    print(json.dumps(dict(name='README.md',content=base64.b64encode(text.encode()).decode())))
elif a[1].endswith('/issues/42'):
    print(json.dumps(dict(title='Review widgets',number=42,user={'login':'cat'},state='open',
          body='Sample text',repository_url='https://api.github.com/repos/cat/test')))
elif '/actions/runs?' in a[1]:
    print('{"workflow_runs":[{"id":78,"display_title":"Unit tests","status":"completed","conclusion":"failure"}]}')
elif '/jobs?' in a[1]:
    print('{"jobs":[]}')
elif '/workflows?' in a[1]:
    print('{"workflows":[{"id":9,"name":"Check","state":"active"}]}')
elif a[1].startswith('notifications'):
    print('[{"id":"456","unread":true,"repository":{"full_name":"cat/test"},"subject":{"title":"Hello","type":"Issue","url":"https://api.github.com/repos/cat/test/issues/42"},"reason":"mention"}]')
elif a[1]=='graphql':
    calendar = home/'calendar.json'
    if not calendar.exists(): sys.exit(1)
    print(calendar.read_text())
elif a[1]=='user': print('{"login":"cat"}')
else: print('[]')
'''


def run(home):
    (home/'gh').write_text(FAKE)
    (home/'edit').write_text('#!/bin/sh\nprintf "%s" "$DRAFT" > "$1"\n')
    for p in ['gh','edit']:
        (home/p).chmod(0o700)
    (home/'user').write_text('cat')
    (home/'sent').touch()
    def start(*args, draft="Sample response"):
        command = shlex.join(['env','-i',f'HOME={home}',f'PATH={home}', 'TERM=tmux-256color',
            'LANG=C.UTF-8','EDITOR=edit',f'DRAFT={draft}', str(BINARY), *args])
        tm('new-session','-d','-x','126','-y','31','exec '+command)
        see('Offline') if '--offline' in args else see('Connected')
    def sent():
        return [json.loads(line) for line in (home/'sent').read_text().splitlines()]
    def confirm(key, endpoint, method):
        before=sent()
        press(key)
        page=see('Confirm')
        assert endpoint in page and '@cat' in page, page
        assert sent()==before
        press('y')
        see('Done')
        req=sent()[-1]
        assert req[0][2:4]==[method,endpoint],req
        return req[1]
    (home/'.config/alpaca-git').mkdir(parents=True)
    config=home/'.config/alpaca-git/config.toml'
    config.write_text('username="cat"')
    start('repos')
    see('cat/work')
    press('f')
    see('Added favorite')
    quit_app()
    db=home/'.local/share/alpaca-git/workspace.sqlite3'
    assert db.parent.stat().st_mode & 0o077 == 0
    assert b'PRIVATE-BODY' not in db.read_bytes()
    start('repos','--offline')
    see('cat/work')
    press('c')
    see('Connect first')
    tm('resize-window','-x','45','-y','15')
    press('h')
    see('Workspace')
    press('l')
    see('cat/work')
    tm('resize-window','-x','18','-y','7')
    see('Enlarge terminal')
    tm('resize-window','-x','86','-y','24')
    press('l')
    see('cat/work')
    quit_app()
    config.write_text('username="other"')
    start('repos','--offline')
    assert 'cat/work' not in see('No items')
    quit_app()
    start("repos","--repo","cat/work")
    see("Latest commit")
    see("12345678")
    press("j","Enter")
    contents=see("A guide")
    assert "**" not in contents and "☑" in contents
    press("i")
    see("Open link")
    press("Escape")
    see("A guide")
    press("B")
    see("topic/new")
    press("Enter")
    see("Latest commit")
    see("topic/new")
    press("Enter")
    see("src")
    press("Enter")
    see("sample.rs")
    tm("resize-window","-x","46","-y","19")
    press("Enter")
    see("fn main()")
    press("Escape")
    see("src")
    quit_app()
    start("issues","--repo","cat/test", draft="Title\nDescription")
    body=confirm('n','repos/cat/test/issues','POST')
    assert json.loads(body)['title']=='Title'
    quit_app()
    start("prs","--repo","cat/test", draft="Title\nbranch\nmain\nDetails")
    body=confirm('n','repos/cat/test/pulls','POST')
    assert json.loads(body)['base']=='main'
    quit_app()
    (home/'sent').write_text('')
    start("issues","cat/test#42")
    see('Review widgets')
    press('X')
    see('Confirm')
    press('Escape')
    assert not sent()
    body=confirm('c','repos/cat/test/issues/42/comments','POST')
    assert json.loads(body)['body']=='Sample response'
    confirm('X','repos/cat/test/issues/42','PATCH')
    press('U')
    see('Confirm')
    before=sent()
    (home/'user').write_text('other')
    press('y')
    see('Account changed')
    assert sent()==before
    (home/'user').write_text('cat')
    press('t','Enter')
    see('cat/test#42')
    quit_app()
    start("prs","cat/test#42")
    confirm('V','repos/cat/test/pulls/42/reviews','POST')
    confirm('M','repos/cat/test/pulls/42/merge','PUT')
    quit_app()
    start('actions','--repo','cat/test',draft='{"ref":"dev","inputs":{"dry":"yes"}}')
    press("j","Enter")
    see("Artifacts")
    confirm('R','repos/cat/test/actions/runs/78/rerun-failed-jobs','POST')
    confirm('X','repos/cat/test/actions/runs/78/cancel','POST')
    press('Escape')
    see('Workflows')
    press('k','Enter')
    see('Check')
    press('Enter')
    see('Connected')
    confirm('d','repos/cat/test/actions/workflows/9/dispatches','POST')
    quit_app()
    start('inbox')
    confirm('m','notifications/threads/456','PATCH')
    press('Enter')
    see('Review widgets')
    press('A','other','Enter')
    see('Confirm')
    press('y')
    see('@other')
    quit_app()
    print('OK · mocked issue, comment, PR, review, account guard, tracking, actions, inbox and switch')

    levels = ("NONE", "FIRST_QUARTILE", "SECOND_QUARTILE", "THIRD_QUARTILE", "FOURTH_QUARTILE")
    days = [dict(date=(date(2025, 1, 1) + timedelta(days=i)).isoformat(),
                 contributionCount=i % 5, contributionLevel=levels[i % 5])
            for i in range(365)]
    calendar = dict(totalContributions=730,
                    weeks=[dict(contributionDays=days[i:i+7]) for i in range(0, len(days), 7)])
    config.write_text('username="cat"')
    (home/'user').write_text('cat')
    (home/'calendar.json').write_text(json.dumps(dict(data=dict(viewer=dict(
        login='cat', contributionsCollection=dict(contributionCalendar=calendar))))))
    start('hub')
    see('730 contributions')
    quit_app()
    start('hub', '--offline')

    def marks():
        chart = [line for line in screen().splitlines()
                 if line.lstrip().startswith(('Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'))]
        assert chart and any('◆' in line for line in chart), chart
        cells = ''.join(line.lstrip()[5:] for line in chart)
        assert set('·▁▂▃▄').issubset(cells) and '█' not in cells, chart

    see('◆ 2025-12-31   4 contributions')
    marks()
    press('Up', 'Up', 'Up', 'Up')
    see('◆ 2025-12-27   0 contributions')
    marks()
    press('End')
    tm('resize-window', '-x', '46', '-y', '15')
    press('w')
    see('Dec')
    marks()
    press('Left', 'Up')
    see('◆ 2025-12-23   1 contributions')
    marks()
    tm('resize-window', '-x', '30', '-y', '10')
    press('End')
    see('◆ 2025-12-31')
    marks()
    quit_app()
    print('OK · Garden glyphs, selection, resize and navigation from offline cache')


if __name__ == '__main__':
    with tempfile.TemporaryDirectory() as root:
        try:
            run(Path(root))
        finally:
            tm('kill-server', check=False)
