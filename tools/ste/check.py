#!/usr/bin/env python3
"""Check STE pages against the measurable writing rules and against their source.

Usage: check.py --upstream <zcash/zips clone> [-v] [page.html ...]

With no pages given, every page under zips/ is checked.
The program reads each source at the commit of its page. The clone must have each commit of sources.txt.
The rules are in zips/rules.html. Exit status is 1 when any page has an error.
"""
import argparse
import collections
import functools
import pathlib
import re
import subprocess
import sys
from html.parser import HTMLParser

sys.dont_write_bytecode = True   # the import of relink.py adds no cache folder to the repository
import relink  # noqa: E402

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
SITE = ROOT / "zips"
TOP = ("index.html", "rules.html")   # pages of the section that are not a ZIP

MAX_WORDS = 25
MAX_STEP_WORDS = 20
MAX_SENTENCES = 6

VOID = {"meta", "link", "br", "hr", "img", "input", "col", "wbr"}
PROSE = {"p", "li", "dd", "td", "th", "figcaption", "caption"}
SKIP = {"pre", "script", "style", "h1", "h2", "h3", "h4", "h5", "h6", "dt"}

# Source word (regex) -> STE replacement. Matches rules.html section 3.
REPLACE = [
    (r"\b(should|shall|ought)\b", "must, or 'we recommend that'"),
    (r"\bmay\b", "can"),
    (r"\b(might|could|would)\b", "can, or simple present"),
    (r"\b(allow|enable|permit)(s|ed|ted|d)?\b", "let"),
    (r"\bensure(s|d)?\b|\bguarantee(s|d)?\s+that\b", "make sure"),
    (r"\bperform(s|ed)?\b", "do"),
    (r"\bprovide(s|d)?\b", "give, supply"),
    (r"\b(require|need)(s|d|ed)?\b", "must, necessary"),
    (r"\b(obtain|acquire)(s|ed|d)?\b", "get"),
    (r"\butilize(s|d)?\b", "use"),
    (r"\bwhether\b", "if"),
    (r"\bwhich\b", "that"),
    (r"\bhowever\b", "but"),
    (r"\b(therefore|hence)\b", "thus"),
    (r"\bprior to\b", "before"),
    (r"\bin order to\b", "to"),
    (r"\b(e\.g\.|i\.e\.|etc\.)", "for example, that is, and other items"),
    (r"\b\w+n[’']t\b|\b\w+[’'](ll|re|ve)\b", "the full words"),
]
IRREGULAR = "been|done|given|known|made|seen|sent|set|shown|taken|written|kept|put|read|found|got"
VERB_FORMS = [
    (rf"\b(is|are|was|were|am|be|been)\s+(not\s+)?(?!(?:no|some|any|every)thing\b)\w+ing\b",
     "progressive form: use a simple tense"),
    (rf"\b(has|have|had)\s+(not\s+)?(\w+ed|{IRREGULAR})\b", "perfect form: use a simple tense"),
]
# Rules section 4: an action verb needs an actor. A thing as the subject of an action verb is an error.
# Heuristic: a thing noun directly before an action verb, with number agreement.
THINGS = """zip rule field section table page document specification text value feature list proposal protocol
    upgrade option flag attribute change note mechanism design approach scheme format constant parameter limit
    height network consensus standard draft site mark link transaction fee formula policy revision algorithm
    cap calculation padding block key address commitment nullifier proof signature description statement pool
    chain function type symbol notation definition encoding message header script threshold window version
    process status category requirement overview""".split()
ACTIONS = """give let tell show say make remove reject replace describe define specify recommend explain
    prevent enforce introduce propose add want decide create send take keep obey try put get supply choose
    pay implement reveal prove spend produce determine protect carry expect assume treat ignore accept
    validate verify compute calculate receive identify indicate denote represent""".split()
# These verbs are also nouns ("nullifier sets", "block limits"), so they count only before an object.
AMBIGUOUS = "set use check limit control count aim handle help store support".split()
IRREGULAR_PAST = "gave|told|said|took|chose"
OBJECT = r"(?:the|a|an|this|these|that|those|its|their|each|every|all|any|no|some|one|two|it|them|us|you|how|what|if|to|only|more|less|CODE|MATH|\d+)"
MODAL = r"(?:can|must|cannot|will|does not|do not|must not|can not)"


def _s(word):
    if re.search(r"[^aeiou]y$", word):
        return word[:-1] + "ies"
    return word + ("es" if re.search(r"(s|x|ch|sh)$", word) else "s")


def _alt(words):
    return "|".join(sorted(words, key=len, reverse=True))


_base = _alt(ACTIONS) + "|(?:" + _alt(AMBIGUOUS) + r")(?=\s+" + OBJECT + r"\b)"
_third = _alt(map(_s, ACTIONS)) + "|(?:" + _alt(map(_s, AMBIGUOUS)) + r")(?=\s+" + OBJECT + r"\b)"
# The thing must head the subject: it follows a clause start, with no preposition or verb in between.
_bound = (r"(?:^|[,;:(]\s*|\b(?:and|but|or|that|if|when|because|then|thus|as|after|before|while|where|so|"
          r"since|until|unless|although)\s+)")
_det = r"(?:(?:the|a|an|this|these|those|that|each|every|its|their|some|any|no|all|only)\s+)*"
_mod = (r"(?:(?!(?:of|to|for|in|on|at|with|from|than|by|who|is|are|was|were|has|have|can|must|will|"
        + _alt(ACTIONS + AMBIGUOUS) + "|" + _alt(map(_s, ACTIONS + AMBIGUOUS)) + r")\b)[\w’'-]+\s+){0,3}?")
_post = r"(?:\s+of\s+(?:[\w’'-]+\s+){0,3}?[\w’'-]+)?"
_gap = r"(?:\s+CODE|\s+MATH|\s+\d+)?\s+(?:also\s+|always\s+|then\s+|only\s+)?"
PERSONIFY = re.compile(
    rf"{_bound}{_det}{_mod}(?:{_alt(THINGS)}){_post}{_gap}(?:(?:{_third})|{MODAL}\s+(?:{_base})|{IRREGULAR_PAST})\b"
    rf"|{_bound}{_det}{_mod}(?:{_alt(map(_s, THINGS))}){_post}{_gap}(?:(?:{MODAL}\s+)?(?:{_base})|{IRREGULAR_PAST})\b",
    re.I)
PASSIVE = re.compile(rf"\b(is|are|was|were|be|been)\s+(not\s+)?(\w+ly\s+)?(\w+ed|{IRREGULAR})\b")

KW_UPPER = re.compile(
    r"\b(MUST NOT|SHALL NOT|SHOULD NOT|NOT RECOMMENDED|MUST|SHALL|SHOULD|REQUIRED|RECOMMENDED|MAY|OPTIONAL)\b")
KW_LOWER = re.compile(r"\b(must|should|shall|may)\b")
MATH = re.compile(r"\\\((.+?)\\\)|\\\[(.+?)\\\]", re.S)


def norm(s):
    return re.sub(r"\s+", " ", s).strip()


def norm_math(s):
    s = norm(s)
    while s.endswith("\\!"):
        s = s[:-2].rstrip()
    return s


class Page(HTMLParser):
    """Collects prose blocks, math, code, key word marks, ids and links."""

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.stack = []        # (tag, kind, buffer) where kind is prose|skip|inline
        self.skip = 0
        self.blocks = []       # (tag, is_step, text)
        self.code, self.pre, self.kw = set(), [], collections.Counter()
        self.errata, self.erratum = set(), False   # source typos that the page repairs
        self.verb, self.verb_text = 0, []          # text inside class="verbatim" elements
        self.ids, self.links, self.source = set(), [], None
        self.code_buf = None

    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        if a.get("id"):
            self.ids.add(a["id"])
        if tag == "meta" and a.get("name") == "ste-source":
            self.source = a.get("content")
        if tag in ("a", "link", "script", "img") and (a.get("href") or a.get("src")):
            self.links.append(a.get("href") or a.get("src"))
        if tag in VOID:
            return
        cls = (a.get("class") or "").split()
        skipping = tag in SKIP or "verbatim" in cls or (tag == "a" and "ref" in cls)
        if skipping:
            self.skip += 1
        if tag == "pre":
            self.pre.append("")
        if tag == "code" and (not self.skip or self.verb) and not any(t == "pre" for t, _, _, _ in self.stack):
            self.code_buf = ""
            self.erratum = "erratum" in cls
        if tag == "span" and "kw" in cls and not self.skip:
            self.kw[a.get("data-bcp14", "?")] += 1
        step = tag == "li" and any(t == "ol" and "procedure" in c for t, _, _, c in self.stack)
        self.stack.append((tag, skipping, [] if tag in PROSE else None, cls))
        self.verb += "verbatim" in cls
        if tag in PROSE:
            self.blocks_step = step

    def handle_endtag(self, tag):
        if tag in VOID:
            return
        while self.stack:
            t, skipping, buf, cls = self.stack.pop()
            if skipping:
                self.skip -= 1
            self.verb -= "verbatim" in cls
            if t == "code" and self.code_buf is not None:
                (self.errata if self.erratum else self.code).add(norm(self.code_buf))
                self.code_buf = None
                self._add(" CODE ")
            if buf is not None and not self.skip:
                step = t == "li" and any(x == "ol" and "procedure" in c for x, _, _, c in self.stack)
                self.blocks.append((t, step, "".join(buf)))
            if t == tag:
                break

    def _add(self, text):
        for _, _, buf, _ in reversed(self.stack):
            if buf is not None:
                buf.append(text)
                return

    def handle_data(self, data):
        if self.stack and self.stack[-1][0] == "pre":
            self.pre[-1] += data
        elif any(t == "pre" for t, _, _, _ in self.stack):
            self.pre[-1] += data
        if self.verb:
            self.verb_text.append(data)
        if self.code_buf is not None:
            self.code_buf += data
            return
        if self.skip:
            return
        self._add(data)


def sentences(text):
    """Split a prose block into sentences, the way rules.html section 4 counts them."""
    out = []
    inner = re.findall(r"\(([^()]*)\)", text)
    text = re.sub(r"\([^()]*\)", " ", text)
    for chunk in [text] + inner:
        for s in re.split(r"(?<=[.!?:])\s+", norm(chunk)):
            if re.search(r"\w", s):
                out.append(s)
    return out


def words(sentence):
    return re.findall(r"[A-Za-z0-9_](?:[\w’'\-/.]|,(?=\d))*", sentence)


def check_prose(page, verbose):
    errors, passive = [], 0
    math = set()
    for tag, step, raw in page.blocks:
        for m in MATH.finditer(raw):
            math.add(norm_math(m.group(1) or m.group(2)))
        text = MATH.sub(" MATH ", raw)
        sents = sentences(text)
        if tag == "p" and len(sents) > MAX_SENTENCES:
            errors.append(f"paragraph has {len(sents)} sentences (max {MAX_SENTENCES}): {norm(text)[:70]}...")
        limit = MAX_STEP_WORDS if step else MAX_WORDS
        for s in sents:
            n = len(words(s))
            if n > limit:
                errors.append(f"sentence has {n} words (max {limit}): {s}")
            plain = re.sub(r"\b(CODE|MATH)\b", " ", s)
            low = plain[:1].lower() + plain[1:]
            for rx, fix in REPLACE:
                m = re.search(rx, low)
                if m:
                    errors.append(f"word '{m.group(0)}' (use: {fix}): {s}")
            for rx, why in VERB_FORMS:
                m = re.search(rx, low, re.I)
                if m:
                    errors.append(f"'{m.group(0)}' is a {why}: {s}")
            m = PERSONIFY.search(s)
            if m:
                errors.append(f"'{norm(m.group(0))}' gives an action verb to a thing (name the actor, or use a state verb): {s}")
            hits = PASSIVE.findall(low)
            passive += len(hits)
            if hits and verbose:
                print(f"    passive? {s}")
    return errors, passive, math


def strip_blocks(text, is_rst):
    """Return (prose, literal_lines, math) for a ZIP source file."""
    math, literal, prose = [], set(), []
    lines = text.splitlines()
    i = 0
    while i < len(lines):
        line = lines[i]
        indent = len(line) - len(line.lstrip())
        fence = re.match(r"\s*(```|~~~)", line)
        if not is_rst and fence:
            i += 1
            while i < len(lines) and not lines[i].lstrip().startswith(fence.group(1)):
                literal.add(lines[i].strip())
                i += 1
            i += 1
            continue
        if not is_rst and line.strip().startswith("$$"):
            body = line.strip()[2:]
            while "$$" not in body and i + 1 < len(lines):
                i += 1
                body += "\n" + lines[i]
            body, _, rest = body.partition("$$")
            math.append(body.rstrip())
            if rest.strip():
                prose.append(rest)   # text after the closing $$ on the same line
            i += 1
            continue
        directive = re.match(r"\s*\.\. ([\w-]+)::\s*(.*)$", line) if is_rst else None
        opens = is_rst and (directive or line.rstrip().endswith("::"))
        if opens:
            name = directive.group(1) if directive else None
            if not directive:
                prose.append(line.rstrip()[:-1])
            body, j = [], i + 1
            while j < len(lines) and (not lines[j].strip() or len(lines[j]) - len(lines[j].lstrip()) > indent):
                body.append(lines[j])
                j += 1
            if name == "math":
                math.append((directive.group(2) + "\n" + "\n".join(body)).strip())
            elif name in (None, "code", "code-block", "sourcecode", "raw", "highlight", "hightlight"):
                literal.update(b.strip() for b in body)
            else:
                prose.extend(body)   # note, figure, table directives hold prose
            i = j
            continue
        prose.append(line)
        i += 1
    return "\n".join(prose), literal, math


def check_source(page, upstream, math):
    errors, info = [], []
    path, _, commit = page.source.partition("@")
    src = pathlib.PurePosixPath(path)
    commit = relink.full_commit(commit)
    if not commit:
        return errors, info   # check_notice reports it
    text = source_text(upstream, commit, path)
    if text is None:
        return [f"source file is missing: {page.source}"], info
    if src.suffix == ".md":
        text = re.sub(r"(?m)^\s*>\s?", "", text)        # a block quote keeps its content
    all_lines = {l.strip() for l in text.splitlines()}
    for block in page.pre:
        for line in block.splitlines():
            if line.strip() and line.strip() not in all_lines:
                errors.append(f"<pre> line is not in the source: {line.strip()[:80]}")
    if src.suffix not in (".rst", ".md"):
        info.append("source is LaTeX: math, code and key word comparison skipped")
        return errors, info
    is_rst = src.suffix == ".rst"
    prose, _, src_math = strip_blocks(text, is_rst)
    prose = "\n\n".join(p for p in re.split(r"\n\s*\n", prose) if not re.search(r"(is|are) to be interpreted as described in", norm(p)))
    prose = re.split(r"\n(?:#+ References|References\n[=\-]+)\s*\n", prose)[0]
    prose = re.sub(r"(?m)^(\[\^[^\]]+\]:|\.\. \[#[^\]]+\]).*$", "", prose)   # reference definitions
    prose = re.sub(r"(?m)^\s*([=\-`~^\"'#*+.:_])\1{2,}\s*$", "", prose)   # rst heading underlines

    if not is_rst:
        prose = prose.replace("\\`", " ")   # an escaped backtick is text, not the start of a code span
    # Code spans come first: a span can show markup such as :math:`...` as an example.
    src_code = [m.group(1) for m in re.finditer(r"``(.+?)``(?!`)", prose, re.S)]   # a code span can go over two lines
    prose = re.sub(r"``.+?``(?!`)", " ", prose, flags=re.S)
    # In an rst table, a :math: role can go over two or more rows of a cell: remove the cell borders.
    src_math += [re.sub(r"\s*\|[ \t]*\n[ \t]*\|(?:[ \t]*\|)*[ \t]*", " ", m.group(1)) for m in re.finditer(r":math:`([^`]+)`", prose)]
    prose = re.sub(r":math:`[^`]+`", " ", prose)
    src_math += [m.group(1) for m in re.finditer(r"(?<![\\$])\$(?!\s)([^$]{1,400}?)(?<![\s\\])\$(?!\d)", prose)]
    prose = re.sub(r"(?<![\\$])\$(?!\s)[^$]{1,400}?(?<![\s\\])\$(?!\d)", " ", prose)
    if not is_rst:
        src_code += [m.group(1) for m in re.finditer(r"`([^`\n]+)`", prose)]
        prose = re.sub(r"`[^`\n]+`", " ", prose)
    if is_rst:
        src_code += [m.group(1) for m in re.finditer(r"(?<![:`\w])`([^`\n<>]+)`(?![_`\w])", prose)]

    waived = {norm_math(x) for x in page.errata} | page.errata
    for m in sorted({norm_math(x) for x in src_math} - math - waived):
        if any(e and e in m for e in waived):      # the page repairs a typo inside this expression
            continue
        errors.append(f"source math is missing from the page: {m[:90]}")
    for c in sorted({norm(x) for x in src_code} - page.code - waived):
        errors.append(f"source code item is missing from the page: {c[:90]}")

    quoted = " ".join(page.verb_text)
    math = math | {norm_math(m.group(1) or m.group(2)) for m in MATH.finditer("".join(page.verb_text))}
    page.kw.update(m.group(1) for m in KW_UPPER.finditer(quoted))
    page.kw.update(m.group(1) for m in KW_LOWER.finditer(quoted))
    want = collections.Counter(m.group(1) for m in KW_UPPER.finditer(prose))
    want.update(m.group(1) for m in KW_LOWER.finditer(prose))
    for k in sorted(set(want) | set(page.kw)):
        if page.kw[k] < want[k]:
            errors.append(f"key word {k}: source has {want[k]}, page marks {page.kw[k]}")
    info.append("key words source/page: " + (", ".join(f"{k} {want[k]}/{page.kw[k]}" for k in sorted(set(want) | set(page.kw))) or "none"))
    info.append(f"math {len(set(map(norm_math, src_math)))} source, {len(math)} page; code {len(set(src_code))} source, {len(page.code)} page")
    return errors, info


def check_links(page, path):
    errors = []
    for href in page.links:
        if re.match(r"[a-z]+:", href, re.I):
            continue
        target, _, frag = href.partition("#")
        if not target:
            if frag and frag not in page.ids:
                errors.append(f"link to a missing id: #{frag}")
        elif not (path.parent / target).exists():
            errors.append(f"link to a missing file: {href}")
    return errors


def git(upstream, *args):
    """The output of a git command in the source clone, or None when the command fails."""
    run = subprocess.run(["git", "-C", str(upstream), "-c", "log.showSignature=false", *args], capture_output=True)
    return run.stdout.decode("utf-8") if run.returncode == 0 else None


@functools.lru_cache
def source_text(upstream, commit, path):
    """The text of a source file at a commit of sources.txt, or None when there is no such file."""
    return git(upstream, "cat-file", "blob", f"{commit}:{path}")


def check_notice(text, source):
    """The page has one ste-note with the source sentence of relink.py, for a commit of sources.txt."""
    shown = re.sub(r"<!--.*?-->", "", text, flags=re.S)
    commit = relink.source_commit(shown)
    if not commit or (source or "").partition("@")[2] != commit or shown.count('name="ste-source"') != 1:
        return ["the page does not have one ste-source tag with a path and a commit of 10 to 40 hexadecimal digits"]
    if not relink.full_commit(commit):
        return [f"ste-source commit {commit} is not in sources.txt"]
    errors = []
    sentence = relink.source_sentence(commit)
    if shown.count('<p class="ste-note">') != 1 or sentence not in shown \
            or relink.with_source(shown) != shown or relink.with_source(text) != text:
        errors.append(f'the source sentence is not correct before "The <a" of the ste-note (run relink.py): {sentence}')
    return errors


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--upstream", type=pathlib.Path, required=True)
    ap.add_argument("-v", action="store_true", help="list the sentences that look passive")
    ap.add_argument("pages", nargs="*", type=pathlib.Path)
    args = ap.parse_args()
    pages = args.pages or sorted(p for p in SITE.glob("*.html") if p.name not in TOP) \
        + sorted(SITE.glob("protocol/*.html")) + [SITE / "rules.html", SITE / "index.html"]
    failed = 0
    unused = set() if args.pages else set(relink.SOURCES)
    times = {}
    for commit, date in relink.SOURCES.items():
        found = git(args.upstream, "log", "-1", "--format=%cs %ct", commit)
        if not found:
            sys.exit(f"ERROR the source clone does not have commit {commit}: {args.upstream}")
        actual, times[commit] = found.split()
        if date != actual:
            print(f"FAIL the date of commit {commit[:10]} in sources.txt is {date}: the date in the clone is {actual}")
            failed = 1
    if not times:
        sys.exit("ERROR sources.txt has no commit")
    newest = max(times, key=lambda commit: int(times[commit]))
    names = (git(args.upstream, "ls-tree", "--name-only", newest, "zips/") or "").split()
    count = sum(name.endswith((".rst", ".md")) for name in names)
    if count != relink.SOURCE_ZIP_FILES:
        print(f"FAIL SOURCE_ZIP_FILES in relink.py is {relink.SOURCE_ZIP_FILES}: commit {newest[:10]} has {count}")
        failed = 1
    for path in pages:
        page = Page()
        text = path.read_text(encoding="utf-8")
        page.feed(text)
        errors, passive, math = check_prose(page, args.v)
        info = []
        if page.source:
            e, info = check_source(page, args.upstream, math)
            errors += e
        if page.source or path.resolve() not in [SITE / name for name in TOP]:
            errors += check_notice(text, page.source)
            unused.discard(relink.full_commit(relink.source_commit(text)))
        errors += check_links(page, path)
        print(f"{'FAIL' if errors else 'ok  '} {path.relative_to(ROOT) if path.is_relative_to(ROOT) else path}"
              f"  ({len(errors)} errors, {passive} passive to review)")
        for line in info:
            print(f"    {line}")
        for e in errors:
            print(f"    ERROR {e}")
        failed += bool(errors)
    for commit in sorted(unused):
        print(f"FAIL sources.txt has commit {commit[:10]}, and no page is from it")
        failed += 1
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
