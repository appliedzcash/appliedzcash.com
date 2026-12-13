# Knowledge base

appliedzcash.com is a knowledge base for builders of apps on Zcash. The qualities of good knowledge bases are in this file. Each quality has the status of this site and the next steps. Use it to plan work. Each open step can become an issue.

For the plan and the site map, read `ROADMAP.md`. For how to send a change, read `CONTRIBUTING.md`.

## Examples

Many builders use these sites as models. Each row has what the site does well and what this site can use.

| Site | What it does well | What this site can use |
|---|---|---|
| [Stripe Docs](https://docs.stripe.com/) | Each page is for one task. A developer can run each code sample as written. Each page has a link to the next step. | A link to the next step at the end of each page. Code that a builder can copy and run. |
| [MDN Web Docs](https://developer.mozilla.org/) | One page for each concept. Each kind of page has a strict template. Compatibility tables contain the support in each browser. Anyone can edit, and reviewers examine each change. | One canonical page for each concept. A template for each kind of page. Wallet support tables in the same shape on each page. |
| [Django documentation](https://docs.djangoproject.com/) | Tutorials, how-to guides, reference and explanation are in different pages ([Diátaxis](https://diataxis.fr/)). | The plan in #151. |
| [ethereum.org](https://ethereum.org/) | Builders and new users start from different entry pages. Volunteers translate the site into many languages. | One entry for builders and one for wallet teams and grant reviewers. Translations, later. |
| [ArchWiki](https://wiki.archlinux.org/) | Users who run the software keep the pages current. Each page is precise about versions and edge cases. | Versions and dates for each claim about software. |
| [Wikipedia](https://www.wikipedia.org/) | Each claim has a citation. The tone is neutral. Each page has a talk page, so disputes stay off the page. | A source for each protocol claim. An issue for each dispute. |

## Qualities

### 1. Structure by reader need

A reader comes to learn, to do a task, to find a fact or to understand a design. Each page is for one of these needs.

Now: Bound notes and the split patterns of #151 have one page for each kind. Transaction IDs has an explanation and a how-to. Smart contracts and Plan your app also have one kind. The other pages mix the four kinds.

- [ ] Decide #151 (Diátaxis).
- [x] Split Bound notes into one page for each kind, as the pilot. (#181)
- [ ] Split the other pages, one PR for each page (the list is in #151).
- [ ] Write the first tutorial (#149).
- [x] Write the first how-to guide. (#175)

### 2. One source for each idea

Each concept has one canonical page. Other pages have a link to that page and no copy of it.

Now: Concepts and Smart contracts are canonical pages. Notes, memos and keys are explained again on some pattern pages.

- [ ] Make a list of the concepts that are explained on two or more pages. Keep each one on one page and change the others to links.
- [ ] Add a glossary at `/reference/glossary/`, as proposed in #151.

### 3. Current content, with dates

A reader can see when a page was checked and with which versions.

Now: the Network status reference page (from Start here) has a dated list. The Batch payouts wallet table has the wallet versions and the test month. The tutorial, the how-to and the reference of Bound notes have a "Last checked" date. So do the tutorials and the how-to pages of the split patterns. Other pages have no date.

- [ ] Show a "Last checked" date on each page, with the versions of the software that the page uses.
- [ ] Add `dateModified` to the JSON-LD of each page.
- [ ] Add a CI check that finds pages older than a limit, for example six months.

### 4. Examples that work

A builder can copy each example and run it, and get the result on the page.

Now: each demo runs in the browser on Testnet keys. CI runs the tests of the demo crate. The JS tests in `tools/` run only on a computer. A builder cannot run most examples outside the browser.

- [ ] Give each pattern a code sample that a builder can run on a computer, with the versions of the crates.
- [ ] Run the JS tests in `tools/` in CI.
- [ ] Add a test in CI for each code sample on a page.

### 5. Search and navigation at each depth

Each page can be the first page of a reader. The reader can find the next page from it.

Now: the header has a link to each of the three hubs. A pager on each page has links to all pages in the home order. Each hub has groups by topic. `llms.txt` is an index for AI tools. The pages of Transaction IDs and of the split patterns have breadcrumbs. The pages of the split patterns have a "Next step" link. The site has no search.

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

Now: decisions are in issues and PRs, for example #151. The plan is in `ROADMAP.md`.

- [ ] Put the result of each decision in `ROADMAP.md`, with a link to its issue.
- [ ] Add a source for each protocol claim: a ZIP, a crate version or a commit.

## Change this file

When a step is done, mark it and add the PR number. When the site gets a new quality or a new gap, add it here.
