"""Write the machine indexes of the site: sitemap.xml, llms.txt, llms-brief.txt, llms-full.txt and search.json.

The deploy step runs this tool. The sections and the page order come from the
home page, and the hub of each section comes first. The sitemap also has each
top-level page outside the sections, for example /plan/. The date of a sitemap
entry is the date of the last commit that changed the page, so the checkout
needs the full history. The text of llms.txt is the og:title and the
description of each page. The text of llms-full.txt is the <main> text of each
page, as markdown. llms-brief.txt is the same text without the sections in
BRIEF_LEAVES_OUT and without the tutorials and the how-to pages. The plan page puts llms-brief.txt in the plan prompt, and the
cited pages of llms-full.txt in the check prompt.
The ZIPs and the protocol specification in Simplified Technical English are in
zips/. These pages have other file names and no home page list, so the tool reads them apart: each one
has an entry in sitemap.xml and llms.txt, and one entry in search.json with the
start of its text. They are not in llms-full.txt or llms-brief.txt.
Run: python3 tools/site_index.py <output folder>
"""

import json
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
    log = ["git", "log", "-1", "--format=%cs", "--", path if path.endswith(".html") else path + "index.html"]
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
        self.blocks = []  # (the id of the <h2> section, or "" before the first <h2>; the markdown text)
        self.section = ""
        self.text = []
        self.prefix = [""]
        self.pre = False
        self.cells = 0
        self.script_start = 0  # The place in self.text where the open <sup> or <sub> starts.

    def flush(self):
        text = re.sub(r"\s+", " ", "".join(self.text)).strip()
        if text:
            self.blocks.append((self.section, self.prefix[-1] + text + (" |" if self.prefix[-1] == "| " else "")))
        self.text = []

    def handle_starttag(self, tag, attrs):
        parent = self.stack[-1][1] if self.stack else False
        attributes = dict(attrs)
        classes = set((attributes.get("class") or "").split())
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
            if tag == "h2":
                self.section = attributes.get("id", "")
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
            self.blocks.append((self.section, "```\n" + "".join(self.text).strip("\n") + "\n```"))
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


# The <h2> sections that llms-brief.txt leaves out: how a design works, its spec and its demo.
BRIEF_LEAVES_OUT = {"mechanism", "spec", "spec-parts", "demo", "toy-example", "comparison", "transparent-multisig",
                    "what-each-signature-shows"}


def main_text(page, leave_out=frozenset()):
    parser = MainText()
    parser.feed(re.search(r'<main id="main">(.*)</main>', page, re.S).group(1))
    parser.flush()
    kept = [text for section, text in parser.blocks if section not in leave_out]
    left_out = [text[3:] for section, text in parser.blocks if section in leave_out and text.startswith("## ")]
    if left_out:
        kept.append(f"Not in this short version: {', '.join(left_out)}. The full page is at its URL.")
    return "\n\n".join(kept)


home = (ROOT / "index.html").read_text()


def position(path):
    section = home.find(f'<h2 id="{path.split("/")[0]}">')
    found = home.find(f'href="{path}"', section)
    return found if found >= 0 else len(home)


# A section is an <h2> of the home page with the id of a page folder.
sections = []
for folder, heading in re.findall(r'<h2 id="([a-z0-9-]+)">([^<]*)</h2>', home):
    pages = (*ROOT.glob(f"{folder}/*/index.html"), *ROOT.glob(f"{folder}/*/*/index.html"))
    paths = [page.parent.relative_to(ROOT).as_posix() + "/" for page in pages]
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
    and 'name="robots" content="noindex"' not in page.read_text()
)

# The STE pages: each ZIP, then each section of the protocol specification. zips/index.html is in top_pages.
STE = "zips/"
STE_HEADING = "ZIPs and protocol specification in Simplified Technical English"
ste_top = {"index.html", "rules.html"}
ste_pages = [f"{STE}{page.name}" for page in sorted((ROOT / STE).glob("*.html")) if page.name not in ste_top]
ste_pages += [f"{STE}rules.html"] + [f"{STE}protocol/{page.name}" for page in sorted((ROOT / STE).glob("protocol/*.html"))]


def ste_title(page):
    return unescape(re.sub(r" \(STE\) \| Applied Zcash$| \| Applied Zcash$", "", re.search(r"<title>(.*?)</title>", page, re.S).group(1)))


def ste_start(page, limit=400):
    """The start of the text of an STE page: the abstract of a ZIP, or the first text after the notice."""
    body = re.search(r'<main id="main">(.*)</main>', page, re.S).group(1)
    abstract = re.search(r'<section id="abstract">(.*?)</section>', body, re.S)
    body = abstract.group(1) if abstract else re.sub(r'<p class="ste-note">.*?</p>|<h1.*?</h1>|<pre>.*?</pre>|<nav.*?</nav>', " ", body, flags=re.S)
    body = re.sub(r"<h2.*?</h2>", " ", body, flags=re.S)
    text = re.sub(r"\s+", " ", unescape(re.sub(r"<[^>]+>", " ", body))).strip()
    return text if len(text) <= limit else text[:limit].rsplit(" ", 1)[0] + " …"


sitemap = ['<?xml version="1.0" encoding="UTF-8"?>', '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">']
for path in [""] + section_paths + top_pages + ste_pages:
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
# write_pages below uses only the first three lines of llms, so the STE list comes last.
head = llms[:]
llms += ["", f"## {STE_HEADING}", "",
         f"- [{ste_title((ROOT / STE / 'index.html').read_text())}]({SITE}{STE}): {meta((ROOT / STE / 'index.html').read_text(), 'name', 'description')}"]
llms += [f"- [{ste_title((ROOT / path).read_text())}]({SITE}{path})" for path in ste_pages]
(out / "llms.txt").write_text("\n".join(llms) + "\n")
llms = head


# scripts/plan.js finds each page by the line "---", a blank line and "Page: <URL>".
# A page gives its kind in <meta name="doc-kind">. A tutorial and a how-to are steps, so the short file leaves them out.
def write_pages(name, intro, leave_out=frozenset(), leave_out_kinds=frozenset()):
    text = llms[:3] + ["", intro]
    for path in section_paths:
        page = (ROOT / path / "index.html").read_text()
        kind = re.search(r'<meta name="doc-kind" content="([^"]*)"', page)
        if kind and kind.group(1) in leave_out_kinds:
            continue
        text += ["", "---", "", f"Page: {SITE}{path}", "", main_text(page, leave_out)]
    (out / name).write_text("\n".join(text) + "\n")


write_pages("llms-full.txt", "This file has the full text of each page. A diagram is given as its text description. The demos are left out.")
write_pages("llms-brief.txt", "This file has a short version of each page: the summary, the problem, the use cases, the costs and the limits. The mechanism, the spec and the demo of each page are in llms-full.txt. The tutorials and the how-to pages are also in llms-full.txt.", BRIEF_LEAVES_OUT, {"tutorial", "how-to"})


# search.json: one entry for each <h2> section of each page, and one for the text before the first <h2>.
# scripts/search.js loads it on /search/. The keys are short to keep the file small:
# u = URL path with the anchor, t = title of the page, h = heading of the section, k = kind of the page,
# p = place of the page (section › topic), x = text of the section.
SECTION_NAMES = {"basics": "Basics", "patterns": "Patterns", "wishlist": "Wishlist", "reference": "Reference"}


def h1_text(page):
    found = re.search(r"<h1>(.*?)</h1>", page, re.S)
    return unescape(re.sub(r"<[^>]+>", "", found.group(1))).strip() if found else ""


def place(path):
    parts = path.strip("/").split("/")
    names = [SECTION_NAMES.get(parts[0], "")]
    if len(parts) > 2 and (ROOT / parts[0] / parts[1] / "index.html").is_file():
        names.append(h1_text((ROOT / parts[0] / parts[1] / "index.html").read_text()))
    return " › ".join(name for name in names if name)


def plain(markdown):
    return re.sub(r"\s+", " ", re.sub(r"[`*]|^#+ |^- |\| ", "", markdown, flags=re.M)).strip()


entries = []
for path in section_paths + top_pages:
    page = (ROOT / path / "index.html").read_text()
    kind = re.search(r'<meta name="doc-kind" content="([^"]*)"', page)
    if not kind:
        continue  # A hub has no kind. Search finds its pages.
    parser = MainText()
    parser.feed(re.search(r'<main id="main">(.*)</main>', page, re.S).group(1))
    parser.flush()
    title = h1_text(page)
    groups = {}
    order = []
    for section, text in parser.blocks:
        if section not in groups:
            groups[section] = []
            order.append(section)
        groups[section].append(text)
    for section in order:
        texts = groups[section]
        heading = plain(texts[0]) if section and texts[0].startswith("## ") else ""
        body = " ".join(plain(text) for text in (texts[1:] if heading else texts))
        if not body and not heading:
            continue
        if not section:
            body = re.sub(r"^" + re.escape(title) + r"\s*", "", body)
        entries.append({"u": path + (f"#{section}" if section else ""), "t": title, "h": heading, "k": kind.group(1),
                        "p": place(path), "x": body})
for path in ste_pages:
    page = (ROOT / path).read_text()
    entries.append({"u": path, "t": ste_title(page), "h": "", "k": "reference", "p": "ZIPs in STE", "x": ste_start(page)})
(out / "search.json").write_text(json.dumps(entries, ensure_ascii=False, separators=(",", ":")) + "\n")
