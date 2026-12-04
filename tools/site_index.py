"""Write the three machine indexes of the site: sitemap.xml, llms.txt and llms-full.txt.

The deploy step runs this tool. The sections and the page order come from the
home page, and the hub of each section comes first. The sitemap also has each
top-level page outside the sections, for example /plan/. The date of a sitemap
entry is the date of the last commit that changed the page, so the checkout
needs the full history. The text of llms.txt is the og:title and the
description of each page. The text of llms-full.txt is the <main> text of each
page, as markdown. The plan page puts llms-full.txt in its prompt.
Run: python3 tools/site_index.py <output folder>
"""

import re
import subprocess
import sys
from html import unescape
from html.parser import HTMLParser
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SITE = "https://appliedzcash.com/"


def meta(text, attribute, name):
    return unescape(re.search(rf'<meta {attribute}="{name}" content="([^"]*)"', text).group(1))


def last_change(path):
    log = ["git", "log", "-1", "--format=%cs", "--", path + "index.html"]
    return subprocess.run(log, cwd=ROOT, capture_output=True, text=True, check=True).stdout.strip()


# <sup> and <sub> text in Unicode: 2<sup>88</sup> is 2⁸⁸ and μ<sub>j</sub> is μⱼ.
SCRIPTS = {
    "sup": ("^", str.maketrans("0123456789+-−=()ni", "⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻⁻⁼⁽⁾ⁿⁱ")),
    "sub": ("_", str.maketrans("0123456789+-−=()aehijklmnoprstuvx", "₀₁₂₃₄₅₆₇₈₉₊₋₋₌₍₎ₐₑₕᵢⱼₖₗₘₙₒₚᵣₛₜᵤᵥₓ")),
}


def script_text(text, tag):
    # A character with no Unicode form gives the whole text as ^(text) or _(text).
    mark, table = SCRIPTS[tag]
    if all(ord(c) in table for c in text):
        return text.translate(table)
    return f"{mark}({text})"


class MainText(HTMLParser):
    """The text of the <main> element of a page, as markdown.

    A diagram becomes the text of its <desc>. <sup> and <sub> become Unicode. The
    demos, the forms, the kicker and the page navigation are left out.
    """

    BLOCK = {"h1": "# ", "h2": "## ", "h3": "### ", "h4": "#### ", "p": "", "li": "- ", "dt": "- ", "dd": "  ",
             "figcaption": "", "tr": "| ", "desc": "Diagram: "}
    SKIP_TAGS = {"script", "style", "nav", "button", "select", "textarea", "label", "output"}
    SKIP_CLASSES = {"demo", "kicker", "edit"}
    VOID = {"br", "hr", "img", "input", "wbr", "source"}

    def __init__(self):
        super().__init__()
        # One entry for each open element: (tag, state). The state is False (keep), "svg" (keep only <desc>) or True (skip).
        self.stack = []
        self.blocks = []
        self.text = []
        self.prefix = [""]
        self.pre = False
        self.cells = 0
        self.script_start = 0  # The place in self.text where the open <sup> or <sub> starts.

    def flush(self):
        text = re.sub(r"\s+", " ", "".join(self.text)).strip()
        if text:
            self.blocks.append(self.prefix[-1] + text + (" |" if self.prefix[-1] == "| " else ""))
        self.text = []

    def handle_starttag(self, tag, attrs):
        parent = self.stack[-1][1] if self.stack else False
        classes = set((dict(attrs).get("class") or "").split())
        if parent is True or tag in self.SKIP_TAGS or classes & self.SKIP_CLASSES:
            state = True
        elif parent == "svg" or tag == "svg":
            state = False if tag == "desc" else "svg"
        else:
            state = False
        if tag not in self.VOID:
            self.stack.append((tag, state))
        if state:
            return
        if tag in self.BLOCK:
            self.flush()
            self.prefix.append(self.BLOCK[tag])
            self.cells = 0
        elif tag == "pre":
            self.flush()
            self.pre = True
        elif tag in ("th", "td"):
            if self.cells:
                self.text.append(" | ")
            self.cells += 1
        elif tag == "code" and not self.pre:
            self.text.append("`")
        elif tag == "strong":
            self.text.append("**")
        elif tag in SCRIPTS:
            self.script_start = len(self.text)

    def handle_endtag(self, tag):
        tags = [open_tag for open_tag, _ in self.stack]
        if tag not in tags:
            return
        # An end tag also closes each element that is open inside it.
        while self.stack:
            open_tag, state = self.stack.pop()
            if not state:
                self.close(open_tag)
            if open_tag == tag:
                break

    def close(self, tag):
        if tag in self.BLOCK:
            self.flush()
            self.prefix.pop()
        elif tag == "pre":
            self.blocks.append("```\n" + "".join(self.text).strip("\n") + "\n```")
            self.text = []
            self.pre = False
        elif tag == "code" and not self.pre:
            self.text.append("`")
        elif tag == "strong":
            self.text.append("**")
        elif tag in SCRIPTS:
            inner = "".join(self.text[self.script_start:]).strip()
            del self.text[self.script_start:]
            self.text.append(script_text(inner, tag))

    def handle_data(self, data):
        if not (self.stack and self.stack[-1][1]):
            self.text.append(data)


def main_text(page):
    parser = MainText()
    parser.feed(re.search(r'<main id="main">(.*)</main>', page, re.S).group(1))
    parser.flush()
    return "\n\n".join(parser.blocks)


home = (ROOT / "index.html").read_text()


def position(path):
    section = home.find(f'<h2 id="{path.split("/")[0]}">')
    found = home.find(f'href="{path}"', section)
    return found if found >= 0 else len(home)


# A section is an <h2> of the home page with the id of a page folder.
sections = []
for folder, heading in re.findall(r'<h2 id="([a-z0-9-]+)">([^<]*)</h2>', home):
    paths = [f"{folder}/{page.parent.name}/" for page in ROOT.glob(f"{folder}/*/index.html")]
    if paths:
        # The hub of a section comes first.
        hub = [f"{folder}/"] if (ROOT / folder / "index.html").is_file() else []
        sections.append((unescape(heading), hub + sorted(paths, key=position)))
section_paths = [path for _, paths in sections for path in paths]

out = Path(sys.argv[1]).resolve()

# The deploy step writes to _site/ in the checkout. That folder is the output, not a page.
top_pages = sorted(
    f"{page.parent.name}/"
    for page in ROOT.glob("*/index.html")
    if f"{page.parent.name}/" not in section_paths and page.parent.resolve() != out
)

sitemap = ['<?xml version="1.0" encoding="UTF-8"?>', '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">']
for path in [""] + section_paths + top_pages:
    date = last_change(path)
    lastmod = f"<lastmod>{date}</lastmod>" if date else ""
    sitemap.append(f"  <url><loc>{SITE}{path}</loc>{lastmod}</url>")
sitemap.append("</urlset>")
(out / "sitemap.xml").write_text("\n".join(sitemap) + "\n")

llms = [f"# {meta(home, 'property', 'og:site_name')}", "", f"> {meta(home, 'name', 'description')}"]
for heading, paths in sections:
    llms += ["", f"## {heading}", ""]
    for path in paths:
        page = (ROOT / path / "index.html").read_text()
        llms.append(f"- [{meta(page, 'property', 'og:title')}]({SITE}{path}): {meta(page, 'name', 'description')}")
(out / "llms.txt").write_text("\n".join(llms) + "\n")

full = llms[:3] + ["", "This file has the full text of each page. A diagram is given as its text description. The demos are left out."]
for path in section_paths:
    full += ["", "---", "", f"Page: {SITE}{path}", "", main_text((ROOT / path / "index.html").read_text())]
(out / "llms-full.txt").write_text("\n".join(full) + "\n")
