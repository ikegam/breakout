#!/usr/bin/env python3
"""Rebuild index.html from the Game Vibes copy: inline three.js, add link-card metadata."""
import pathlib
VIBES = pathlib.Path.home() / 'Games/vibes'
BASE = 'https://ikegam.github.io/breakout'
DESC = 'ブロックを全部崩しながらハイスコアを目指す3Dブロック崩し。ブラウザでそのまま遊べます。'
src = (VIBES / 'breakout/index.html').read_text()
three = (VIBES / 'three.min.js').read_text()
assert '</script' not in three
def sub(old, new):
    global src
    assert src.count(old) == 1, old
    src = src.replace(old, new)
sub('<script src="../three.min.js"></script>', '<script>' + three + '</script>')
sub('<meta name="description"', f'''<meta property="og:type" content="website">
<meta property="og:title" content="BREAKOUT — 3Dブロック崩し">
<meta property="og:description" content="{DESC}">
<meta property="og:image" content="{BASE}/og.png">
<meta property="og:url" content="{BASE}/">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:title" content="BREAKOUT — 3Dブロック崩し">
<meta name="twitter:description" content="{DESC}">
<meta name="twitter:image" content="{BASE}/og.png">
<link rel="icon" href="icon.svg" type="image/svg+xml">
<meta name="description"''')
sub('canvas { display: block; }', 'canvas { display: block; touch-action: none; }')
sub('<html lang="en">', '<html lang="ja">')
pathlib.Path(__file__).with_name('index.html').write_text(src)
