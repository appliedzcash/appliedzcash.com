#!/usr/bin/env python3
"""Point ZIP links at STE pages that exist, and rebuild the ZIP list of the index page.

Usage: relink.py
A link to https://zips.z.cash/zip-NNNN becomes a relative link when site/zips/zip-NNNN.html exists.
The link to a page's own source in its ste-note stays on zips.z.cash.
"""
import pathlib
import re

SITE = pathlib.Path(__file__).resolve().parent / "site"
ZIPS = SITE / "zips"


def main():
    have = {f.stem for f in ZIPS.glob("*.html")}
    changed = 0
    for page in ZIPS.glob("*.html"):
        text = page.read_text(encoding="utf-8")

        def local(m):
            return f'href="{m.group(1)}.html{m.group(2) or ""}"' if m.group(1) in have else m.group(0)

        new = re.sub(r'href="https://zips\.z\.cash/((?:zip|draft)-[\w-]+?)(#[^"]*)?"', local, text)
        own = re.escape(f'href="{page.stem}.html"')
        new = re.sub(r'(<p class="ste-note">.*?)' + own,
                     lambda m: m.group(1) + f'href="https://zips.z.cash/{page.stem}"', new, count=1, flags=re.S)
        if new != text:
            page.write_text(new, encoding="utf-8")
            changed += 1
    items = []
    for page in sorted(ZIPS.glob("*.html")):
        title = re.search(r"<h1[^>]*>(.*?)</h1>", page.read_text(encoding="utf-8"), re.S)
        items.append(f'<li><a href="zips/{page.name}">{re.sub(chr(92) + "s+", " ", title.group(1))}</a></li>')
    index = SITE / "index.html"
    text = index.read_text(encoding="utf-8")
    text = re.sub(r'(<h2>ZIPs</h2>\n<ul class="verbatim">\n).*?(</ul>)',
                  lambda m: m.group(1) + "\n".join(items) + "\n" + m.group(2), text, flags=re.S)
    index.write_text(text, encoding="utf-8")
    print(f"relinked {changed} pages; the index lists {len(items)} ZIP pages")


if __name__ == "__main__":
    main()
