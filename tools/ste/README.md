# ZIPs and protocol specification in Simplified Technical English

The Zcash protocol specification and the ZIPs, rewritten in ASD-STE100 Simplified Technical English (STE). The pages are in `zips/` at the repository root (HTML and CSS, KaTeX for math). The deploy step copies that folder to https://appliedzcash.com/zips/. These pages have the header, the footer, the fonts and the stylesheet of the site (`styles/main.css`, the part for `.ste`). They have their own writing rules: `zips/rules.html`, and not `.github/copilot-instructions.md`.

This work started in the `appliedzcash/zcash-ste` repository. Its commit history is in this repository, with each file at its path here.

Status: in progress. The source is `zcash/zips`. Each page has its own source commit, and `sources.txt` has the list of these commits. Commit `c41951cc43` (2026-11-19) has 144 ZIP files. Done: all 144 ZIP files (118 with a second review and the 26 reserved or withdrawn stubs), and sections 1 to 8 and appendices A and B of the protocol specification (sections 4.1.4 to 8 and the appendices with a second review). Each Consensus ZIP also has a final audit. The acknowledgements, the change history and the list of theorems of the specification are not in the scope.

## Layout

| Path | What it is |
|---|---|
| `zips/rules.html` | The writing rules. This page is the brief for every conversion. |
| `zips/zip-NNNN.html` | One page for each ZIP. `zip-0203.html` is the reference example. |
| `zips/protocol/<section>.html` | One page for each top-level section and each appendix of the specification. |
| `zips/protocol/macros.js` | KaTeX definitions for the macros of `protocol.tex`. |
| `zips/katex/` | KaTeX 0.16.33, copied from the npm package. The pages load no file from a different host. |
| `zips/LICENSES.txt` | The licenses of the source documents. |
| `tools/ste/check.py` | The gate. This program measures the STE rules and compares each page with its source, at the source commit of the page. |
| `tools/ste/sources.txt` | The source commits of the pages. Each line has a full commit of `zcash/zips` and its date. |
| `tools/ste/relink.py` | Run it after new pages arrive. It makes links to existing STE pages relative and rebuilds the ZIP groups of the index from the Status and Category fields (`group_of`). It also writes the source commit and its date in the notice of each ZIP page and specification page. |

## Check

The Pages workflow runs the check for each pull request. To run it on your computer, get each commit of `sources.txt` first:

```bash
git init -q "$TMPDIR/zips" && git -C "$TMPDIR/zips" fetch -q --depth 1 https://github.com/zcash/zips.git $(cut -d ' ' -f 1 tools/ste/sources.txt)
```

```bash
python3 tools/ste/check.py --upstream "$TMPDIR/zips"
```

A page passes when the checker prints `ok`. Add `-v` to list the sentences that look passive, then review each one.

## Page format

Copy the head and the frame of `zips/zip-0203.html`. For a specification page, copy `zips/protocol/concepts.html`. These rules apply to each page:

- The head has the title with ` | Applied Zcash` at its end, a `<meta name="description">`, a `<link rel="canonical">` with the full URL of the page (`https://appliedzcash.com/zips/<name>.html`), the `og:` tags and the icons. Change the title, the description and the URL in each of them.
- The last three lines of the head load the font, `styles/main.css` and `scripts/site.js`. They come after the KaTeX tags.
- The frame is `<body class="ste">`, the skip link, the `<header>` of the site, `<main id="main">`, the breadcrumbs and the `<footer>`. Copy them with no changes. `tools/check_chrome.py` compares the header with the other pages of the site.
- Use the classes that the reference example uses. Their styles are in `styles/main.css`. Add no `<style>` element and no second stylesheet.
- A link to a ZIP page is `zip-NNNN.html` from a ZIP page and `../zip-NNNN.html` from a specification page. A link to a specification page is `protocol/<section>.html` from a ZIP page.
- `<meta name="ste-source" content="<path in zcash/zips>@<commit>">` holds the path of the source file.
- The first paragraph is the `ste-note` notice. It starts with "This page is an unofficial Simplified Technical English version of" and has a link to the source page on zips.z.cash. Its second sentence has the source commit and the date of that commit. `relink.py` writes that sentence from the `ste-source` tag and `sources.txt`. It puts the sentence before the words "The <a" of the notice. The checker compares the date of each commit in `sources.txt` with the source clone.
- Each section is a `<section id="...">`. The id is the upstream anchor: the heading in lowercase with hyphens for a ZIP, the LaTeX label for the specification. Docutils drops leading digits and punctuation from an id (the heading `1. Header` has the id `header`).
- Inline math is `\( ... \)` and display math is `\[ ... \]`. Copy the LaTeX from the source. Escape `<` and `&` for HTML.
- Include the three KaTeX tags only on a page that has math. The tags load the copy in `zips/katex/`.
- Inline code is `<code>`. A literal block is `<pre>`. The ZIP header block is a `<pre>`.
- A replaced BCP 14 key word is `<span class="kw" data-bcp14="MUST" tabindex="0">must</span>`. The attribute holds the source word in its source case.
- A citation is `<a class="ref" href="#name">[name]</a>`. The reference list is `<section id="references" class="verbatim">` with a `<dl class="refs">`.
- Put `class="verbatim"` on an element that holds copied source text (a quoted title, a table of values). The checker skips that element.
- A procedure is `<ol class="procedure">`. Each step is a command of 20 words or fewer.
- A link to a document that has an STE page is relative. A link to any other document goes to `https://zips.z.cash/`.
- A name with a description (a status, a category, a field) is a `<dl>`. A checklist with no fixed order stays a `<ul>` of commands.
- Display math is in its own `<p>`. A collapsed block of the source stays a `<details>` with a `verbatim` summary.
- A second "must" or "we recommend that" from a split sentence gets its own key word mark.
- `macros.js` can contain helper macros that other macros call. A macro that KaTeX cannot express as a string is a function.
- Added context is an `<aside class="context">` after the paragraph that it explains. It starts with `<p class="context-label">Context</p>` and ends with `<p class="context-src verbatim">From: <a href="...">origin</a></p>`. A page with asides loads `<script defer src="context.js"></script>` in its head (`../context.js` on a specification page). The script puts an icon at the end of the explained text and shows the aside in a side panel; without the script, the aside stays inline. Write it in STE, with no key words. Check each claim against the source; the source wins a disagreement. A conversion or a review keeps the asides.
- Protocol specification pages only: the pages show the NU7 variant of the source (all network upgrades on). A cross-reference to a section that the site has is a relative link to its label; a cross-reference to any other label goes to the source PDF. A `bytefield` diagram inside a formula is a macro with one `\fbox` for each box; a diagram outside a formula is a `table.bitlayout`. A data type in a table is `<code>`. Only the BCP 14 macros of the source get a key word mark.
- Protocol specification pages only: text inside a network upgrade wrapper of `protocol.tex` keeps the color of that upgrade. `\sapling{...}` becomes `<span class="nu-sapling">...</span>`. The classes are `nu-sapling`, `nu-blossom`, `nu-heartwood`, `nu-canopy`, `nu-nu5`, `nu-nu6`, `nu-nu6-1`, `nu-nu6-2`, `nu-nu6-3` and `nu-nu7`. Inside math, the wrapper macro in `macros.js` is `\htmlClass{nu-...}{#1}`, and the page passes `trust: true` to KaTeX.

## Convert a ZIP

The source is `zips/<name>.rst` or `zips/<name>.md` in the upstream clone. The output is `zips/<name>.html` in this repository. Edit only that file.

The clone from the "Check" section has no files in its folder. To read a source, run `git -C <clone> show <commit>:zips/<name>.rst`. For a new page, use the newest commit in `sources.txt`. For a review, use the commit in the `ste-source` tag of the page.

1. Read `zips/rules.html` in full. The rules are binding.
2. Read `zips/zip-0203.html` next to its source `zips/zip-0203.rst`. This pair is the reference example.
3. Read the whole source ZIP.
4. Write the page with these priorities, in order:
   1. Meaning. Each requirement, number, condition, exception, rationale and note of the source stays, with the same scope and the same actor. If a rewrite puts the scope of a requirement at risk, keep the structure of the source sentence and split it only at a safe point. Add an actor only when the context makes the actor certain.
   2. Verbatim content (rules section 2).
   3. Strict STE for all prose (rules sections 3 and 4).
5. Run `python3 tools/ste/check.py --upstream <clone> -v zips/<name>.html` until the checker prints `ok`.
6. Read each sentence that `-v` marks `passive?`. Make it active when the source has an actor.
7. Read the page for an action verb on a thing. The checker finds only the simple cases.
8. Do one fidelity read. Go through the source section by section and confirm that each normative statement has its equivalent on the page.
9. Report in 200 words or fewer: the checker line, new terms for the term list, each place where a rule and the meaning were in conflict, and each checker error that you think is false.

Source details:

- A BCP 14 key word in capital letters uses the table in rules section 5. A key word in small letters gets the meaning of the sentence and a mark.
- In the place of the BCP 14 paragraph of the source, write exactly: `<p>On this page, STE words are in the place of the BCP 14 key words of the source. Refer to the <a href="rules.html#keywords">key word table</a>.</p>` Keep the other definitions of terms around it.
- In rst, `|br|` is a line break, `[#name]_` is a citation, `.. math::` is display math, and a block after `::` is a `<pre>`. A table stays a table.
- An image keeps its file name. Copy it from the clone: `git -C <clone> show <commit>:zips/<image> > zips/<image>`.
- A future tense in a Final ZIP becomes the simple present tense.
- Text that the ZIP quotes from a different document (a replacement text for the protocol specification, a rule of a different ZIP) stays verbatim in a `<blockquote class="verbatim">`. The checker counts the key words in it.
- A "should" in small letters becomes "we recommend that" or a command, with a mark. "Must" is too strong for it.
- For a Markdown source, the upstream anchor is the MultiMarkdown form: the heading in lowercase with the spaces removed (`## Issuance Calculation` has the id `issuancecalculation`).
- If the checker reports an error that you think is false, keep the best wording and report the error.
- If the source has a typo in math, code or citation markup (a label with no reference entry, a reference entry with the wrong label), write the repaired form on the page. Then add a `<section id="source-errata">` before the references. In a list, give each source typo as `<code class="erratum">` with its source line number. The checker accepts these items. A typo in prose gets no erratum: write the correct word. But if the correction changes the object that a sentence names (for example, the source names a Spend description and the correct object is an Output description), add an erratum for it. If the correct form of a rule is not certain, keep the source text and report the item.

## Review a page

A second writer reviews each page against its source and repairs the page. Edit only that page.

1. Read `zips/rules.html` and the two sections above.
2. Read the source ZIP in full, then the page in full.
3. Compare section by section. For each normative statement of the source, find its statement on the page. Confirm the same scope, the same actor, the same numbers, the same conditions and the same exceptions. Confirm that rationale, notes and open questions are all there.
4. Find added content: an actor that the context does not make certain, a fact, a stronger or weaker modal. Repair each one.
5. Find the errors that the checker cannot measure: an action verb on a thing, a word that has a simpler STE word, two terms for one concept, a sentence that has two topics, a series of three or more items in a sentence.
6. Confirm the format: section ids, citations, key word marks, math and code copied with no changes.
7. Repair each problem on the page. Then run the gate until the checker prints `ok`.
8. Report in 150 words or fewer: the number of repairs for each class (meaning, added content, actor rule, STE words, format), the three most important repairs, each item that needs a decision, and a grade from A to D for the page before your repairs.

## Update a page

The source of a page can change after the source commit of the page. Update the pages one by one or in small groups.

1. Add the full commit of the newer source and its date to `sources.txt`, if they are not there.
2. Run the first command of the "Check" section again. It gets the new commit in the source clone.
3. Read the change: `git -C <clone> diff <old commit> <new commit> -- <path>`. The path is in the `ste-source` tag of the page.
4. If the output removes the full file, the source can have a new name. To find it, run `git -C <clone> diff -M --name-status <old commit> <new commit>`. Then compare the two files: `git -C <clone> diff <old commit>:<old path> <new commit>:<new path>`.
5. Write each change on the page. Obey the rules for a conversion.
6. Write the new commit in the `ste-source` tag of the page.
7. If the source has a new name, give the page the same name. Then change the title of the page, its URLs, its source path and the links to it.
8. Run `python3 tools/ste/relink.py`. It writes the new commit and its date in the notice.
9. Run the check for all pages.
10. If the checker shows a different number of ZIP files, write that number in `SOURCE_ZIP_FILES` of `relink.py`.
11. If the checker says that no page is from an older commit, remove that commit from `sources.txt`.
12. If you did step 10 or step 11, do steps 8 and 9 again.
13. Get a review of the page by a second writer.
