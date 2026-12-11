# Knowledge base

appliedzcash.com is a knowledge base for builders of apps on Zcash. This file lists the qualities of good knowledge bases. For each quality, it gives the status of this site and the next steps. Use it to plan work. Each open step can become an issue.

For the plan and the site map, read `ROADMAP.md`. For how to send a change, read `CONTRIBUTING.md`.

## Examples

Many builders use these sites as models. Each row gives what the site does well and what this site can use.

| Site | What it does well | What this site can use |
|---|---|---|
| [Stripe Docs](https://docs.stripe.com/) | Each page is for one task. The code samples run as written. Each page links to the next step. | A link to the next step at the end of each page. Code that a builder can copy and run. |
| [MDN Web Docs](https://developer.mozilla.org/) | One page for each concept. Each kind of page has a strict template. Compatibility tables show the support in each browser. Anyone can edit, and reviewers examine each change. | One canonical page for each concept. A template for each kind of page. Wallet support tables in the same shape on each page. |
| [Django documentation](https://docs.djangoproject.com/) | Tutorials, how-to guides, reference and explanation are in different pages ([Diátaxis](https://diataxis.fr/)). | The plan in #151. |
| [ethereum.org](https://ethereum.org/) | Builders and new users start from different entry pages. Volunteers translate the site into many languages. | One entry for builders and one for wallet teams and grant reviewers. Translations, later. |
| [ArchWiki](https://wiki.archlinux.org/) | Users who run the software keep the pages current. Each page is precise about versions and edge cases. | Versions and dates for each claim about software. |
| [Wikipedia](https://www.wikipedia.org/) | Each claim has a citation. The tone is neutral. Each page has a talk page, so disputes stay off the page. | A source for each protocol claim. Disputes go to an issue. |

## Qualities

### 1. Structure by reader need

A reader comes to learn, to do a task, to find a fact or to understand a design. Each page answers one of these needs.

Now: 2 of the 21 content pages have one kind. The other pages mix the four kinds.

- [ ] Decide #151 (Diátaxis).
- [ ] Split Bound notes into one page for each kind, as the pilot.
- [ ] Write the first tutorial (#149).
- [ ] Write the first how-to guide.

### 2. One source for each idea

Each concept has one canonical page. Other pages link to that page and do not repeat it.

Now: Concepts and Smart contracts are canonical pages. Some pattern pages explain notes, memos and keys again.

- [ ] Make a list of the concepts that two or more pages explain. Keep each one on one page and change the others to links.
- [ ] Add a glossary at `/reference/glossary/`, as #151 proposes.

### 3. Current content, with dates

A reader can see when a page was checked and with which versions.

Now: Start here has a dated network status list. The Batch payouts wallet table gives the wallet versions and the test month. Other pages have no date.

- [ ] Show a "Last checked" date on each page, with the versions of the software that the page uses.
- [ ] Add `dateModified` to the JSON-LD of each page.
- [ ] Add a CI check that finds pages older than a limit, for example six months.

### 4. Examples that work

A builder can copy each example and run it, and get the result that the page shows.

Now: each demo runs in the browser on Testnet keys. CI runs the tests of the demo crate. The JS tests in `tools/` run only on a computer. A builder cannot run most examples outside the browser.

- [ ] Give each pattern a code sample that a builder can run on a computer, with the versions of the crates.
- [ ] Run the JS tests in `tools/` in CI.
- [ ] Add a test in CI for each code sample on a page.

### 5. Search and navigation at each depth

Each page can be the first page of a reader. The reader can find the next page from it.

Now: the header links to the three hubs. A pager goes through all pages in the home order. Each hub has groups by topic. `llms.txt` gives an index for AI tools. The site has no search.

- [ ] Add a search, for example a static index made at build time.
- [ ] Add breadcrumbs to each page and to its JSON-LD.
- [ ] Add a "Next step" link at the end of each page, for the reader need of the page.

### 6. Contribution with little effort

A reader can correct a page in a few minutes.

Now: each page has a "Change this page on GitHub" link. `CONTRIBUTING.md` has templates for pattern pages and wishlist pages. The writing rules are in `.github/copilot-instructions.md`, and Copilot uses them in each review.

- [ ] Add a template for each Diátaxis kind when #151 is decided.
- [ ] Add a Vale check in CI for the writing rules.
- [ ] Add issue templates for a finding and for a new pattern.

### 7. Open decisions

Decisions about the site are in public. A contributor can see why a page has its shape.

Now: decisions are in issues and PRs, for example #151. `ROADMAP.md` gives the plan.

- [ ] Put the result of each decision in `ROADMAP.md`, with a link to its issue.
- [ ] Add a source for each protocol claim: a ZIP, a crate version or a commit.

## Change this file

When a step is done, mark it and add the PR number. When the site gets a new quality or a new gap, add it here.
