# Candidates B: transcripts 035 (notes), 04 (transactions), 05 (Merkle trees)

Source check note: all line numbers are for protocol/protocol.tex and zips/ in scratchpad/zips-upstream at c41951c, the STE source commit.

Most material in these three talks is about spec sections 3.2 to 3.9 and 4.9, which have no STE page yet. The main list keeps items that bear on the overview in section 1.2, on notation, and on ZIPs 212, 224 and 225.

## Main list

### From 035-notes-commitments-nullifiers.txt

- target: protocol/introduction.html, section `overview`
- context: Bitcoin removes a spent output from the UTXO set, so all observers can see which output was spent. Zcash keeps two structures for each shielded protocol: an append-only note commitment tree, and a nullifier set. A spend adds a nullifier and removes nothing from the tree. The nullifier set, not the tree, stops double-spends.
- evidence: "If a UTXO is removed, then you can tell that it was spent" (035); also "that subtractive approach is not going to work for Zcash" (05). Source: protocol.tex §3.8 lines 4402-4405, "unlike the UTXO set, it is not the job of this tree to protect against double-spending, as it is append-only."
- verdict: CONSISTENT. value: high

- target: protocol/introduction.html, section `overview` (the bullet "It is infeasible to cause the nullifier of the output note to collide with the nullifier of any other note")
- context: This bullet is the defence against the "Faerie Gold" attack. In that attack, an adversary sends two notes that have the same nullifier. Both notes look valid to the recipient, but only one of them can be spent. A recipient could defend by keeping a list of all received ρ values, but then a spending key alone is no longer sufficient to recover all funds. So the protocol makes nullifier uniqueness a property of the note construction.
- evidence: "there's a kind of attack called a fairy gold attack" and "two notes collide in the nullifier" (04, Daira-Emma). Source: protocol.tex §8.4 "Faerie Gold attack and fix", lines 15892-15950.
- verdict: CONSISTENT. value: high

- target: zips/zip-0224.html, sections `notes` and `nullifiers`
- context: The page says that ρ is the nullifier of the note spent in the same action, so ρ is unique. Nodes already reject a repeated nullifier, so this uniqueness needs no cryptographic assumption. Sapling got a unique ρ differently: ρ is computed from the note commitment and the note position in the tree. So a Sapling wallet can compute a nullifier only after the note is mined and its position is known (a "positioned note"). That extra state added complexity to implementations and to the specification. Orchard removes it: the note itself contains ρ.
- evidence: "we have that unique value as a source of randomness for the output note" (04, Daira-Emma); "you need to wait until the note is in the tree" (035). Source: protocol.tex §3.2 lines 3993-3997 ("this can only be computed once its position ... is known"), §8.4 lines 16018-16021 and 16050-16053 ("this ensures (without any cryptographic assumption) that all ρ values ... are unique").
- verdict: CONSISTENT. value: high

- target: protocol/notation.html, section `notation` (the entry for ⊥)
- context: A concrete example of ⊥ as "an exceptional case": NoteCommit^Orchard can return ⊥. The probability is insignificant. If it occurs, the sender discards the note and makes it again with a different rseed.
- evidence: "sometimes the note commitment function just fails to produce a valid value" (035). Source: protocol.tex §3.2 lines 4026-4027; §4.7.3 line 6773 ("If cm_x = ⊥, repeat the above steps using a different rseed").
- verdict: CONSISTENT. value: medium

- target: protocol/introduction.html, section `overview`
- context: Each shielded protocol has its own note commitment tree and its own nullifier set. Sprout, Sapling and Orchard nullifiers are disjoint, even when two of them have the same bit pattern. A note in one pool cannot be spent in a different pool, and value moves between pools only through the revealed balancing amounts.
- evidence: "sprout, sapling, and orchard all have completely different Merkel trees" (035). Source: protocol.tex §3.9 lines 4450-4451 ("considered disjoint, even if they have the same bit pattern").
- verdict: CONSISTENT. value: medium

- target: protocol/introduction.html, section `overview` (the Ironwood pool lines)
- context: The Ironwood pool uses the Orchard shielded protocol, but it has its own note commitment tree and its own tree state. So the specification now separates "shielded protocol" (the rules) from "pool" (the value and the tree). Before Ironwood, each shielded protocol had exactly one pool, and these two terms had the same scope.
- evidence: "in the ironwood upgrade there will be two pools associated with the orchard ... protocol" (04, Daira-Emma); "Is there going to be a new commitment tree for Ironwood? ... yes" (05). Source: protocol.tex §3.2 lines 3718-3721 ("Each shielded pool operates according to the rules of a shielded protocol, and has its own treestate"); line 4382 (Ironwood anchor refers to an earlier block's final Ironwood-pool treestate); line 4433 (Ironwood-pool note commitment tree capacity).
- verdict: CONSISTENT. value: medium

### From 04-transactions.txt

- target: protocol/introduction.html, section `overview` (the Sprout parenthesis and the balance sentences)
- context: A Sprout JoinSplit has two inputs and two outputs. This shape is sufficient for any payment only because a later JoinSplit in the same transaction can spend an output (for example, the change) of an earlier JoinSplit. "Interstitial tree states" support this chain. Each JoinSplit must balance by itself. Sapling and Orchard cannot spend an output of the same transaction. This is acceptable because only the whole transaction must balance.
- evidence: "two in two out construction is universal, but it's only universal if you allow" (04, Daira-Emma). Source: protocol.tex §3.4 lines 4211-4250; §3.6 lines 4311-4315 ("not an onerous restriction because, unlike Sprout where each JoinSplit transfer must balance individually").
- verdict: CONSISTENT. value: high

- target: protocol/introduction.html, section `overview` ("the value commitments ... are checked outside the zk-SNARK")
- context: Value commitments are homomorphic: the sum of a commitment to v1 and a commitment to v2 is a commitment to v1 + v2. The random blinding values also add. So a verifier can add the input commitments, subtract the output commitments, and check the result against the net transparent amount, with no value revealed. Because of this, each Spend, Output or Action proof is independent of the others, and wallets can compute proofs in parallel or in advance.
- evidence: "you also add the randomness" (04, Daira-Emma); "allows all of the ZK snark statements to be independent" (04). Source: protocol.tex §3.6 lines 4292-4304 (and §3.7 lines 4349-4355).
- verdict: CONSISTENT. value: high

- target: protocol/introduction.html, section `overview` ("various measures are used to make sure that an unauthorized party cannot change the transaction")
- context: For Sapling and Orchard, the balance check is a binding signature. The signing key is derived from the value commitments and the balancing value. Only a signer who knows the sum of the commitment randomness can make a valid signature, and the signature verifies only when the value part of the sum matches the balance. The signature also binds the Output descriptions to this transaction, so an adversary cannot replay them in a different transaction.
- evidence: "when you make a binding signature you're effectively at the same time proving balance" (04, Daira-Emma). Source: protocol.tex §4.13 lines 7267 and 7293-7300 (the "dual rôle" list).
- verdict: CONSISTENT. value: medium

- target: protocol/introduction.html, section `overview` ("Its note commitment was publicly revealed on the block chain before that point")
- context: A spend refers to an "anchor": the root of the note commitment tree at the end of some earlier block. The anchor is an earlier root because a transaction creator does not know where a miner will put the transaction in a block. The nullifier set always changes together with the tree, so an anchor also identifies one state of the nullifier set. The name is like an HTML anchor: a reference to a fixed point.
- evidence: "remember when you mine a transaction, you don't know where it's going" (04); "if the ahref in HTML is anchor href" (05). Source: protocol.tex §3.4 lines 4190-4194 and 4248-4250.
- verdict: CONSISTENT. value: high

- target: protocol/introduction.html, section `footnotes` (note 1, Zerocash terms)
- context: Zerocash had two operations: "Mint" (to make a new coin from public value) and "Pour" (to spend coins). Zcash has neither. A JoinSplit description has a public input and a public output, so one JoinSplit does both jobs.
- evidence: "they used mint and pour ... pour was effectively what they called join splits" (04, Daira-Emma). Source: protocol.tex §4.12 lines 7250-7252 ("The addition of v_pub^old to a JoinSplit description subsumes the functionality of both Mint and Pour").
- verdict: CONSISTENT. value: medium

- target: zips/zip-0225.html, sections `transaction-format` and `orchard-action-description-orchardaction`
- context: Two layout choices have a reason that the page does not give. First, the Orchard proof is outside the Action descriptions, because Halo 2 can aggregate many proofs into one, which saves space and verification time. Second, a v4 transaction stored an anchor in each Spend description. A v5 transaction stores one anchor (anchorSapling, anchorOrchard) for all spends of that pool, so all Sapling spends in a v5 transaction use the same anchor.
- evidence: "the zk snark proof is encoded outside the action description" and "encoded once and shared between all spend descriptions" (04, read from spec). Source: protocol.tex §3.6 lines 4322-4323, §3.7 lines 4358-4363, §7.1 line 14464.
- verdict: CONSISTENT. value: high

- target: zips/zip-0224.html, section `circuit`
- context: An Action is equivalent to a Sapling Spend paired with a Sapling Output. In Sapling, that pair needs two statements and two proofs; Orchard has one statement for the pair. The Action shape also hides how many notes are spent and how many are made. Only the number of Actions is visible, so the privacy gain is small but simpler to reason about.
- evidence: "you can tell more about the shape of a transaction in Sapling" (04, Daira-Emma). Source: ZIP 224 "Circuit" (single circuit for spends and outputs, possibly dummy notes) and "Security and Privacy Considerations" ("arity-hiding nature of Orchard actions").
- verdict: CONSISTENT. value: medium

- target: zips/zip-0225.html, section `alternatives`
- context: The page says that the removal of v4 support also ends Sprout. Context: v4 support has a cost for nodes. To validate a Sprout JoinSplit chain, a node builds a temporary tree state from the anchor plus the earlier JoinSplits of the transaction, and then discards it. v5 transactions have no such path. The spec editor considers this code an attack surface and wants v4 support removed (her opinion).
- evidence: "we should get rid of V4 because it adds additional attack surface" (04, Daira-Emma). Source: protocol.tex §3.4 lines 3790-3800 (interstitial tree states). ZIP 225 is silent on the opinion.
- verdict: CONSISTENT (mechanism); opinion attributed. value: medium

### From 05-merkle-trees.txt

- target: protocol/introduction.html, section `overview` ("the spender proves only that some revealed commitment for that note exists")
- context: The note commitments are the leaves of a Merkle tree. Each internal node is the hash of its two children, so the root commits to all leaves. To show that a commitment is in the tree, the spender gives the sibling hash at each layer, from the leaf to the root. The verifier hashes up the path and compares the result with the anchor. In Zcash this check is inside the zk-SNARK, so the leaf and the path stay secret.
- evidence: "at every decision point you give the other node" (035, Andrew); "I call them sibling hashes" (05, Daira-Emma). Source: protocol.tex §4.9 Merkle Path Validity (line 7019 onward) and §4.17 Spend statement (Merkle path to the anchor rt).
- verdict: CONSISTENT. value: high

- target: zips/zip-0224.html, section `commitment-tree`
- context: The Sapling and Orchard trees share two design details. The hash at each internal node includes the layer number. (Sprout's MerkleCRH takes the layer but does not use it.) Empty leaves hold a fixed "uncommitted" value that no note commitment can produce: 1 for Sapling and 2 for Orchard. So no extra security assumption is necessary, but Sprout uses all-zero bits and must assume nobody can find a note with that commitment.
- evidence: "for sapling and orchard the hash also depends on the layer number" and "values that couldn't otherwise occur" (05, Daira-Emma). Source: protocol.tex §4.9 lines 7045-7051; §5.3 lines 9370-9377; §5.4.1.3 lines 9589, 9619, 9645.
- verdict: CONSISTENT. value: medium

- target: zips/zip-0224.html, section `curves`
- context: A curve cycle needs prime-order curves. So Pallas and Vesta cannot be twisted Edwards curves like Jubjub, which have one addition formula for all inputs. Pallas has exceptional cases, for example the point at infinity. The Orchard circuit uses cheaper incomplete addition for Sinsemilla. An adversary who forces an exceptional case would get a discrete-log relation, and that is assumed infeasible.
- evidence: "because it's a prime order curve you can't use twisted edwards curves" (05, Daira-Emma). Source: protocol.tex line 16270 ("The Pallas curve is prime-order"), lines 7098 and 8438 (incomplete addition in the circuit for Sinsemilla, with proof). The claim "a cycle forces prime order" is not in the source.
- verdict: UNSURE (facts CONSISTENT, the cycle reason is unverified). value: medium

## CLASH items (dropped from the proposal)

- 035 line 273 (Mark): "Orchard for example has a depth of 32 whereas sapling has a depth of 29". Source protocol.tex §5.3 lines 9325-9330: MerkleDepth^Sprout := 29, MerkleDepth^Sapling := 32, MerkleDepth^Orchard := 32. (Corrected in talk 05.)
- 035 lines 65-66 (Mark): the proof shows the nullifier "has not been seen before by the chain". Source protocol.tex §1.2 lines 3340-3341: "Outside the zk-SNARK, it is checked that the nullifiers for the input notes had not already been revealed".
- 04 lines 354-357 (Daira-Emma, likely a slip): in Sapling "the commitment depends on its position". Source protocol.tex §3.2 lines 3993-3997 and §8.4 lines 16018-16021: the note commitment is position-independent; ρ is computed from cm and the note position.
- 035 line 162 (Mark): "I don't think we're moving to 0x03 anymore". Source protocol.tex §5.5 lines 3901-3907 and 3925: from NU6.3, the allowed lead byte for Ironwood-pool notes is 0x03 ("Note plaintexts for Ironwood-pool notes MUST have leadByte ≥ 0x03").
- 035 lines 369-376 (Mark): ZIP 212 key agreement explained as a box with two locks passed back and forth. That is a three-message exchange. ZIP 212 Motivation: the sender computes KA.Agree(esk, pk_d) and the recipient computes KA.Agree(ivk, epk), with one message.
- 035 lines 393-394 (Andrew): NoteCommit^Orchard is valid on maybe "a half or a quarter of the space", so a retry takes "a few attempts". Source protocol.tex §3.2 line 4026: ⊥ "happens with insignificant probability".
- 035 line 56 (Mark): rcm is "used to prove that you are the proper spender". Source protocol.tex §3.2: rcm is the commitment trapdoor (hiding randomness of the note commitment). Spend authority comes from the spend authorizing key (spend authorization signature).

## For later (no page yet), one line each

- §5.3 / §3.8: Sprout tree depth is 29 (not 32) because SHA-256 is expensive in the circuit and each JoinSplit proves two Merkle paths (2 x 29 hashes) (05, Daira-Emma).
- §3.8 / §4.9: an all-uncommitted subtree has the same hash wherever it is, so implementations compute empty-subtree hashes once per layer (05, Daira-Emma; listener says it helped a Haskell implementation).
- §3.8 / §4.9: the spec says "leafmost" and "root" because those terms do not depend on how a reader draws the tree (05).
- §4.9: the Sapling and Orchard circuits accept non-canonical Merkle hash inputs, which avoids a costly bit decomposition (one R1CS constraint per bit); it stays safe because a forged path still needs a hash collision (05).
- §4.9: the Orchard Merkle check may pass when a hash is 0, a side effect of incomplete addition; the ZIP 2005 recovery circuit must use complete addition instead, because a quantum adversary can compute discrete logs (05).
- §3.4 / ZIP 236: before NU6, coinbase value not claimed by miners was destroyed; early pool bugs did this, and it made the supply hard to define, so NU6 requires the remainder to be zero (04, Daira-Emma).
- §3.4: the transparent UTXO state is not specified only for lack of time; the editor plans to add it (04).
- ZIP 244 / ZIP 239: v5 transactions have a txid (for users and explorers) and a wtxid (for peer-to-peer gossip); transaction version numbers and network upgrade numbers are separate sequences (04).
- §4.13 / §4.14: a Lean formalization of the balance argument exists in the Ironwood repo: balance mod the group order, then integer balance from a bound on transaction count (04).
- ZIP 302: every memo is 512 bytes and padded, so memos are indistinguishable; lead byte 0xF6 means "no memo" (035, Andrew).
- ZIP 315: wallets face a trade-off between a fast balance and a correct balance; Daira-Emma suggests a confirmed balance plus a pending balance, like a bank's cleared balance (04).
- §5.5 / ZIP 2005: lead byte 0x03 now marks Ironwood-pool note plaintexts, and the Orchard and Ironwood allowed sets must stay disjoint (protocol.tex lines 3925-3927); Mark linked a planned 0x03 to memo bundles (035).
- ZIP 2005: a third-party "Zcash names" scheme stores data in rcm and makes deliberately invalid commitments; such notes are outside the protocol and will not be quantum-recoverable (05, Daira-Emma).
