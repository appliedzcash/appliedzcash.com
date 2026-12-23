"""Check that the shared chrome is the same on every page.

Each page copies the header, the footer and the shared <head> links. This check
fails when one copy drifts. It also checks that the deploy step copies each
top-level folder that a page links to, and that the social card of each page
is a file in the repo. It checks the kind and the topic tabs of each page of a
topic. Run: python3 tools/check_chrome.py
"""

import posixpath
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# The pages in zips/ (the ZIPs in Simplified Technical English) have a different head and footer, and other file names.
# The end of this tool compares their header, skip link and site script. tools/ste/check.py examines their text.
pages = sorted(page for page in {
    *ROOT.glob("index.html"), *ROOT.glob("*/index.html"), *ROOT.glob("*/*/index.html"),
    *ROOT.glob("*/*/*/index.html"), *ROOT.glob("404.html"),
} if page.relative_to(ROOT).parts[0] != "zips")


def normalize(block):
    # Relative ("../../", "./") and absolute ("/") paths to the site root become one form.
    block = re.sub(r'(href|src)="(?:\.\./)*(?:\./)?/?', r'\1="', block)
    return re.sub(r"\s+", " ", block).strip()


def part(text, pattern):
    match = re.search(pattern, text, re.S)
    return normalize(match.group(0)) if match else None


SHARED = {
    "header": r"<header>.*?</header>",
    "footer": r"<footer>.*?</footer>",
    "head links": r'<link rel="icon".*?<link rel="apple-touch-icon"[^>]*>',
    "font preload": r'<link rel="preload"[^>]*>',
    "site script": r'<script type="module" src="[./]*scripts/site\.js"></script>',
    "skip link": r'<a class="skip" href="#main">[^<]*</a>',
}

errors = []
reference = {}
for page in pages:
    text = page.read_text()
    name = page.relative_to(ROOT)
    if '<main id="main">' not in text:
        errors.append(f"{name}: no <main id=\"main\">")
    for key, pattern in SHARED.items():
        value = part(text, pattern)
        if value is None:
            errors.append(f"{name}: no {key}")
            continue
        reference.setdefault(key, (name, value))
        first, expected = reference[key]
        if value != expected:
            errors.append(f"{name}: {key} differs from {first}")

# The deploy step copies a fixed list. Each local folder that a page links to must be on it.
workflow = (ROOT / ".github/workflows/pages.yml").read_text()
copied = set(re.search(r"cp -r ([^\n]*) _site/", workflow).group(1).split())
linked = set()
for page in pages:
    # Resolve each local link from the folder of the page, then take the top folder of the site.
    base = page.parent.relative_to(ROOT).as_posix()
    for href in re.findall(r'(?:href|src)="(?![a-z]+:|#|//)([^"#?]+)', page.read_text()):
        target = posixpath.normpath(href.lstrip("/") if href.startswith("/") else posixpath.join(base, href))
        top = target.split("/")[0]
        if "/" in target and re.fullmatch(r"[a-z0-9-]+", top):
            linked.add(top)
tracked = set(subprocess.run(["git", "ls-files"], cwd=ROOT, capture_output=True, text=True).stdout.split())
for folder in sorted(linked):
    if any(t.startswith(folder + "/") for t in tracked) and folder not in copied:
        errors.append(f"pages.yml: the deploy step does not copy {folder}/")

# The social card of each page must be a file in the repo. Make the cards with tools/og_cards.py.
for page in pages:
    cards = re.findall(r'og:image" content="https://appliedzcash\.com/([^"]*)', page.read_text())
    section = page.relative_to(ROOT).parts[0]
    if section in ("basics", "patterns", "wishlist", "reference", "tutorials", "how-to", "explanation", "search") and len(cards) != 1:
        errors.append(f"{page.relative_to(ROOT)}: expected one og:image")
    for card in cards:
        if not (ROOT / card).is_file():
            errors.append(f"{page.relative_to(ROOT)}: no file {card}")

# A page of a topic with two or more pages has topic tabs. Such a page gives its kind, and each tab is a page.
KINDS = {"tutorial", "how-to", "reference", "explanation"}
for page in pages:
    text = page.read_text()
    name = page.relative_to(ROOT)
    kind = re.search(r'<meta name="doc-kind" content="([^"]*)"', text)
    tabs = re.search(r'<nav class="topic-tabs".*?</nav>', text, re.S)
    if kind and kind.group(1) not in KINDS:
        errors.append(f"{name}: the doc-kind {kind.group(1)} is not one of {', '.join(sorted(KINDS))}")
    if (tabs or len(name.parts) == 4) and not kind:
        errors.append(f"{name}: no <meta name=\"doc-kind\">")
    if len(name.parts) == 4 and not tabs:
        errors.append(f"{name}: no topic tabs")
    for href in re.findall(r'href="([^"]*)"', tabs.group(0) if tabs else ""):
        if not (page.parent / href / "index.html").is_file():
            errors.append(f"{name}: the tab {href} is not a page")

# Each page of a topic has the same tabs. The folder of the explanation is the shortest path of the topic.
topics = {}
for page in pages:
    tabs = re.search(r'<nav class="topic-tabs".*?</nav>', page.read_text(), re.S)
    if tabs:
        targets = frozenset((page.parent / href).resolve() for href in re.findall(r'href="([^"]*)"', tabs.group(0)))
        topics.setdefault(min(targets), set()).add(targets)
for root, sets in sorted(topics.items()):
    if len(sets) > 1:
        errors.append(f"{root.relative_to(ROOT)}: the pages of this topic have different tabs")

# The pages in zips/ have the same header, skip link and site script as the other pages.
ste_pages = sorted((*ROOT.glob("zips/*.html"), *ROOT.glob("zips/protocol/*.html")))
for page in ste_pages:
    text = page.read_text()
    name = page.relative_to(ROOT)
    if '<main id="main">' not in text or '<body class="ste">' not in text:
        errors.append(f"{name}: no <body class=\"ste\"> or no <main id=\"main\">")
    for key in ("header", "skip link", "site script"):
        if part(text, SHARED[key]) != reference[key][1]:
            errors.append(f"{name}: {key} differs from {reference[key][0]}")

if errors:
    print("\n".join(errors))
    sys.exit(1)
print(f"Shared chrome is the same on {len(pages)} pages and on {len(ste_pages)} pages of zips/.")
