#!/usr/bin/env python3
"""The site's page and pictures: tools/site-src into a site folder, with the version, sizes and checksums filled in.
    python3 tools/site-page.py SITE VERSION DATE REPO     what tools/release.sh does, after it wrote SITE/latest.json
    python3 tools/site-page.py --look [PORT]              the page on this computer, http://localhost:8787, with made-up numbers"""
import functools, html, http.server, json, os, shutil, string, sys, tempfile
SRC = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'site-src')


def page(site, v, date, repo):
    plat = json.load(open(os.path.join(site, 'latest.json')))['platforms']
    w, l = plat['windows-x86_64'], plat['linux-x86_64']
    mb = lambda e: f"{e['size'] / 1e6:.1f}&nbsp;MB"
    for f in os.listdir(SRC):
        if not f.endswith('.in'):
            shutil.copy(os.path.join(SRC, f), os.path.join(site, f))
    text = string.Template(open(os.path.join(SRC, 'index.html.in')).read()).substitute(
        v=html.escape(v), date=html.escape(date), repo=repo, win_mb=mb(w), lin_mb=mb(l), win_sha=w['sha256'], lin_sha=l['sha256'])
    open(os.path.join(site, 'index.html'), 'w').write(text)


def look(port):
    class Quiet(http.server.SimpleHTTPRequestHandler):
        def log_message(self, *a): pass
    with tempfile.TemporaryDirectory() as t:
        some = lambda c, n: {'sha256': c * 64, 'size': n}
        json.dump({'platforms': {'windows-x86_64': some('a', 18_000_000), 'linux-x86_64': some('b', 18_000_000)}}, open(t + '/latest.json', 'w'))
        page(t, '2.0.0', '2026-12-27', 'PointOfPressure/casio-unlocked')
        print(f'http://localhost:{port}/  (Ctrl-C ends it; sizes, checksums and downloads are made up)', flush=True)
        try: http.server.ThreadingHTTPServer(('127.0.0.1', port), functools.partial(Quiet, directory=t)).serve_forever()
        except KeyboardInterrupt: pass


if __name__ == '__main__':
    if sys.argv[1] == '--look': look(int(sys.argv[2]) if len(sys.argv) > 2 else 8787)
    else: page(*sys.argv[1:5])
