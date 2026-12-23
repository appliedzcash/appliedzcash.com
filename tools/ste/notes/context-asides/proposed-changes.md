# Proposed context additions to the zcash-ste site

Source of the context: 12 Zcash Brasil protocol videos (Walkthrough §1.1-1.2, Protocol Study #2 to #10). The transcripts are in `scratchpad/transcripts/`.
Checked against: zcash/zips at c41951c, the commit of the STE pages. Where a speaker and the source disagree, the source wins, and the item is in the "Dropped" list.
Per-reader detail with evidence lines: `scratchpad/candidates-{A,B,C,D}.md`.

## Format (decision needed)

Each addition is an `<aside class="context">` block after the paragraph it explains.
- The block has the label "Context". The label marks the text as outside the normative source.
- The block has a link to the video it came from.
- The prose is STE, and `check.py` checks it like other prose. The block has no key words, math or code, so the source comparison is unchanged.
- One CSS rule in `style.css` and one bullet in `rules.html` §1 describe the block.

## protocol/introduction.html (18 asides)

`introduction` section
1. Structure list, "Consensus Changes from Bitcoin": the spec documents only the differences from Bitcoin. For inherited behavior, Bitcoin documentation is the reference, and it has gaps.

`overview` section
2. Pool list: the deferred development fund pool is the "lockbox". Each shielded pool has its own note commitment tree and nullifier set; nullifiers of different pools are disjoint.
3. Pool list: every move between pools passes through a per-transaction "transparent transaction value pool". This pool is different from the transparent chain value pool.
4. Ironwood line: Ironwood uses the Orchard protocol with its own tree. From NU6.3, new payments to Orchard addresses go to Ironwood. Ironwood notes (lead byte 0x03, ZIP 2005) are recoverable after a quantum break; Sprout, Sapling and Orchard funds are not, so holders should migrate them.
5. Notes paragraph: Bitcoin removes a spent output, so observers see which output was spent. Zcash keeps an append-only tree and a separate nullifier set; the nullifier set stops double-spends.
6. Note commitment: a commitment is like a sealed envelope. The trapdoor randomness is necessary because few values are possible (World Cup analogy).
7. "Unspent valid note": a spend refers to an anchor, a tree root at the end of an earlier block. Thus a received note is spendable only after a block includes it. A reorganization can change which notes are spent. A nullifier also cannot repeat inside one transaction.
8. Sprout parenthesis: 2-in-2-out is sufficient for any payment because a later JoinSplit can spend an earlier JoinSplit's output (interstitial tree states). Each JoinSplit balances by itself; Sapling and Orchard balance per transaction.
9. Proofs paragraph: the wallet makes the proofs and full nodes verify them. Three proving systems: BCTV14 (Sprout before Sapling), Groth16 (Sapling, and Sprout after Sapling), Halo 2 (Orchard).
10. "Prover knew the proof authorizing key": Sprout proving needed the spending key, a problem for hardware wallets. Sapling split signing from proving. Orchard removed the separate key.
11. Nullifier-collision bullet: this bullet is the defence against the Faerie Gold attack (spec §8.4).
12. Balance check: value commitments are homomorphic, so the sum of commitments is a commitment to the sum. Each Spend, Output or Action proof is independent, so a wallet can compute proofs in parallel.
13. "Various measures": the proving systems are malleable, so the transaction signs a SIGHASH that covers the proofs. For Sapling and Orchard, one binding signature proves balance, proves knowledge of the commitment randomness, and binds the bundle to the SIGHASH.
14. "Spender proves only that some revealed commitment exists": a Merkle path (sibling hashes from leaf to root) proves membership; the path check is inside the zk-SNARK, so the leaf stays secret.
15. Receiving key: in Sapling and Orchard, the incoming viewing key has this role. The sender and recipient get a shared secret with ephemeral Diffie-Hellman (esk with pk_d, ivk with epk). Scanning needs only ivk and nk; the wallet trial-decrypts every output and watches for its nullifiers.
16. Full viewing key: the outgoing viewing key applies only to the extra outgoing ciphertext. A sender can set ovk to ⊥ for forward secrecy.

`footnotes` section
17. Footnote 1: Zerocash had "Mint" and "Pour". A JoinSplit with public input and output does both jobs.
18. Footnote 3: the four transaction shapes (transparent, shielding, unshielding, fully shielded). Shapes leak meaning (2-in-1-out looks like consolidation). Wallets add dummy notes and randomize description order. Network metadata (IP, timing) is a separate leak.

## protocol/notation.html (5 asides)

19. ⊥: means "no value" or "failure", different from zero and from the tree bottom. Examples: ovk = ⊥, "if cm_x = ⊥, repeat with a different rseed" (insignificant probability), failed decryption.
20. Random choice arrow: example rcv ←R ValueCommit.GenerateTrapdoor(); each arrow is a fresh random draw.
21. Subscript arguments: in PRF^nf_nk(ρ), the subscript is the key and the superscript names the PRF.
22. Group notation: Zcash writes groups additively; [k]P is P added k times; recovery of k is the discrete log problem. The boxed plus and diamond plus (signing keys, validating keys) are defined in the key-monomorphism section.
23. Truncate: example CRH^ivk truncates BLAKE2s-256 output to 251 bits, because BLAKE2s output lengths are whole bytes.

## ZIP pages (26 asides on 11 pages)

zip-0143
24. hashJoinSplits: the proofs are in the hash because the proving systems are malleable. joinSplitSig is outside it because it is the signature over this hash.
25. Deployment: this algorithm applies only to v3. v4 uses ZIP 243, v5 ZIP 244, v6 ZIP 229. The v1/v2 algorithm (ZIP 76) has no full specification.
26. scriptCode: Zcash disables OP_CODESEPARATOR, so the BIP 143 special case for it is absent.

zip-0200
27. Two-way replay protection: the protection exists only when the two chains have different branch IDs. A fork that keeps the Zcash branch ID loses it.

zip-0203
28. Wallet behavior: nExpiryHeight is public, so a non-default delta makes a wallet's transactions distinguishable. Defaults: 40 blocks before NU7, 120 from NU7 (ZIP 218).

zip-0208
29. Difficulty adjustment: block arrivals are approximately a Poisson process. The target spacing applies to the long-run average.

zip-0209
30. Motivation: two real soundness bugs (BCTV14 counterfeiting, the pre-NU6.2 Orchard circuit). A per-pool turnstile limits the damage to the value in that pool. MAX_MONEY is 21 million ZEC.

zip-0211
31. Motivation: from NU6.3, sending to the Orchard pool is also restricted, and new Orchard-address payments go to Ironwood.

zip-0212
32. Note plaintexts: the lead byte is a version number. Orchard uses 0x02; Ironwood uses 0x03 or higher; the two sets stay disjoint.
33. Receiving: wallets decrypt mempool transactions to show a payment as "receiving". The result is provisional until a block includes the transaction.

zip-0216
34. Motivation: Jubjub has 8·r points, so a point order is one of 1, 2, 4, 8, r, 2r, 4r, 8r. The protocol uses the order-r subgroup. (0, -1) has small order.

zip-0224
35. Keys: why the proof authorizing key was removed (same history as item 10).
36. Keys: a diversified base is a hash to a curve point with unknown discrete log. Sapling's hash fails for about half of diversifiers, so wallets retry. Orchard's hash-to-curve always succeeds. Unlinkability rests on DDH.
37. Notes and nullifiers: ρ is the nullifier of the spent note, so uniqueness needs no cryptographic assumption. Sapling computes ρ from the note position, so a Sapling wallet can compute a nullifier only after a block includes the note.
38. Nullifiers: each protocol selects its nullifier PRF by circuit cost. Sapling uses BLAKE2s; Orchard uses Poseidon, efficient over the Pallas base field.
39. Circuit: an Action is a Spend paired with an Output in one statement. Only the number of Actions is visible.
40. Circuit: a dummy spend has value 0, so the circuit does not check its Merkle path.
41. Circuit: the pre-NU6.2 circuit had an implementation bug in variable-base scalar multiplication. NU6.2 deployed a corrected circuit with a new verifying key; the specified statement was correct.
42. Proving system: Halo 2 has no trusted setup; the library generates circuit parameters on the fly.
43. Commitment tree: Sapling and Orchard hash the layer number into each node. Empty leaves use a value that no commitment can produce (1 for Sapling, 2 for Orchard).
44. Curves: curves in a cycle have prime order, so Pallas and Vesta are different from twisted Edwards curves such as Jubjub. The circuit uses incomplete addition, with exceptional cases infeasible to reach.

zip-0225
45. Format: the Orchard proof is outside the Actions because Halo 2 aggregates proofs. A v5 transaction has one anchor per pool.
46. flagsOrchard: coinbase sets enableSpendsOrchard to 0. A soft fork can switch off one side of the circuit by a flag, if a bug affects only that side.
47. Motivation: a transaction without Orchard can use v5 for a non-malleable txid.
48. Field vs value: valueBalanceSapling is a field that can be absent; v^balanceSapling always exists and is 0 when the field is absent.
49. Alternatives: v4 needs interstitial tree states for Sprout chains; v5 has no such path (the spec editor's view: an attack surface).

## Dropped: speaker clashes with the source

- Sapling tree depth 29 (source: Sprout 29, Sapling 32, Orchard 32).
- The proof checks the nullifier is unseen (source: outside the zk-SNARK).
- Sapling commitment or trapdoor depends on the position (source: ρ depends on it).
- Sapling nullifier before tree insertion (source: after).
- No move to lead byte 0x03 (source: Ironwood uses 0x03).
- Two-lock box analogy for key agreement (source: one-message DH).
- NoteCommit^Orchard ⊥ is common (source: insignificant probability).
- rcm proves the spender (source: rcm is the commitment trapdoor).
- Orchard ivk is a Pedersen commitment (source: Sinsemilla).
- No new Sprout outputs since Canopy (source: only vpub_old = 0).
- Sapling diversifiers random, Orchard indexed (source: ZIP 32 indexes both).
- Sprout ρ is plain randomness (source: PRF output).
- Ironwood is "Orchard with bug fixes" (source: same protocol; fix was at NU6.2).
- ⊥ is the tree bottom or zero (source: unavailable or failure).
- BLAKE2s has one use (source: three uses); ZIP 248 removes branch IDs (source: keeps them); default expiry 40 after NU7 (source: 120); bound notes choose rseed (source: random); enableCrossAddress misdescribed; 90-minute nTime rule changed at NU7 (source: unchanged).
- Stale: fee 5000 zats per action and 4x cap (ZIP 317 Revision 2 sets 1000 and 10).

## Left out: unverifiable or low value

zcashd JoinSplit and overflow bug anecdotes; "unlimited nullifiers" description of the Orchard bug; RFC 9380 claim; bit-sequence history; layer-hash security gap; value-commitment binding subtlety; Monero ring-size comparison.

## Later: no page yet (about 60 one-liners)

Most talk content is on spec §3.1-3.9, §4.x, §5.4 and §7, and on ZIPs 32, 244, 302, 315, 2005, 248. The lists are at the end of each candidates file.
