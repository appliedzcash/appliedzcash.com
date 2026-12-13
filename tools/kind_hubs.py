"""Write the lists of the kind hubs: /tutorials/, /how-to/, /reference/ and /explanation/.

Each page gives its kind in <meta name="doc-kind">. The hub of a kind lists each
page of that kind, in groups by section. The order in a group is the order of the
topics on the home page. The tool writes only the text between the
<!-- kind-hub --> and <!-- /kind-hub --> lines of each hub. The rest of a hub is
written by hand.

Run: python3 tools/kind_hubs.py          (writes the hubs)
     python3 tools/kind_hubs.py --check  (fails when a hub is out of date)
"""

import re
import sys
from html import escape, unescape
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HUBS = {"tutorial": "tutorials", "how-to": "how-to", "reference": "reference", "explanation": "explanation"}
# The groups of each hub, in order. A page outside these sections, for example /plan/, goes in "Other".
SECTIONS = [("basics", "Basics"), ("patterns", "Patterns"), ("wishlist", "Wishlist"), ("reference", "Reference")]
START, END = "<!-- kind-hub -->", "<!-- /kind-hub -->"

home = (ROOT / "index.html").read_text(encoding="utf-8")


def home_position(path):
    # The topic of a subpage has the place of its explanation on the home page.
    parts = path.split("/")
    topic = "/".join(parts[:2]) + "/" if len(parts) > 2 else path
    found = home.find(f'href="{topic}"')
    return found if found >= 0 else len(home)


def pages_by_kind():
    found = {kind: [] for kind in HUBS}
    for page in sorted(ROOT.glob("**/index.html")):
        rel = page.parent.relative_to(ROOT).as_posix() + "/"
        if rel.split("/")[0] in ("demo", "mockups", "_site", "node_modules"):
            continue
        text = page.read_text(encoding="utf-8")
        kind = re.search(r'<meta name="doc-kind" content="([^"]*)"', text)
        if not kind or kind.group(1) not in HUBS:
            continue
        h1 = re.sub(r"<[^>]+>", "", re.search(r"<h1>(.*?)</h1>", text, re.S).group(1)).strip()
        description = unescape(re.search(r'<meta name="description" content="([^"]*)"', text).group(1))
        found[kind.group(1)].append((rel, unescape(h1), description))
    return found


def render(kind, pages):
    groups = []
    for slug, name in SECTIONS + [("", "Other")]:
        if slug:
            items = [p for p in pages if p[0].startswith(slug + "/")]
        else:
            items = [p for p in pages if p[0].split("/")[0] not in dict(SECTIONS)]
        # The /reference/ hub lists the pages of its own section above the markers, by hand.
        if kind == "reference" and slug == "reference":
            continue
        if not items:
            continue
        items.sort(key=lambda p: (home_position(p[0]), p[0]))
        lines = [f'      <h2 id="{slug or "other"}">{name}</h2>', '      <ul class="pattern-list">']
        for rel, title, description in items:
            href = "../" + rel
            lines += [
                "        <li>",
                f'          <a href="{href}">{escape(title, quote=False)}</a>',
                f"          <p>{escape(description, quote=False)}</p>",
                "        </li>",
            ]
        lines.append("      </ul>")
        groups.append("\n".join(lines))
    return "\n".join(groups)


def main():
    check = "--check" in sys.argv[1:]
    stale = []
    for kind, pages in pages_by_kind().items():
        hub = ROOT / HUBS[kind] / "index.html"
        text = hub.read_text(encoding="utf-8")
        start, end = text.index(START), text.index(END)
        new = text[: start + len(START)] + "\n" + render(kind, pages) + "\n      " + text[end:]
        if new != text:
            stale.append(hub.relative_to(ROOT).as_posix())
            if not check:
                hub.write_text(new, encoding="utf-8")
    if check and stale:
        print("Out of date: " + ", ".join(stale) + ". Run python3 tools/kind_hubs.py.")
        sys.exit(1)
    for name in stale:
        print(f"Wrote {name}")


if __name__ == "__main__":
    main()
