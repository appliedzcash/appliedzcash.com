# Contributing

Anyone can propose a pattern or a change. Use a pull request (PR).

## PR flow

1. Fork the repository.
2. Make a branch for your change.
3. Add or change the pages. Use the template below for a new pattern.
4. Open a PR against `main`.
5. The Pages workflow builds the site for each PR. Make sure that the build is successful. A comment on the PR then gives a link to a preview of the site.
6. The maintainer reviews the PR and merges it.

## Issues

Put one finding in each issue. A finding is one error, one limit or one change of text. Each issue has these parts:

1. The location: the file and the lines.
2. The finding, with a source for each claim.
3. The suggested text, if the finding needs a change of text.

For many findings, open one issue for each finding. Use the writing rules for issues too.

## Pattern page template

Put each pattern in `patterns/<name>/index.html`. Each page has these sections, in this order:

1. **Problem:** the task that an app must do.
2. **Use cases:** the jobs that a person or an app can do with the pattern as written. Each entry has the job, how the pattern fits and any limit that matters.
3. **Mechanism:** how an app does the task with the shielded protocol.
4. **Cost:** the fee, the scan time and the size of the pattern.
5. **Spec:** the normative text, or a link to the ZIP.
6. **Demo:** a live demo in the browser.
7. **Toy example:** a small app that uses the pattern, for example a timestamp registry or a counter.

## Wishlist page template

A wishlist page is for a design that needs new software: a wallet function, a ZIP or a consensus change. Put each design in `wishlist/<name>/index.html`. Each page has these sections, in this order:

1. **Necessary changes:** the pattern to improve, the changes to wallets, ZIPs and consensus, and the status.
2. **Problem:** the limit of the pattern of today.
3. **Mechanism:** how wallets, nodes or apps use the design.
4. **Comparison:** the design and the pattern of today, in one table.
5. **Parts of a spec:** the items that a ZIP for the design must have.

After you add a pattern page or a wishlist page, run `python3 tools/og_cards.py`. It makes the social card of the page. Then add the page to the list on the home page. Also add it to a group on the hub of its section. The hubs are `basics/index.html`, `patterns/index.html` and `wishlist/index.html`. Give each pattern a status tag: Ready, Draft spec or Experimental. The meaning of each tag is in the Status section of `patterns/index.html`. For an experimental pattern, write the open item in the warning at the top of the page. Then write the condition for the removal of the Experimental tag.

## Writing rules

The writing rules are in [`.github/copilot-instructions.md`](.github/copilot-instructions.md). Copilot uses the same file when it reviews a PR.

The pages in `zips/` are the ZIPs and the protocol specification in Simplified Technical English. They have their own rules in `zips/rules.html`. The steps for a new page and for a review are in [`tools/ste/README.md`](tools/ste/README.md).

## Demos

Each demo is one module in the Rust crate in `demo/`. CI builds the crate to WASM and puts the output in `wasm/`. The browser loads the output with `scripts/wasm.js`.

Build the demo on your computer:

```bash
cd demo
cargo build --release --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir ../wasm target/wasm32-unknown-unknown/release/demo.wasm
```

Use the `wasm-bindgen-cli` version that is in `demo/Cargo.lock`. Then start a local server at the repository root, for example `python3 -m http.server 8080`.

## Stack

Use plain HTML, the one stylesheet in `styles/main.css` and vanilla JavaScript modules. Do not add frameworks, npm packages, external fonts or analytics.

## Licenses

- Code (the `demo/` crate, `scripts/`, `styles/`, the workflows): 0BSD, in `LICENSE`.
- Page text and images: CC0 1.0, in `LICENSE-CC0`.
- A spec page has the license of its ZIP draft. The license name is in the draft header.
- A page in `zips/` has the license of its source document, and your changes to that page have the same license. The list is in `zips/LICENSES.txt`.
- The WASM build contains crates under their own licenses. CI writes their notices to `wasm/notices.html`.

You agree that your contribution has these licenses.
