# Roadmap

This file gives the plan of appliedzcash.com for contributors. For how to send a change, read `CONTRIBUTING.md`.

## Theme

Zcash has no smart contracts. An app can bind data and rules to shielded notes. Then anyone can verify them from chain data. The site shows these patterns, one page for each pattern, with a live demo.

## Plan

| Item | Choice |
|---|---|
| Audience | App builders first. Wallet teams and grant reviewers read the same pages. |
| Brand | Neutral and community. |
| Shape | Three sections. Basics: one page for each building block, with its use, mechanism, limits and a demo. Patterns: one page for each pattern, with the problem, use cases, mechanism, cost, spec, demo and a toy example. Wishlist: designs that need new software. |
| Examples | Toy examples that are new for the site, for example a timestamp registry or a counter. |
| Demos | One in-browser demo for each basics page and pattern page. A wishlist page has no demo. |
| Specs | A spec page shows a ZIP draft after its review. When a `zcash/zips` PR exists, the page links to it. |
| Stack | Plain HTML, one CSS file and vanilla JS modules. Math is in Unicode and code blocks. |
| Demo build | A Rust crate in `demo/`. GitHub Actions builds the WASM and puts it next to the HTML. |
| Hosting | GitHub Pages from this repo. |

## Site map

```
/                                 Home: the basics list, the pattern list, the wishlist
/basics/start-here/               Start here: a reading order, the network status and a list of tools
/basics/smart-contracts/          Smart contracts on Zcash: contract tasks and the Zcash pattern for each
/basics/concepts/                 Concepts: notes, pools, actions, memos, keys, addresses
/basics/payment-links/            Payment links: ZIP 321 URI and QR code
/basics/address-per-customer/     Address per customer: diversified addresses
/basics/watch-only-keys/          Watch-only keys: UFVK and UIVK for servers
/patterns/bound-notes/            Bound notes
/patterns/polite-actions/         Polite actions
/patterns/wallet-native-orders/   Wallet-native orders
/patterns/action-pairing/         Canonical action pairing
/patterns/threshold-keys/         Threshold keys: FROST n-of-m app roles (experimental)
/patterns/log-in-with-zcash/      Log in with Zcash: a one-time code in a memo
/patterns/verified-address/       Verified address: a login record in a bound note (experimental)
/patterns/memo-stones/            Memo stones: a root of memo hashes in a transparent record (experimental)
/specs/<name>/                    ZIP drafts after review, one for each pattern
/wishlist/signature-login/        Wishlist page 1: log in with a wallet key
/wishlist/presigned-transactions/ Wishlist page 2: sign now, send later (draft ZIP)
```

## Repo layout

```
index.html
basics/<name>/index.html
patterns/<name>/index.html
wishlist/<name>/index.html
styles/main.css
scripts/            site JS modules, demo loaders
demo/               Rust crate, one module for each demo, built to WASM in CI
tools/              checks and generators that CI runs
.github/workflows/  demo build, Pages deploy
```

## Add a page

1. Copy the header, the footer and the head links of a page in the same section. `tools/check_chrome.py` examines them in CI.
2. Add the page to its list on the home page. `tools/site_index.py` uses that list for `sitemap.xml`, `llms.txt` and the page order.
3. Run `tools/og_cards.py` one time. It makes the social card of the page in `images/og/`.
4. If you add a top-level folder, add it to the `cp` line in `.github/workflows/pages.yml`.

## Writing rules

All site text is in ASD-STE100 Simplified Technical English. The rules are in `.github/copilot-instructions.md`. In short:

- Write short sentences in the active voice, with one idea in each sentence.
- Do not use em-dashes. Do not explain a thing by what it is not.
- The subject of an action verb is a person or running software: a wallet, a node, an app, a server, a builder, the demo.
- A thing (a note, a key, a memo, a ZIP, the chain) has a state verb or the passive voice.

## Ideas

- Hub pages at `/basics/`, `/patterns/` and `/wishlist/`, then breadcrumbs in the JSON-LD.
- More wishlist pages: ZIP 68, ZIP 231 memo bundles, ZSAs, and what each one makes possible.
- Wishlist pages from open issues: payment disclosure (#91), static addresses with OMR (#92) and shielded spending conditions (#93).
- A Vale check in CI for STE: sentence length, passive voice and the ASD-STE100 word list.
- Testnet demos that read and verify only: the wallet of the visitor pays, and the page scans with a published viewing key.
- A link from each spec page to its `zcash/zips` PR, when the PR exists.

To propose a pattern or an idea, open an issue.
