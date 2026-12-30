#!/usr/bin/env python3
"""Point ZIP links at STE pages that exist, and rebuild the ZIP list of the index page.

Usage: relink.py
A link to https://zips.z.cash/zip-NNNN becomes a relative link when zips/zip-NNNN.html exists.
The link to a page's own source in its ste-note stays on zips.z.cash.
The ste-note of each page gets a sentence with the source commit from the ste-source tag of the page.
"""
import pathlib
import re
import sys

SITE = pathlib.Path(__file__).resolve().parent.parent.parent / "zips"
TOP = ("index.html", "rules.html")   # pages of the section that are not a ZIP
SOURCE_ZIP_FILES = 152  # ZIP files at the newest commit of sources.txt. check.py counts them in the clone.
NOTICE = re.compile(r'<p class="ste-note">.*?</p>', re.S)
SENTENCE = re.compile(r"This page is from <code>zcash/zips</code> at commit <code>[^<]*</code> \([^)]*\)\. ?")


def read_sources():
    """The commits of zcash/zips in sources.txt, each with its date. check.py compares them with the clone."""
    sources = {}
    lines = pathlib.Path(__file__).with_name("sources.txt").read_text(encoding="utf-8").splitlines()
    for number, line in enumerate(lines, 1):
        commit, _, date = line.partition(" ")
        if not re.fullmatch(r"[0-9a-f]{40} \d{4}-\d{2}-\d{2}", line) or commit in sources:
            sys.exit(f"ERROR sources.txt line {number}: write one new full commit, one space and its date")
        sources[commit] = date
    return sources


SOURCES = read_sources()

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


def source_commit(text):
    """The commit of the ste-source tag of a page, or None when the page has no correct tag."""
    shown = re.sub(r"<!--.*?-->", "", text, flags=re.S)
    tag = re.search(r'<meta name="ste-source" content="[^"@]+@([0-9a-f]{10,40})"', shown)
    return tag.group(1) if tag else None


def full_commit(commit):
    """The full commit of sources.txt that starts with this commit, or None."""
    return next((full for full in SOURCES if commit and full.startswith(commit)), None)


def source_sentence(commit):
    """The sentence of the ste-note that has the source commit and its date."""
    return f"This page is from <code>zcash/zips</code> at commit <code>{commit}</code> ({SOURCES[full_commit(commit)]})."


def with_source(text):
    """Put the source sentence before "The <a" of the ste-note. All older source sentences go."""
    commit = source_commit(text)
    note = NOTICE.search(text)
    if not full_commit(commit) or not note or "The <a " not in note.group(0):
        return text
    text = SENTENCE.sub("", text)
    return NOTICE.sub(lambda m: m.group(0).replace("The <a ", source_sentence(commit) + " The <a ", 1), text, count=1)


def main():
    changed = 0
    for page in sorted(SITE.glob("protocol/*.html")):
        text = page.read_text(encoding="utf-8")
        if with_source(text) != text:
            page.write_text(with_source(text), encoding="utf-8")
            changed += 1
    pages = sorted(p for p in SITE.glob("*.html") if p.name not in TOP)
    have = {f.stem for f in pages}
    for page in pages:
        text = page.read_text(encoding="utf-8")

        def local(m):
            return f'href="{m.group(1)}.html{m.group(2) or ""}"' if m.group(1) in have else m.group(0)

        new = re.sub(r'href="https://zips\.z\.cash/((?:zip|draft)-[\w-]+?)(#[^"]*)?"', local, text)
        own = re.escape(f'href="{page.stem}.html"')
        new = re.sub(r'(<p class="ste-note">.*?)' + own,
                     lambda m: m.group(1) + f'href="https://zips.z.cash/{page.stem}"', new, count=1, flags=re.S)
        new = with_source(new)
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
    progress = f"<p>ZIPs: this site has {total} pages. The newest source commit has {SOURCE_ZIP_FILES} ZIP files.</p>"
    index = SITE / "index.html"
    text = index.read_text(encoding="utf-8")
    for name, body in (("zips", "\n".join(out)), ("progress", progress)):
        text = re.sub(f"(<!-- {name}:start -->\n).*?(<!-- {name}:end -->)",
                      lambda m: m.group(1) + body + "\n" + m.group(2), text, flags=re.S)
    index.write_text(text, encoding="utf-8")
    print(f"relinked {changed} pages; the index lists {total} ZIP pages")


if __name__ == "__main__":
    main()
