# Candidates C: transcripts 06, 07, 08

Source checked: zcash/zips at c41951c (scratchpad/zips-upstream, identical protocol.tex). Line numbers are protocol.tex lines at that commit. Transcripts: 06-zk-snarks.txt (spec 4.1.13, 4.18), 07-sending-receiving-scanning.txt (spec 4.7.3, 4.8.3, 4.20, 4.22), 08-signatures-balance-binding.txt (spec 4.10, 4.13; Daira-Emma Hopwood joins as guest).

## Main list

### From 06-zk-snarks.txt

- target: protocol/introduction.html#overview (paragraph "A transaction also includes computationally sound zk-SNARK proofs")
  - context: The wallet that builds the transaction makes the proofs. Full nodes check them as part of transaction validation. Zcash has used three proving systems: BCTV14 for Sprout before Sapling, Groth16 for Sapling (and for Sprout after Sapling), and Halo 2 for Orchard from NU5.
  - evidence: "Zcash uses a client side proving" (06); "ZK proof, this is the client... ZK verify is like your zebra node" (06). Source: abstractzk, lines 5582-5600 ("Zcash uses three proving systems").
  - verdict: CONSISTENT. value: high

- target: protocol/introduction.html#introduction (the "Orchard" name paragraph) and #overview (pool list, "The Ironwood pool has the same shielded protocol")
  - context: The pre-NU6.2 Orchard Action circuit had a soundness bug in its implementation that could have allowed a balance violation; the specified statement was correct. NU6.2 deployed a corrected circuit with a new verifying key. From NU6.3, new payments to Orchard addresses go to the Ironwood pool, because sending to the Orchard pool is restricted.
  - evidence: "the specification is correct but the bug is in the implementation" (06). Source: \vuln callout after actionstatement, lines 8401-8410; lines 3730-3733 ("new payments to Orchard ... addresses will go to the Ironwood pool", cites ZIP-326).
  - verdict: CONSISTENT. value: high

- target: zips/zip-0224.html#proving-system
  - context: Halo 2 has no trusted setup. The Halo 2 library generates the parameters for a circuit on the fly, so there are no parameter files to download and no MPC ceremony.
  - evidence: "parameters for a given circuit implementation are generated on the fly" (06, read aloud). Source: lines ~5146-5150 (nufive block in abstractzk).
  - verdict: CONSISTENT. value: high

- target: zips/zip-0224.html#circuit
  - context: The deployed Orchard Action circuit had an implementation bug before NU6.2 (variable-base scalar multiplication gadget). Proofs made before NU6.2 verify only with the old key and later proofs only with the corrected key. The two circuits differ only by added copy constraints.
  - evidence: "bugging it's variable base scalar multiplication gadget" (06). Source: \vuln callout, lines 8401-8410.
  - verdict: CONSISTENT. value: high

- target: zips/zip-0209.html#motivation
  - context: Two real cases show why a balance-violation backstop matters. BCTV14 had a soundness bug that allowed Sprout counterfeiting, and the pre-NU6.2 Orchard circuit had a soundness bug that could have allowed balance violation. A turnstile on each pool limits the damage of such a bug to the value in that pool.
  - evidence: "which would have allowed B balance violation" (06). Source: \vuln callout lines 8401-8410; BCTV14 vuln line ~12700 ("balance violation"). The "limits the damage" sentence paraphrases ZIP 209 motivation, not a new rule.
  - verdict: CONSISTENT. value: high

- target: protocol/notation.html#notation (the \(\bot\) entry)
  - context: \(\bot\) (read "bottom") is a marker for "no value" or "failure". It has no relation to the bottom of a Merkle tree and it is not zero. Examples: a sender can set ovk to \(\bot\) so that nobody can decrypt the outgoing ciphertext later; "if cm_x = \(\bot\), repeat with a different rseed" handles an exceptional case; decryption returns \(\bot\) on failure.
  - evidence: misreading in 06: "using the Merkel tree depth to its advantage... it was at the bottom"; in 07: "or the bottom which is like or zero". Source: notation line 3431; ovk = \(\bot\) at lines 6596-6606 (pnote: forward secrecy); "If cm_x = \(\bot\), repeat" line 6773.
  - verdict: CONSISTENT (the context); the speaker's reading is a misreading, see Clash list. value: high

### From 07-sending-receiving-scanning.txt

- target: protocol/introduction.html#overview (paragraph on the "key-private" transmission key)
  - context: Each Sapling or Orchard output uses a fresh ephemeral key. The sender combines its ephemeral secret esk with the recipient's pk_d. The recipient combines its ivk with the on-chain epk. Both get the same Diffie-Hellman shared secret, so no out-of-band channel is necessary.
  - evidence: "Alice's ESK is multiplied by Bob's... diversified payment key" (07). Source: saplingandorchardinband, line 7854 equivalent at c41951c ("encrypted by a fresh ephemeral public key"); encryption steps lines ~8736-8740.
  - verdict: CONSISTENT. value: high

- target: protocol/introduction.html#overview (paragraph "The recipient can use the receiving key to scan the block chain")
  - context: In Sapling and Orchard, scanning needs only ivk and nk, not the spending key (Sprout needed the spending key). The wallet tries to decrypt every output with ivk. For each note it finds, it computes the nullifier with nk and watches for that nullifier to learn when the note is spent.
  - evidence: "try to decrypt every single note that you see" (07). Source: scan section, lines 9177-9183 ("requires only the nk and ivk key components, rather than a spending key as in Sprout") and the algorithm after it.
  - verdict: CONSISTENT. value: high

- target: protocol/introduction.html#overview (full viewing key paragraph, "additional ciphertext")
  - context: The outgoing viewing key is only used for the extra outgoing ciphertext, so that the sender can recover what it sent. The note itself does not use ovk. A sender can choose no ovk (\(\bot\)) for forward secrecy; then not even the sender can decrypt the payment after it deletes its own copy.
  - evidence: "It's definitely not used in note creation" (07). Source: lines 6590-6606 (ovk choices and pnote); lines 8739-8741 (random ock when ovk = \(\bot\)).
  - verdict: CONSISTENT. value: high

- target: protocol/introduction.html#footnotes (note 3, inferences from the number of inputs and outputs)
  - context: Shapes leak meaning: two inputs and one output looks like consolidation; one input and two outputs looks like a payment with change. Wallets add dummy notes to hide the real count, and randomize the order of descriptions so that a fixed order (for example, change always last) does not fingerprint the wallet or exchange that built the transaction.
  - evidence: "two inputs and one output is uh looks like consolidation" (07); "you can fingerprint wallets" (07). Source: dummynotes ("obscure the number of real shielded inputs"); lines 6545/6684/6794 ("the sender SHOULD randomize the order"). The SHOULD stays a SHOULD; do not restate it as a rule.
  - verdict: CONSISTENT. value: high

- target: protocol/introduction.html#overview (paragraph on note position and "unspent valid note")
  - context: A received note becomes spendable only after a block includes it, because a spend must show a Merkle path to an anchor of an earlier block. A reorganization can remove the block that created a note, and a note can change from unspent to spent as the chain grows.
  - evidence: "you need the commitment path in the Merkel tree, which is only fixed once the transaction is in the block" (07, audience). Source: anchor rule lines ~4380-4382 ("MUST refer to some earlier block's final treestate"); lines 8059-8061 (reorganizations).
  - verdict: CONSISTENT. value: medium

- target: zips/zip-0212.html#changes-to-the-process-of-receiving-sapling-or-orchard-notes (mempool decryption paragraph)
  - context: Wallets decrypt mempool transactions to show an incoming payment at once, as "receiving" and not yet spendable. Some apps use this to deliver a one-time code in a memo in seconds. The result is provisional and private until the transaction is mined.
  - evidence: "exactly difference between receiving and received" (07). Source: lines 8062-8065 ("MUST NOT assume that the transaction will be mined and MUST treat the decrypted information as provisional, and private"). Product names (Zashi, zcash.me) are speaker examples; omit them.
  - verdict: CONSISTENT. value: medium

- target: zips/zip-0212.html#changes-to-sapling-and-orchard-note-plaintexts
  - context: The lead byte works like a version number for the note plaintext. Orchard notes always use 0x02 because Orchard came after the grace period. From NU6.3, Ironwood notes use 0x03 or higher, and the Orchard and Ironwood lead byte sets stay disjoint.
  - evidence: "people call the ... lead bite the version" (07). Source: lines 3920-3927 (nnotes on lead bytes).
  - verdict: CONSISTENT. value: medium

- target: zips/zip-0224.html#circuit ("a single (possibly dummy) note being spent")
  - context: A dummy spend has value 0, so the circuit does not check its Merkle path, and the wallet supplies a dummy path. A dummy output is a normal output with value 0 to a random address.
  - evidence: "this will not be checked because V is equal to zero" (07). Source: orcharddummynotes, lines ~6968-6991 ("this will not be checked, because v = 0").
  - verdict: CONSISTENT. value: high

- target: protocol/notation.html#notation (the \(x \leftarrowR f(s)\) entry)
  - context: Example: "\(\mathsf{rcv} \leftarrowR \mathsf{ValueCommit.GenerateTrapdoor}()\)" means "draw a fresh random trapdoor". Every arrow with R is a fresh random choice by the party that runs the step.
  - evidence: "This little R with the arrow here really means like roll the dice" (07). Source: line 6758 (Orchard sending, rcv sampling).
  - verdict: CONSISTENT. value: medium

### From 08-signatures-balance-binding.txt

- target: protocol/introduction.html#overview (sentence "various measures are used to make sure that an unauthorized party cannot change the transaction")
  - context: The proving systems are malleable: someone who sees a proof can change it into a different valid proof without the secret inputs. So Zcash signs a hash of the transaction (the SIGHASH) and ties the proofs to it, which stops reuse of parts of a transaction in another one.
  - evidence: "the BCTV14 and groth 16 and Halo proving systems used are malleable" (08, read aloud). Source: sighash section, lines ~7119-7126.
  - verdict: CONSISTENT. value: high

- target: protocol/introduction.html#overview (sentence "A transfer of value between chain value pools ... is always revealed")
  - context: The spec models every move between pools as two steps through a per-transaction "transparent transaction value pool": value leaves one pool into it, then goes into another pool. This per-transaction pool is not the transparent chain value pool. A positive valueBalance takes value out of a shielded pool into it. (The "deferred development fund pool" in the list is the lockbox.)
  - evidence: "think of everything as going via the um transparent transaction value pool" (08, Daira). Source: lines ~3702-3712 (transparentTxValuePool); saplingbalance and orchardbalance ("treated like an input to the transparent transaction value pool"); lockbox line ~14266.
  - verdict: CONSISTENT. value: high

- target: protocol/introduction.html#overview (sentence "the value commitments ... are checked outside the zk-SNARK")
  - context: Value commitments are homomorphic: adding two commitments gives a commitment to the sum. A validator adds input commitments, subtracts output commitments and the public balance, and gets a public key. Only a signer who knows all the commitment randomness can sign with the matching private key, so one binding signature proves balance, proves knowledge of the randomness, and ties the bundle to the SIGHASH.
  - evidence: "it's kind of doing three things bundled in one" (08, Daira). Source: lines 4292-4298 (homomorphic property); saplingbalance lines ~7290-7310 ("dual rôle") and the sum/range argument after it.
  - verdict: CONSISTENT. value: high

- target: zips/zip-0143.html#hashjoinsplits ("the signatures are omitted, but the JoinSplit proofs are in the signature hash")
  - context: The proofs go into the hash because the proving systems are malleable; signing over them stops a third party from swapping in an altered proof. The joinSplitSig is left out because it is the signature over this hash.
  - evidence: "The hash does not cover the field join split sig" (08). Source: sighash section lines ~7119-7140.
  - verdict: CONSISTENT. value: high

- target: zips/zip-0143.html#deployment
  - context: The ZIP 143 algorithm is used only for v3 (Overwinter) transactions. Later versions use ZIP 243 (v4), ZIP 244 (v5) and ZIP 229 (v6). The original v1/v2 algorithm from Bitcoin still has no full specification (ZIP 76 is "to be written").
  - evidence: "the overwinter only pre-sapling ... as divided in zip 143" (08); Daira: "still hasn't been documented properly" (08). Source: sighash consensus rules, lines ~7164-7172.
  - verdict: CONSISTENT. value: high

- target: zips/zip-0225.html#motivation
  - context: A transaction with no Orchard actions can still use v5 to get a non-malleable transaction ID.
  - evidence: "may be used for that reason whether or not action transfers are present" (08, read aloud). Source: lines 7157-7158.
  - verdict: CONSISTENT. value: high

- target: zips/zip-0225.html#transaction-format (paragraph "If valueBalanceSapling is not present, then v^balanceSapling is defined to be 0")
  - context: The spec uses two names on purpose. valueBalanceSapling is a field, and it is absent when there are no Sapling spends or outputs. v^balanceSapling is a value that always exists, and it is 0 when the field is absent.
  - evidence: "that's precisely the reason for giving them different names" (08, Daira). Source: ZIP 225 field notes (already on page); protocol.tex saplingbalance.
  - verdict: CONSISTENT. value: medium

- target: zips/zip-0216.html#motivation (the "point of order two")
  - context: The Jubjub curve has 8·r points. The order of any point divides 8·r, so it is one of 1, 2, 4, 8, r, 2r, 4r, 8r. The protocol works in the subgroup of prime order r; points of order 1, 2, 4 or 8 are "small order", and (0, -1) is one of them.
  - evidence: "the possible orders are uh 1 2 4 8 um r ... 2 r 4 r 8 r" (08, Daira; clock analogy). Source: jubjub, line 12072 (h_J := 8); small order checks lines 6234-6235.
  - verdict: CONSISTENT. value: medium

- target: protocol/notation.html#notation (the "a + b ... group elements" entry)
  - context: Balance and binding formulas also use a boxed plus and a diamond plus. These are defined later, in the signature-with-key-monomorphism section: the boxed plus works on signing keys (scalars), the diamond plus on validating keys (curve points).
  - evidence: "the diamond ones are in the group and the um square ones are in the field" (08, Daira). Source: abstractsigmono, lines 5135-5155.
  - verdict: CONSISTENT. value: medium

- target: zips/zip-0211.html#motivation
  - context: Sprout is no longer the only pool closed to new value. From NU6.3, sending to the Orchard pool is restricted too, and new payments to Orchard addresses go to the Ironwood pool.
  - evidence: "Sprout and Orchard are the only ones you can ... send funds back into" (08, Daira; inverted in captions, she means cannot). Source: lines 3730-3733.
  - verdict: CONSISTENT. value: medium

## Clash and flagged items (dropped from the proposal)

- CLASH (06, 07): "Ironwood, which is basically orchard uh with some bug fixes". Source line 3259: "The Ironwood pool uses the same shielded protocol as the Orchard pool." The circuit fix was at NU6.2, and the bug "is in the circuit implementation only; the Action statement specified above is as intended" (lines 8402-8404).
- CLASH (06, 07): \(\bot\) read as the bottom of the Merkle tree, or as zero. Source line 3431: "\(\bot\) is a distinguished value used to indicate unavailable information, a failed decryption or validity check, or an exceptional case."
- UNSURE (06): the bug meant "you could sort of mint as many nullifiers as you wanted for the same note". Source says only "could have allowed balance violation" (line 8403). Do not use the mechanism.
- STALE (07): fee "above 10,000 zats ... 5,000 zs per action", "up to 4x". This matches ZIP 317 Revision 0/1. Revision 2 (status Proposed, from FEE_REDUCTION_HEIGHT 3590000) sets marginal_fee 1000 and weight_ratio_cap 10. Do not add.
- UNSURE (08): Daira says the Orchard hash-to-curve was recently checked as consistent with the published RFC 9380. Source still cites the draft ID-hashtocurve (lines 12419-12652). Unverifiable here.
- UNSURE (06): "Statistical zero knowledge ... even computationally unbounded attackers can't generate indistinguishable proof" (garbled). Skip.

## For later (no page yet)

- Spec 4.1.13 (abstractzk): completeness / knowledge soundness / statistical ZK as a "checklist"; Where's Waldo cutout analogy; "validate signatures, verify proofs" terminology; non-malleability as mempool proof-swap risk.
- Spec 4.18.4 (actionstatement): primary input = public, auxiliary = private; why scalar decompositions must be canonical (nullifier double-spend risk); why Orchard has no epk integrity check (ZIP 212).
- Spec 4.7.3 / 4.20: domain separators [4]/[5] swapped for Orchard "due to an oversight" (already in ZIP 212); esk = 0 retry.
- Spec 4.10 / ZIP 244: affecting vs authorizing data (Daira: SIGHASH_ALL covers affecting data); Daira says the anchor is no longer affecting data in v6 (UNSURE, check ZIP 229).
- Spec 4.13/4.14: binding-signature security argument (zero mod r plus bounded action count means zero in integers; Daira says now formalized for Ironwood); synthetic blinding factor from Bulletproofs/Mimblewimble.
- ZIP 224 security (or a Halo 2 page): no trusted setup, but security still needs unknown discrete-log relations between hash-to-curve generators; a quantum computer that finds one breaks it (Daira).
- ZIP 2005 / quantum: split "post-quantum" into recoverable, private, secure (speaker framing).
- ZIP 229 / NU6.3 consensus branch ID (speaker noted it missing from an older spec PDF; current source has it).
