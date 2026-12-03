# Security policy

Applied Zcash is a community reference. Each pattern page ships a live WebAssembly demo, so parts of this repository run in a visitor's browser. If you find a vulnerability, report it privately so a fix can ship before the details are public.

## Report a vulnerability

Use GitHub's private vulnerability reporting on this repository: open the **Security** tab and choose **Report a vulnerability**. The report stays private to the maintainers.

Keep vulnerability details out of public issues, pull requests, and the builders' Signal group until a fix is released. The maintainers follow coordinated disclosure: they confirm the report, agree an embargo while a fix is prepared, and credit you on release if you want it.

## Scope

In scope:

- The WebAssembly demos and their Rust sources (`demo/`).
- Payment-link and address handling (ZIP 321) in the demos.
- Anything served from the site that could expose a visitor's keys or funds, or steer them into an unsafe action.

Out of scope:

- Vulnerabilities in Zcash wallets, nodes, or the protocol itself. Report those to the relevant project.
- The prose and design of the content pages.
