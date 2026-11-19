# Candidates A: transcripts 00, 02, 03 (Zcash Brasil protocol study)

Transcripts: t00 = 00-walkthrough-1.1-1.2.txt, t02 = 02-addresses-keys.txt, t03 = 03-notes-commitments-nullifiers.txt.

Source check note: the local `zips` checkout is on branch `aphelionz/nsm-incentives` (last commit 2026-04-14). Its protocol.tex predates the Ironwood pool and the GitHub Security Advisory wording that the STE pages have. Line numbers below are for that local protocol.tex. No item below depends on the Ironwood or NU7 text.

## Main list

### protocol/introduction.html

- target: protocol/introduction.html, `overview` (list of chain value pools)
- context: The deferred development fund pool is also known as the "lockbox". It holds the part of the block subsidy that is set aside for later disbursement instead of paid out immediately.
- evidence: "the dev fund value pool, which is now called the lockbox" (t00); protocol.tex l.1210 `\deferredDevFundLockbox` = "deferred development fund lockbox", l.14249 section "Payment of Funding Streams, Deferred Lockbox, and Lockbox Disbursement".
- verdict: CONSISTENT, value: medium

- target: protocol/introduction.html, `overview` (balance check paragraph)
- context: A useful model of the balance check is a running total. The total starts at zero, each input adds its value, and each output subtracts its value. The check that the total ends at zero (with the fee as the remainder, as in Bitcoin) is what stops a transaction from creating ZEC out of nothing.
- evidence: "a temporary running balance that starts at zero" (t00); protocol.tex l.2911-2914 (explicit Sprout balance check; Sapling/Orchard value commitments "checked to balance (together with any net transparent input or output)").
- verdict: CONSISTENT, value: high

- target: protocol/introduction.html, `overview` ("Outside the zk-SNARK, there is a check that the nullifiers ... were not already revealed")
- context: "Not already spent" also covers a second spend of the same note inside the same transaction. The check is always relative to one specific block chain, so a rollback can change which notes count as spent.
- evidence: "spending something twice in the same transaction" and "remember that rollbacks can happen" (t00); protocol.tex l.3987 "A nullifier MUST NOT repeat either within a transaction, or across transactions in a valid block chain".
- verdict: CONSISTENT, value: high

- target: protocol/introduction.html, `overview` (bullet "The prover knew the proof authorizing key of the note") and zips/zip-0224.html, `keys-and-addresses` (bullet "The proof authorizing key is removed")
- context: In Sprout, a party needed the spending key to make a proof, so a hardware wallet that holds the key had to compute a heavy proof itself. Sapling split signing (spend authorizing key, can stay on the device) from proving (proof authorizing key, can go to another device). Delegated proving was rarely used in practice, so Orchard dropped the separate key, and the full viewing key now covers that role.
- evidence: "That creates a problem for um hardware wallet" and "the proof authorizing key has gone away" (t00); protocol.tex l.7008-7015 (step 4 MAY be delegated; "In Orchard, that party needs the nk directly"); ZIP 224 keys section "The proof authorizing key is removed". "Rarely used" is a spec author's opinion; the source is silent on usage.
- verdict: CONSISTENT, value: high

- target: protocol/introduction.html, `overview` (bullets "There is a revealed value commitment to the same value as ...")
- context: "Commitment to the same value" is an informal phrase. Pedersen value commitments are only computationally binding. A party that knows a discrete log relation between the two bases could open one commitment to two different values, so a formal analysis cannot assume a unique committed value.
- evidence: "it can be possible to um open a commitment to two different values" (t00); protocol.tex l.10674-10679 (ValueCommit "must be computationally binding and at least computationally hiding"; "in fact unconditionally hiding").
- verdict: CONSISTENT, value: medium

- target: protocol/introduction.html, `overview` ("For Sapling and Orchard, the value commitments ... are checked outside the zk-SNARK")
- context: A proof statement has a fixed size, and the Sapling and Orchard proofs are not recursive. Thus a global property such as balance is checked outside the proofs with homomorphic commitments: the sum of the commitments is a commitment to the sum of the values. Sprout can check balance inside each JoinSplit, because each JoinSplit has at most two inputs and two outputs and balances on its own. These discrete-log commitments are not secure against a quantum computer, which is one subject of the Quantum Recoverability draft (ZIP 2005).
- evidence: "combine fixed size statements and and then tie them together" and "it doesn't work post-quantum" (t00); protocol.tex l.2911-2914; ZIP 224 page `proving-system` (recursion not used); zip-2005.md title "Quantum Recoverability", l.78 (discrete-log adversary "could cause arbitrary inflation").
- verdict: CONSISTENT, value: high

- target: protocol/introduction.html, `overview` (paragraph that defines the receiving key)
- context: "Receiving key" is an abstract term, so it is rare in the rest of the specification. In Sprout it is a separate key value. In Sapling and Orchard the incoming viewing key has this role.
- evidence: "a kind of an abstraction over um the incoming viewing keys" (t00); protocol.tex l.3214 ("A Sprout receiving key sk_enc, incoming viewing key ... are derived from the spending key").
- verdict: CONSISTENT, value: medium

- target: protocol/introduction.html, `overview` (bullet "It is infeasible to cause the nullifier of the output note to collide with the nullifier of any other note")
- context: This rule stops two attacks. In a "Faerie Gold" attack, a sender makes two notes with the same nullifier, and after one is spent the other has no value. In a "roadblock" attack, an adversary sees a pending transaction and gets a different transaction mined first that blocks it.
- evidence: "a fairy gold attack is where um the sender produces a nullifier um collision" and "a front running attack" (t03); protocol.tex §8.4 `faeriegold` l.14619-14639 and l.14732-14736 (roadblock attack definition).
- verdict: CONSISTENT, value: high

- target: protocol/introduction.html, `overview` ("Each note has a cryptographically associated note commitment")
- context: A commitment is like a sealed envelope with a prediction inside: the committer cannot change the content later, and observers cannot read it until it is opened. Randomness (the commitment trapdoor) is necessary, because there are few possible values. Without randomness, an observer could try every possible value, as with a guess of which team wins the World Cup.
- evidence: "there are only so many teams that enter the World Cup" (t03); protocol.tex l.10674 (hiding and binding requirements); §4.1.7 commitment schemes.
- verdict: CONSISTENT, value: medium

- target: protocol/introduction.html, `overview` (paragraph that compares with CoinJoin and CryptoNote)
- context: For comparison, a Monero input hides among a ring of 16 candidates (1 real and 15 decoys), while the Zcash note traceability set is all earlier notes in the pool that the adversary does not control or know to be spent. Monero development work on full-chain membership proofs moves toward the Zcash model.
- evidence: "in Monero, your anonymity set is like 16" (t02); "Monero is adding um uh full chain member member- membership proofs" (t00); protocol.tex l.2949-2963 (source is silent on Monero numbers; ring size 16 is the current Monero rule, uncontroversial).
- verdict: CONSISTENT, value: medium

- target: protocol/introduction.html, `footnotes` (footnote 3, "only for fully shielded transactions")
- context: There are four transaction shapes: transparent to transparent, shielding (transparent to shielded), unshielding (shielded to transparent), and fully shielded. The claim applies only to the last shape, and the two partially shielded shapes leak more than users usually expect. Network metadata (for example, IP addresses and timing of transaction-sized traffic) is a separate and currently weaker link. A full node that downloads every ciphertext reveals nothing by the download, but trial decryption of every output, for every incoming viewing key (at least two per account: external and internal), does not scale.
- evidence: "there's kind of four main types of transactions" and "each wallet has at least two um incoming viewing keys" (t00); protocol.tex l.2953-2958 (footnote text); ZIP 32 internal keys.
- verdict: CONSISTENT, value: high

### protocol/notation.html

- target: protocol/notation.html, `notation` (paragraph "Initial arguments ... can be written as subscripts")
- context: A common use of this rule is a keyed function such as PRF^nf_ask(ρ). The subscript is the key, and, by convention, the superscript names which PRF it is (what it produces). A reader can treat such a PRF as a keyed hash: the same key can be used many times, and the outputs look random to a party without the key.
- evidence: "the subscript is the key um and by convention the superscript is what it's producing" (t03); notation page subscript rule; protocol.tex l.7825 `PRFnf{Sprout}{AuthPrivate}(NoteUniqueRand)`.
- verdict: CONSISTENT, value: medium

- target: protocol/notation.html, `notation` (definition of ⊥)
- context: An example of ⊥ as "unavailable information" is ovk = ⊥. A sender can choose this so that its own outgoing viewing key cannot recover the payment later (forward secrecy for the sender).
- evidence: "there's an option to use OBK equals none or OBK equals um bottom" (t03); protocol.tex l.5970 ("Choosing ovk = ⊥ is useful if the sender prefers to obtain forward secrecy").
- verdict: CONSISTENT, value: low

### zips/zip-0224.html

- target: zips/zip-0224.html, `nullifiers` (or `notes`)
- context: Of the three shielded protocols, only Sapling uses the note position to make each nullifier unique. Sprout derives ρ with a PRF in the circuit, and Orchard sets ρ to the nullifier of the note spent in the same Action. Thus an Orchard nullifier does not depend on where the note is in the tree.
- evidence: "It's only sapling that needs the concept of position notes" (t03); protocol.tex l.14745-14750 (Sapling ρ = cm + [pos] J); ZIP 224 notes section (ρ = nullifier of spent note in same action).
- verdict: CONSISTENT, value: high

- target: zips/zip-0224.html, `keys-and-addresses`
- context: Diversified addresses use a different base point for each address with the same secret key. To decide whether two such addresses share one key is a Decisional Diffie-Hellman problem, so the addresses are unlinkable while DDH is hard on the curve.
- evidence: "it's the same as the ... decisional um defy helman problem" (t03); protocol.tex l.8920-8934 (diversifiers as handles to unknown random numbers; DDH random self-reducibility); ZIP 212 page security section (EC-DDH assumption).
- verdict: CONSISTENT, value: medium

### zips/zip-0211.html

- target: zips/zip-0211.html, `motivation` (paragraph on risk of two protocols and "technical debt")
- context: A later example supports this motivation. A spec author reported a recent zcashd bug where JoinSplit proofs were not verified in some cases, in code that nobody had read for at least five years. With AI-assisted vulnerability discovery, such old paths are a growing risk, which is an argument to remove old protocols.
- evidence: "not um verifying join split proofs in some cases" and "no one had looked at that code even in at least 5 years" (t00); ZIP 211 motivation (risk of support for two protocols). Bug details are not in any source checked.
- verdict: UNSURE, value: medium

### zips/zip-0209.html

- target: zips/zip-0209.html, `specification` ("calculated with no possibility of overflow") and `abstract` (MAX_MONEY)
- context: MAX_MONEY is 2.1 × 10^15 zatoshi, that is 21 million ZEC, the same cap as Bitcoin. Overflow-safe sums matter in practice: a speaker described a zcashd bug where the sum of output values in a transaction that is not yet connected to the main chain could overflow a 64-bit integer (undefined behavior). The Rust implementations used checked arithmetic and did not have the bug.
- evidence: "that can overflow uh in 64" (t00); "max money ... 21 million supply cap" (t03); protocol.tex l.8494 `MAX_MONEY : N := 2.1 · 10^15 (zatoshi)`. The bug and its fix version are not in any source checked.
- verdict: MAX_MONEY CONSISTENT; bug example UNSURE. value: medium

## CLASH items (dropped from the proposal)

- t02: Orchard ivk is "a Peterson commitment". ZIP 224 keys section: "ivk is calculated as a Sinsemilla commitment instead of a BLAKE2s output."
- t02: "there's no new Sprout outputs since the canopy upgrade in 2020". ZIP 211 specification: the consensus rule is only that "the vpub_old field of each JoinSplit description must be zero"; Sprout-to-Sprout transfers stay valid.
- t02: "sapling treats diversifiers ... like random data and orchard treats them as indexed". Partial clash: protocol.tex l.5266 does describe random selection for Sapling, but l.5489 says "Diversifier indices SHOULD NOT be chosen at random", and ZIP 32 l.399 derives Sapling diversifiers from an index too (d_j = FF1-AES256(dk, j)). The real change in ZIP 224 is "Now, the result of each diversifier is a valid payment address."
- t03: Sprout ρ "is just straight randomness". Corrected live by a spec author; protocol.tex derives Sprout ρ with a PRF (l.14676-14690, nullifier/ρ uniqueness via h_sig).
- t02: "BIP 32 defines how to generate a seed phrase". Seed phrases are BIP 39 (affects ZIP 32, which has no page).
- Note (version drift, page is fine): t00 reads the caution as "contact security@z.cash". The local protocol.tex l.2833-2835 has that text, but the STE page (built from newer upstream) says to submit a GitHub Security Advisory.

## Later (no page yet)

- Spec §3.1: keys as a "privacy onion", one-way derivation from the spending key; auditor use cases for ivk (incoming only, no spend detection), ovk (outgoing), fvk (read-only wallet). (t02)
- Spec §3.1: limit distribution of an address. A quantum adversary must know the address (pk_d) to break its privacy, one discrete log per address; one discrete log breaks balance for everyone. (t02, t03; ZIP 2005)
- Spec §3.1: a diversified address per payer stops colluding payers from linking payments; no extra scan cost because scanning uses the ivk. (t02)
- Spec §3.2: "commitment trapdoor" is just the commitment randomness; the name is historical. (t03)
- Spec §4.1: PRF versus commitment: a PRF key is reused many times; a commitment needs fresh randomness each time and must be binding. (t03)
- Spec §4.2.3 / ZIP 32: Orchard has no nsk; nk comes directly from sk; rivk randomizes the ivk commitment. (t02)
- ZIP 32: hardware wallets back up only a seed, which motivated a shielded HD standard. (t02)
- ZIP 244: Bitcoin-style transparent inputs omit amounts, so light clients must fetch earlier transactions; signing over amounts (ZIP 143/244) helps signers only. (t00)
- ZIP 2005: Orchard quantum recoverability retrofits a way to keep notes safe after a quantum break. (t00)
- Tachyon (no ZIP): nullifier set grows linearly; plan uses recursive proofs, an accumulator, and per-epoch evolving nullifiers. (t00, t02)
