# Candidates D: transcripts 09a, 09b, 10

Source checked: upstream at c41951c (2026-11-19, the site's commit), /private/tmp/claude-501/zips-src/zips. That copy is byte-identical to scratchpad/zips-upstream for protocol.tex and every ZIP cited here, so the line numbers apply to both. The older checkout at ~/Projects/Zcash/zips (2026-04) has no Ironwood, NU6.3 or NU7 text, so all line numbers below are from the c41951c clone.

Most of 09a/09b is spec section 5.4 (hashes, PRFs, PRP, KA, KDF) and most of 10 is section 7 (consensus changes from Bitcoin). Neither section has a page yet, so the main list is short and the "no page yet" list is long.

## Main list

### protocol/introduction.html

- target: protocol/introduction.html, section `overview`
- context: A Sapling note has no rho value until the note has a position in the note commitment tree. Sapling computes rho from the note commitment and the leaf position, which is a cheap way to make rho unique. So a Sapling wallet can compute the nullifier only after the note is mined. Orchard sets rho to the nullifier of the note spent in the same Action, which is already unique, so the position is unnecessary.
- evidence: "rho is in sapling ... computed as a function of cm and pos" (09a, Daira-Emma); protocol.tex l.3995 "this can only be computed once its position in the note commitment tree ... is known"; ZIP 224 Notes ("rho is set to the nullifier of the spent note in the same action").
- verdict: CONSISTENT, value: high

- target: protocol/introduction.html, section `overview`
- context: The Ironwood pool uses the same shielded protocol as the Orchard pool. The difference is in how Ironwood notes are constructed (ZIP 2005, note plaintext lead byte 0x03): the construction lets a future recovery protocol recover Ironwood funds after a quantum or discrete-log break. Funds in the Sprout, Sapling and Orchard pools are unrecoverable in that case, so holders are expected to migrate them to Ironwood.
- evidence: "Ironwood is quantum recoverable because their note plaintext are version[ed]" (10); protocol.tex l.3258 "The Ironwood pool uses the same shielded protocol as the Orchard pool"; zip-2005.md Abstract l.82-101 and l.198 (lead byte 0x03).
- verdict: CONSISTENT, value: high

- target: protocol/introduction.html, section `overview` (footnote 3, cleartext counts of inputs and outputs)
- context: Wallets add dummy notes, which have zero value, to a shielded transfer. The dummy notes hide the real number of inputs and outputs, so the visible counts of descriptions or Actions reveal less.
- evidence: "dummy notes are to increase privacy because they're empty notes" (10, chat answer confirmed by host); protocol.tex l.6807 Dummy Notes; ZIP 224 Circuit ("a single (possibly dummy) note") and "arity-hiding nature of Orchard actions".
- verdict: CONSISTENT, value: medium

- target: protocol/introduction.html, section `introduction` (structure list item "Consensus Changes from Bitcoin")
- context: The specification documents only how Zcash differs from Bitcoin. For behavior inherited from Bitcoin, the reference is Bitcoin documentation, which has known gaps and errors; the spec defines some inherited items (for example the nBits conversion) because the Bitcoin documentation is incomplete. Implementers also compare against zcashd and Zebra source.
- evidence: "I've always been unhappy about the Bitcoin protocol not being documented properly" (10, Daira-Emma); protocol.tex l.14777 area: "The Bitcoin Developer Reference ... was previously in error on this point"; section 7.7.4 nBits note.
- verdict: CONSISTENT, value: medium

### protocol/notation.html

- target: protocol/notation.html, section `notation` (the `a + b` group elements item and the `[k]P` pointer)
- context: Zcash writes every group additively. [k]P is P added to itself k times; k is an integer (a scalar), and P is a group element. In keys, the scalar is the secret and the group element is the public key; recovery of k from [k]P is the discrete log problem.
- evidence: "consistently in Zcash we always use the additive notation" (09a, Daira-Emma); protocol.tex l.5343 "a group G ... written additively" and l.5373-5380 definition of [k]G as a repeated sum.
- verdict: CONSISTENT, value: high

- target: protocol/notation.html, section `notation` (the truncate item)
- context: Example of truncation in use: CRH^ivk truncates a BLAKE2s-256 output to 251 bits. BLAKE2s supports output lengths only in whole bytes, so the spec truncates externally; the truncation bounds ivk so that one address has exactly one ivk.
- evidence: "we're truncating Blake 2S output to um 251 bits normally 256" (09a, Daira-Emma); protocol.tex l.9744-9752 (non-normative note on the BLAKE2s variable output length) and InViewingKeyLength{Sapling} := 251.
- verdict: CONSISTENT (the "one ivk per address" reason is Daira-Emma's; the source is silent on it), value: medium

- target: protocol/notation.html, section `notation` (bit sequence and byte sequence types)
- context: Sprout keys are bit sequences (for example a 252-bit spending key) because Zerocash defined them that way. Later parts of the protocol convert between bits and bytes with encoding functions such as LEBS2OSP. The protocol designers now regard byte sequences as the better choice.
- evidence: "for historical reasons to do with how zero cash was defined the keys are bit strings" (09b, Daira-Emma); protocol.tex a_sk type and LEBS2OSP uses; the history claim is unverifiable in the source.
- verdict: UNSURE, value: medium

### zips/zip-0143.html

- target: zips/zip-0143.html, section `b-scriptcode`
- context: In Bitcoin's BIP 143, OP_CODESEPARATOR changes which part of the script goes into scriptCode. Zcash disables OP_CODESEPARATOR, and the opcode has no effect on the sighash, so that special case is absent from the Zcash digest.
- evidence: "Opcode separator has been disabled. It no longer affects the calculation of sig hash" (10); protocol.tex l.15752-15753 "The CODESEPARATOR opcode has been disabled. This opcode also no longer affects the calculation of SIGHASH transaction hashes"; l.15833 "to remove the special treatment of CODESEPARATOR".
- verdict: CONSISTENT, value: high

### zips/zip-0200.html

- target: zips/zip-0200.html, section `two-way-replay-protection`
- context: Replay protection works only when the two chains use different consensus branch IDs. A chain that forks away from Zcash (for example Ycash) is, from its own point of view, a network upgrade, and in principle it changes the branch ID; Zcash itself keeps its ID. A fork that keeps the Zcash branch ID loses two-way replay protection.
- evidence: "they should in principle change the consensus branch ID" (10, Daira-Emma); ZIP 200 Two-way replay protection (signatures commit to a specific CONSENSUS_BRANCH_ID). Whether Ycash changed its ID is unverified.
- verdict: CONSISTENT (principle), value: medium

### zips/zip-0203.html

- target: zips/zip-0203.html, section `wallet-behavior-and-ui` (or `config`)
- context: nExpiryHeight is a public field. A wallet that uses a non-default expiry delta makes its transactions distinguishable from those of other wallets. For this reason most wallets keep the default from the shared wallet libraries (ZIP 315: 40 blocks before NU7, 120 blocks from NU7).
- evidence: "there's distinguishability issues with setting different expiry heights" (10); ZIP 203 source is silent on distinguishability; zip-0218.md l.654-672 for the defaults.
- verdict: CONSISTENT, value: medium

### zips/zip-0208.html

- target: zips/zip-0208.html, section `effect-on-difficulty-adjustment`
- context: Block arrivals are approximately a Poisson process, so the time between two blocks varies a lot. The target spacing applies to the long-run average; over days or weeks the average comes very close to the target.
- evidence: "these fall on what's called a Poisson distribution" (10); ZIP 208 and protocol.tex are silent; standard property of proof-of-work block arrival.
- verdict: CONSISTENT, value: medium

### zips/zip-0224.html

- target: zips/zip-0224.html, section `keys-and-addresses` ("Now, the result of each diversifier is a valid payment address")
- context: A diversified base is a hash of the diversifier to a curve point, so nobody knows its discrete log; a base point multiplied by the index would have a known discrete log. Sapling's hash-to-point fails for about half of the diversifiers, so Sapling wallets retry until they get a valid one. Orchard uses an infallible hash-to-curve (simplified SWU) and replaces the identity point, so every diversifier gives a valid address. Both exclude the identity because the base must generate the whole group for the security argument.
- evidence: "only half of the possible u-coordinates are valid ... Orchard does it a different way" (09a, Daira-Emma); protocol.tex DiversifyHash{Sapling} via GroupJHash, l.5269 area "repeatedly pick a diversifier ... until ... is not bottom", DiversifyHash{Orchard} identity fallback, and "diversifiers act as handles to unknown random numbers".
- verdict: CONSISTENT (the "about half" figure is Daira-Emma's; the source says only "repeatedly pick"), value: high

- target: zips/zip-0224.html, section `nullifiers`
- context: Each shielded protocol picks the PRF for its nullifier by its efficiency inside its own circuit. Sapling uses BLAKE2s, which was efficient in the Sapling circuit. Orchard uses Poseidon, which is efficient over the Pallas base field that the Orchard circuit uses.
- evidence: "we're using Poseidon because that's particularly efficient in ... the field used for the orchard proofs" (09b, Daira-Emma); ZIP 224 Additional Rationale ("primitives that are more efficient in the UltraPLONK arithmetization"); protocol.tex BLAKE2s instantiates PRF^nfSapling.
- verdict: CONSISTENT, value: medium

- target: zips/zip-0224.html, section `commitment-tree`
- context: The Sprout Merkle hash ignores the layer argument. The Sapling and Orchard Merkle hashes include the layer, which gives domain separation between layers. Daira-Emma links this to the security reduction: a Merkle tree is weaker than its hash by a factor, and layer separation reduces that loss.
- evidence: "what adding the layer does is" (09a, Daira-Emma, cut off and garbled); protocol.tex l.8709/8744 area "The prefix l* provides domain separation between inputs at different layers"; the security-gap reasoning is absent from the source.
- verdict: UNSURE, value: medium

### zips/zip-0225.html

- target: zips/zip-0225.html, section `transaction-format` (flagsOrchard row)
- context: The enableSpendsOrchard and enableOutputsOrchard flags have two purposes. Coinbase transactions set enableSpendsOrchard to 0, which keeps the old rule that a coinbase cannot spend shielded funds. Also, if a bug affects only the spend side or only the output side of the Action circuit, a soft fork can switch off nonzero-valued transfers on that side by requiring the flag to be 0.
- evidence: "that was the same motivation for enable spends enable outputs" (10, Daira-Emma); protocol.tex l.14285-14300 "it would be possible to use these flags in a soft fork ... to effectively switch off nonzero-valued transfers".
- verdict: CONSISTENT, value: high

## CLASH (dropped; source wins)

- 09a host: Sapling's commitment "randomness" (trapdoor) uses the tree position. Daira-Emma corrected this on air: the position goes into rho. protocol.tex l.3995: rho "can only be computed once its position in the note commitment tree ... is known".
- 09a host: in Sapling "you needed to compute the nullifier first before you insert it in the tree". The order is the reverse: same source line l.3995.
- 09a and 09b, Daira-Emma: BLAKE2s is "the only use" in Zcash (said once of CRH^ivk, once of PRF^nfSapling). protocol.tex l.9555: "BLAKE2s is used to instantiate PRF^nfSapling, CRH^ivk, and GroupHash^J*".
- 10 host: ZIP 248 "effectively gets rid of consensus branch IDs". zip-0248.rst l.445 keeps the field: "nConsensusBranchId ... Consensus branch ID (nonzero)", and l.1158 keeps it in the txid personalization.
- 10 host: "We set expiry height to 40 generally". From NU7 the recommended default is 120: zip-0218.md l.656 "The default expiry delta of 40 blocks ... is tripled from NU7 activation".
- 10 host: bound notes set rseed to a chosen value in place of randomness. zip-0212.rst l.178: "the sender MUST instead sample a uniformly random 32-byte sequence rseed".
- 10 host: enableCrossAddress = 0 means "you can only send coins to ... your diversified addresses". protocol.tex l.6423: the flag lets "the expanded receiver of the output note ... be different from the expanded receiver of the input note"; a different diversified address has a different (g_d, pk_d), so it counts as cross-address.
- 10 Daira-Emma: the "MTP + 90 x 60 seconds" nTime upper bound "is indeed different" after NU7. protocol.tex l.14705-14707 keeps 90 x 60 seconds with no NU7 variant; NU7 changes the averaging window (PreNUSeven/PostNUSevenPoWAveragingWindow), which is a different rule.

## Strong context for sections or ZIPs with no page yet

- Spec 5.4.1.1 SHA-256: SHA256Compress takes exactly one 512-bit block with no padding step; Sprout Merkle hash feeds it two 256-bit children (09a).
- Spec 5.4.1.5 CRH^ivk: BLAKE2s fits because one compression of a 64-byte input does the job in-circuit; truncation to 251 bits bounds ivk so one address has one ivk (09a, Daira-Emma).
- Spec 5.4.1.3 hSig: two nullifiers in the hSig input are redundant (one unique nullifier would do); the shape is inherited from Zerocash, which used SHA256Compress (09a, Daira-Emma; UNSURE).
- Spec 5.4.2 PRFs: a PRF is a keyed hash; the 4-bit prefixes separate uses of SHA256Compress, and the bit patterns left room for 3 inputs/outputs or a new key type (09b, matches spec note).
- Spec 5.4.2 PRF^expand: built on BLAKE2b by hand because BLAKE2b has no standard keyed PRF mode; BLAKE3 has one (09b, Daira-Emma).
- Spec 5.4.2 PRF^nfOrchard / 5.4.1.10 Poseidon: Poseidon has seen some cryptanalysis; current thinking favors binary hashes, so post-quantum designs will likely drop it (09b, Daira-Emma; opinion).
- Spec 5.4.3 symmetric encryption: one scheme only (ChaCha20-Poly1305, zero nonce), so every key must be single-use; the IETF variant has a 96-bit nonce (09b).
- Spec 5.4.4 PRP: FF1-AES-256 with an empty tweak; the empty tweak is stated only to make the cited standard well defined (09b).
- Spec 5.4.5 KA/KDF: the KDF input includes the recipient's key, so a quantum adversary cannot decrypt without the address; internal addresses stay private (09b; matches zip-2005.md l.131-133 on privacy against adversaries "without knowledge of the notes' addresses").
- Spec 5.4.5 KA Orchard: the spec excludes the identity point; an implementation mismatch with the circuit was one of the 2026 vulnerabilities (09b, Daira-Emma; UNSURE).
- Spec 7.1 txn rules: the "transaction must have inputs and outputs" rule is cargo cult from Bitcoin and unenforceable because of dummies (10, Daira-Emma; opinion).
- Spec 7.1 txn rules: the genesis coinbase output is unspendable, which mirrors a Bitcoin Core bug; in Zcash its value is zero because of the slow start (10, Daira-Emma; matches spec note).
- Spec 7.6 block header: the reserved 32-byte field later carried hashFinalSaplingRoot, then hashLightClientRoot and hashBlockCommitments (10).
- Spec 7.6 Merkle root: Bitcoin's odd-layer duplication flaw (CVE-2012-2459); zcashd and Zebra apply the check that defeats it (10, Daira-Emma).
- Spec 7.6 proof of work: PoW is the Equihash check together with the double-SHA-256 difficulty check (10, Daira-Emma).
- Spec 7.7 Equihash: memory-hard design for ordinary computers; ASICs now dominate (10).
- ZIP 2006: enableCrossAddress exists so that an emergency soft fork can require it to be 0, the same reasoning as enableSpends/enableOutputs (10, Daira-Emma).
- ZIP 2005: pre-NU6.3 Orchard senders could choose any rcm, so note commitments are not post-quantum binding; the Ironwood derivation fixes that (09a, Daira-Emma; consistent with zip-2005.md Motivation).
- ZIP 248: v7 format with typed bundles so new bundle types can be added with less format churn (10; branch ID claim is a CLASH above).
