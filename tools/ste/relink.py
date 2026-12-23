#!/usr/bin/env python3
"""Point ZIP links at STE pages that exist, and rebuild the ZIP list of the index page.

Usage: relink.py
A link to https://zips.z.cash/zip-NNNN becomes a relative link when zips/zip-NNNN.html exists.
The link to a page's own source in its ste-note stays on zips.z.cash.
"""
import pathlib
import re

SITE = pathlib.Path(__file__).resolve().parent.parent.parent / "zips"
TOP = ("index.html", "rules.html")   # pages of the section that are not a ZIP
SOURCE_ZIP_FILES = 144  # ZIP files at the source commit

# The groups of the index page, in reading order: (key, label, description).
GROUPS = [
    ("process", "ZIP process",
     "These ZIPs have the rules of the ZIP process. Start here if ZIPs are new to you."),
    ("upgrades", "Network upgrades",
     "These ZIPs are for the deployment of network upgrades. "
     "A deployment ZIP usually has the activation heights and the list of ZIPs in the upgrade."),
    ("consensus", "Consensus rules",
     "These ZIPs contain changes to the rules that all nodes apply to blocks and transactions. "
     "Read them if you work on a node or on the protocol."),
    ("wallets", "Wallets and applications",
     "These ZIPs are for developers of wallets and applications. The subjects include address encodings and fees."),
    ("nodes", "Nodes, RPC and mining",
     "These ZIPs are for operators and developers of nodes and mining software. "
     "The subjects include the peer-to-peer network and RPC interfaces."),
    ("funding", "Funding and governance",
     "These ZIPs are about the funding of development and the decisions of the community. "
     "The ZIPs with Obsolete status are past proposals."),
    ("reserved", "Reserved numbers",
     "The ZIP Editors reserved these numbers. No ZIP is published for them. "
     "Each page has only the header of the source."),
]


def group_of(status, category):
    """The group of a ZIP, from the Status and Category fields of its header."""
    if "Reserved" in status:
        return "reserved"
    if category.startswith("{"):
        return "process"   # the guides and the template for authors have a placeholder Category
    if category == "Consensus / Network":
        return "upgrades"
    if "Process" in category:
        return "funding" if "Consensus" in category else "process"
    if category.startswith("Consensus"):
        return "consensus"
    if "Wallet" not in category and re.search("Network|RPC|Mining", category):
        return "nodes"
    return "wallets"


def main():
    pages = sorted(p for p in SITE.glob("*.html") if p.name not in TOP)
    have = {f.stem for f in pages}
    changed = 0
    for page in pages:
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
    items = {key: [] for key, _, _ in GROUPS}
    for page in pages:
        text = page.read_text(encoding="utf-8")
        title = re.sub(r"\s+", " ", re.search(r"<h1[^>]*>(.*?)</h1>", text, re.S).group(1))
        number, _, name = title.partition(": ") if title.startswith("ZIP ") else ("Draft", "", title)
        status = re.search(r"^Status: (.*)$", text, re.M).group(1)
        category = re.search(r"^Category: (.*)$", text, re.M).group(1)
        words = dict.fromkeys(re.findall(r"[A-Z][a-z]+", re.sub(r"\[.*?\]", "", status)))
        tags = " ".join(f'<span class="st st-{w.lower()}">{w}</span>' for w in words)
        items[group_of(status, category)].append(
            f'<li><a href="{page.name}"><span class="zn">{number}</span> <span class="zt">{name}</span></a> {tags}</li>')
    total = sum(len(v) for v in items.values())
    out = ['<nav class="jump" aria-label="ZIP groups">', "<ul>"]
    out += [f'<li><a href="#g-{key}">{label} ({len(items[key])})</a></li>' for key, label, _ in GROUPS]
    out += ["</ul>", "</nav>"]
    for key, label, text in GROUPS:
        tag, head = ("details", f"<summary>{label} ({len(items[key])})</summary>") if key == "reserved" \
            else ("section", f"<h3>{label}</h3>")
        out += [f'<{tag} class="group" id="g-{key}">', head, f"<p>{text}</p>", '<ul class="doclist verbatim">']
        out += items[key] + ["</ul>", f"</{tag}>"]
    progress = f"<p>ZIPs: {total} of the {SOURCE_ZIP_FILES} source files are on this site.</p>"
    index = SITE / "index.html"
    text = index.read_text(encoding="utf-8")
    for name, body in (("zips", "\n".join(out)), ("progress", progress)):
        text = re.sub(f"(<!-- {name}:start -->\n).*?(<!-- {name}:end -->)",
                      lambda m: m.group(1) + body + "\n" + m.group(2), text, flags=re.S)
    index.write_text(text, encoding="utf-8")
    print(f"relinked {changed} pages; the index lists {total} ZIP pages")


if __name__ == "__main__":
    main()
