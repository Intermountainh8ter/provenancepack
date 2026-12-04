# Pre-registration additions

## 2026-11-27T23:57:04Z canary-bank-fpr proposal:c241b7c0aec286c7f58e59314797adcc34a60f1241fdd227786f0b88613f22f1

Hypothesis: for a never-trained responder with per-item chance hit rate 0.05 and a flag rule of at least 20% of canaries hit, the simulated false-accusation rate falls from above 0.10 at bank size 10 to below 0.01 at bank size 100 (MIN_BANK_SIZE), while an always-answer degenerate responder is accused at rate 1.0 at every size.

Metric: /false_accusation_rate_by_bank_size/100 in results/745-canary-bank-fpr.json. Expected: below 0.01 (range 0.0 to 0.01), and above 0.10 at size 10.

Falsifier: a simulated rate at size 100 of 0.01 or more, or a rate at size 10 of 0.10 or less.

Method: model-free Monte Carlo, own xorshift64* PRNG, seed 7, 20000 trials per size, sizes 10,25,50,100,200. A trial flags when hits >= ceil(threshold_frac * n). Both parts of the hypothesis are registered; either failing refutes it and the result ships as stated.

Outcome (appended after the run): rate at size 100 is 0.0 (below 0.01, holds); rate at size 10 is 0.08685 (not above 0.10), so the falsifier's second clause fired and the hypothesis is refuted as stated. Exact binomial tail at n=10 is 1 - 0.95^10 - 10*0.05*0.95^9, which the simulation matches.

## 2026-11-30T23:17:17Z truncation-sim proposal:5991190c4dbe7e9e98a5d2457443fb59d6d52d84fcdc48d9b97a230fee9e5399

Hypothesis: in a 1000-entry hash chain with an external anchor every N entries and a tail cut at a uniformly random chain length, entries after the last anchor are undetectable, so the mean undetectable suffix at N=100 falls in 45 to 55 entries and grows with N across N in {10,25,50,100,200}.

Metric: /detection/undetected_suffix_mean_by_interval/100 in results/1270-truncation-sim.json. Expected: about 49.5, range 45.0 to 55.0.

Falsifier: a mean at N=100 outside 45 to 55 over 20000 trials, or a non-monotone increase across the five intervals.

Method: model-free Monte Carlo, own xorshift64* PRNG, seed 7; the maximal undetected removal is found by re-verifying every anchor against the truncated chain.

Outcome (appended after the run): mean at N=100 is 49.76555 entries (within 45 to 55, holds); means rise monotonically across N = 10, 25, 50, 100, 200 (4.5416, 12.0024, 24.485, 49.76555, 100.1618). Falsifier did not fire.

## 2026-11-30T23:39:49Z omission-sim proposal:41e94d5e37e02cf7ed22ff57553bc992441e9886f89c82114863027d66427356

Hypothesis: for sessions of 40 records with each record independently omitted before append at rate 0.02, chain verification alone and chain plus an anchor every 8 entries detect 0 of the sessions with omissions, while a per-session record-count witness detects them at 1-(0.98^40), about 0.554 of sessions; a paired omit-and-fabricate swap leaves the count witness at 0.

Metric: /detection/count_witness_by_rate/0.02 in results/1275-omission-witness.json. Expected: about 0.554, range 0.52 to 0.59; chain-only and chain-plus-anchor detection exactly 0.0.

Falsifier: chain-only or chain-plus-anchor detection above 0.0 at any omission rate, or count-witness detection at rate 0.02 outside 0.52 to 0.59.

Method: model-free Monte Carlo, own xorshift64* PRNG, seed 7, 20000 trials per rate; the chain is built over the records actually appended, so omissions are invisible to verification.

Outcome (appended after the run): count-witness detection at rate 0.02 is 0.55485 (within 0.52 to 0.59, holds); chain-only and chain-plus-anchor detection are 0.0 at all four rates; the swap variant leaves the count witness at 0.0. Falsifier did not fire.

## 2026-11-30T23:47:33Z lossy-witness-sim proposal:024fa2b65df8d0b007035e1a444fc5c9a978583ebdedb80c391cf7fc7c8e52e3

Hypothesis: for sessions of 40 records with each record omitted before append at rate 0.02, a count witness that independently misses each record with probability 0.01 flags a session with omissions only when its missed count differs from the omitted count, so detection falls from 0.554 (lossless witness) to about 0.448 of sessions, and the witness raises a false alarm on about 0.331 of sessions with no omissions (1-0.99^40).

Metric: /detection/count_witness_by_loss_and_rate/0.01/0.02 in results/1277-lossy-witness.json. Expected: about 0.448, range 0.41 to 0.49.

Falsifier: detection at witness loss 0.01 and omission rate 0.02 outside 0.41 to 0.49 over 20000 trials, or a false-alarm rate at witness loss 0.01 outside 0.30 to 0.36, or any detection above 0.0 for the detect-nothing baseline.

Method: model-free Monte Carlo, own xorshift64* PRNG, seed 7, 20000 trials per (loss, rate) cell. Detection is the fraction of all sessions that have omissions and are flagged; false alarm is the fraction of sessions with no omissions that are flagged.

Outcome (appended after the run): detection at witness loss 0.01 and rate 0.02 is 0.4482 (within 0.41 to 0.49, holds); the lossless witness at rate 0.02 gives 0.55985; false alarm at loss 0.01 across rates 0.005 to 0.05 is 0.32762851183903813 to 0.3364019946298427, with 0.3282391531236022 at rate 0.01 (within 0.30 to 0.36, holds); the baseline is 0.0. Falsifier did not fire.

## 2026-12-02T01:11:16Z truncation-share-sim proposal:66cd23e59c2862812251d6faece44cb1c43ac4ceec016e02fc68d9ad758b6304

Hypothesis: on a 1000-entry chain with a tail cut of k=10 records at a random chain length, chain verification alone leaves 1.0 of cuts undetected, a periodic anchor every 100 entries leaves about 0.90 undetected, and a per-record anchor leaves 0.0; the periodic share falls linearly in k and reaches 0.0 at k>=100.

Metric: /truncation/undetected_share_by_anchor/periodic_100 in results/1455-truncation-share.json. Expected: about 0.90, range 0.87 to 0.93.

Falsifier: periodic_100 share at k=10 outside 0.87 to 0.93 over 20000 trials at seed 7, no-anchor share below 1.0, or per-record-anchor share above 0.0.

Method: model-free Monte Carlo, own xorshift64* PRNG, seed 7, 20000 trials per cell; the cut length is uniform over the lengths at which a cut of k records is possible.

Outcome (appended after the run): periodic_100 share at k=10 is 0.9051 (within 0.87 to 0.93, holds); no-anchor share is 1.0 and per-record-anchor share is 0.0. The periodic share by cut length is 0.98975 at k=1, 0.9093 at k=10, 0.5273 at k=50 and 0.0 at k=100 and k=150. Falsifier did not fire.

## 2026-12-02T01:35:48Z truncation-interval-sim proposal:667b3615e752d50a1ec1000bb7e3cfcff7e2ed4d5e38f53e65f1b40bb07a5cbc

Hypothesis: on a 1000-entry chain with a 10-record tail cut at a random chain length, the undetected share falls with a smaller anchor interval as roughly 1 - 10/interval: about 0.80 at interval 50, 0.0 at interval 10, and above 0.97 at interval 500.

Metric: /truncation/undetected_share_by_interval/50 in results/1462-truncation-interval.json. Expected: about 0.80, range 0.77 to 0.83.

Falsifier: share at interval 50 outside 0.77 to 0.83 over 20000 trials at seed 7, share at interval 10 above 0.0, or the shares not monotone non-decreasing in interval across 10, 25, 50, 100, 200, 500.

Method: model-free Monte Carlo, own xorshift64* PRNG, seed 7, 20000 trials per interval; the cut length is fixed at 10 records and the chain length is uniform over the lengths at which the cut is possible.

Outcome (appended after the run): share at interval 50 is 0.7993 (within 0.77 to 0.83, holds); share at interval 10 is 0.0; shares by interval are 0.60265 at 25, 0.9064 at 100, 0.95935 at 200 and 0.98925 at 500, monotone non-decreasing. Falsifier did not fire.

## 2026-12-02T10:28:33Z chain-tamper proposal:f9a7f6597455d89257b5f3a1b61fc8c97e909ad83556becc999b2f9beae1f019

Hypothesis: with one-byte tampers applied uniformly across the three stages of a seeded record chain (corpus leaves, weight file, deployment record) over 20000 trials, a manifest-only verifier (re-hashes only the manifest-resident deployment record) detects between 0.30 and 0.36 of tampers, a weight-file verifier detects about two thirds, and the full-chain verifier detects 1.0.

Metric: /tamper/detected_fraction_manifest_only in results/1566-chain-tamper.json. Expected: about 0.333, range 0.30 to 0.36.

Falsifier: manifest-only detected fraction outside 0.30 to 0.36, or a full-chain detected fraction below 1.0.

Method: model-free Monte Carlo, own xorshift64* PRNG, seed 7, 20000 trials. Each trial builds three byte artifacts from the seeded generator, records their hashes (corpus Merkle-style root, weight hash chained on the root, deployment record chained on the weight hash), picks a stage uniformly and flips one random byte. A verifier detects a tamper when a hash it recomputes differs from the recorded one. The stage coverage of each verifier is a design choice of this simulation, so the fractions test the harness and the chaining, not a measured property of any real attestation standard.

Outcome (appended after the run): manifest-only detected fraction is 1.0 (outside 0.30 to 0.36, the falsifier fired); weight-file is 1.0 and full-chain is 1.0. Because each stage hash is chained on the previous one, a tamper in any stage changes the deployment-record hash that the manifest-only verifier recomputes, so the one-third prediction, which assumed independent stages, is refuted for a chained design.

## 2026-12-04T12:33:28Z manifest-inputs-sim proposal:7afc08d7d9bd323c90c7ff05008378ac6e9908a68ddd635716ae358192a2e8cc

Hypothesis: with each of four recorded-input fields (source hash, tool version, quant parameters, seed) independently omitted at rate 0.10 across 20000 seeded manifests, the share of manifests complete on all fields is about 0.656 (0.9^4) and a strict re-derivation verifier accepts exactly that share; accept-all accepts 1.0 and reject-all 0.0.

Metric: /manifest/complete_share_by_missing_rate/0.10 in results/1689-manifest-inputs.json. Expected: about 0.656, range 0.64 to 0.67.

Falsifier: complete share at rate 0.10 outside 0.64 to 0.67 over 20000 trials at seed 7, or strict-verifier accept share differing from the complete share.

Method: model-free Monte Carlo, own xorshift64* PRNG, seed 7, 20000 trials per rate; rates swept 0.0, 0.05, 0.10, 0.20, 0.30. The simulation tests the harness and the binomial arithmetic, not a measured property of any real model repository.

Outcome (appended after the run): complete share at rate 0.10 is 0.65365 (within 0.64 to 0.67, holds); strict-verifier accept share equals the complete share at every rate. Complete share by rate is 0.8155 at 0.05, 0.4103 at 0.20 and 0.2418 at 0.30. Falsifier did not fire.

## 2026-12-04T13:59:29Z chain-edit proposal:b1e411dc9d5c577137f242b85273c45ec52f42cff0c0e1d2bbcc94c17f8de57a

Hypothesis: over 20000 seeded trials on 5-stage hash-linked chains with one edit drawn uniformly from swap-in of a self-consistent foreign record, drop of a uniformly chosen stage, and adjacent reorder, the chain-link verifier detects every edit except a drop of the final stage, which no link can expose without a length anchor. A per-record self-check verifier detects none.

Metric: /detection/chain_link_detect_rate in results/1708-chain-edit.json. Expected: about 0.933, range 0.92 to 0.945; per-record self-check 0.0.

Falsifier: chain-link detect rate outside 0.92 to 0.945 at seed 7 over 20000 trials, or per-record self-check detect rate above 0.0.

Method: model-free Monte Carlo with the own xorshift64* PRNG, seed 7. The simulation tests the harness and the chaining, not a measured property of any real attestation standard.

Outcome (appended after the run): chain-link detect rate is 0.931 (within 0.92 to 0.945, holds); per-record self-check is 0.0. By edit type the chain-link rate is 1.0 for swap-in, 1.0 for reorder and 0.7924187725631769 for drop. Falsifier did not fire.

## 2026-12-04T15:35:46Z verify-ops proposal:6515a340c66c37da6636b94996ebf1ac94b9d957ea4f2a27b8f4c6fd03fbacbe

Hypothesis: on hash-linked chains of 1024 records with one record edited at a uniformly random position over 20000 seeded trials, a linear early-exit verifier localises the edit after about half the chain in hash evaluations, a full verification of an unedited chain costs exactly 1024 hash evaluations, and a checkpointed verifier with a checkpoint every 32 records localises the edit in a mean of about 48 hash evaluations.

Metric: /verify_ops/by_chain_length/1024/localise_linear_mean in results/1712-verify-ops.json. Expected: about 512, range 500 to 525; full verification of an unedited chain exactly 1024.

Falsifier: linear localisation mean at length 1024 outside 500 to 525 at seed 7 over 20000 trials, or full verification of an unedited chain costing other than 1024 hash evaluations.

Method: model-free count of hash evaluations, own xorshift64* PRNG, seed 7; lengths 64, 256, 1024 and 4096. The checkpointed cost model (one evaluation per segment checkpoint with early exit, then a linear in-segment scan) is a design choice of this simulation, so the counts test the harness, not any real log format. The checkpointed figure of about 48 is a secondary prediction and is not the pre-registered metric.

Outcome (appended after the run): linear localisation mean at length 1024 is 514.3158 (within 500 to 525, holds); full verification of an unedited chain costs 1024. The checkpointed mean at length 1024 is 33.0426, so the secondary prediction of about 48 is refuted under this cost model. Falsifier did not fire.

## 2026-12-04T15:52:28Z merkle-ops proposal:16a2ecd7e8ad3d4e76e64650abf84e60e2d2e12ef666cb945c63c3b31323d7b2

Hypothesis: at 1024 entries a Merkle inclusion proof for one entry costs exactly 11 hash evaluations (1 leaf hash plus 10 siblings), versus a mean of about 514 for a linear hash-chain check of one entry to the head; Merkle edit localisation by subtree descent costs a mean of at most 25 evaluations, below the checkpointed chain mean of 33.0426 from results/1712-verify-ops.json; full verification of an unedited Merkle tree costs 2047 evaluations, about twice the chain's 1024.

Metric: /merkle/by_chain_length/1024/single_entry_hashes in results/1715-merkle-ops.json. Expected: exactly 11; chain single-entry mean between 500 and 525.

Falsifier: single_entry_hashes at length 1024 differs from 11, or Merkle localise mean at 1024 exceeds 33.0426, or full Merkle verification differs from 2047.

Method: model-free count of hash evaluations, own xorshift64* PRNG, seed 7, 20000 trials; lengths 64, 256, 1024 and 4096 (perfect binary trees). Localisation cost model (one authentication evaluation per level plus one leaf rehash, cached current node hashes) is a design choice of this simulation, so the counts test the harness, not any real log format.

Outcome (appended after the run): single_entry_hashes at length 1024 is 11 (holds); chain single-entry mean is 510.6842 (within 500 to 525); Merkle localise mean is 11.0, below the checkpointed chain mean of 33.0426; full Merkle verification costs 2047 against 1024 for the chain. Falsifier did not fire.

## 2026-12-04T16:06:23Z hybrid-ops proposal:65c2ed1b48e5982a6feb26675352267b00c4e843b717ae496217a88179f88d63

Hypothesis: at chain length 1024 and batch size 32, verifying one randomly chosen entry in a hash chain of Merkle batch roots costs a mean of 19 to 24 hash evaluations (5 Merkle path hashes plus an early-exit walk over about 32 batch links, mean about 16.5), far below the pure-chain mean of about 510 and above the pure-Merkle 10 hashes.

Metric: /hybrid/by_batch_size/32/single_entry_mean in results/1718-hybrid-ops.json. Expected: between 19 and 24.

Falsifier: measured mean at batch size 32 below 19 or above 24 hash evaluations over 20000 trials with seed 7.

Method: model-free count of hash evaluations, own xorshift64* PRNG, seed 7. Cost model is a design choice of this simulation; it tests the harness, not any real log format. This reruns the section reverted at iter 1717; this section is written before the run.

Outcome (appended after the run): single-entry mean at batch size 32 is 22.42085 (within 19 to 24, holds). Localise mean at batch size 32 is 22.57915; at batch size 8 the single-entry mean is 68.47205 and at 128 it is 12.49715. Full verification costs 2048 at every batch size. Falsifier did not fire.

## 2026-12-04T16:52:10Z grace-sim proposal:b8b00ff14faf10a1c7609a3d5d624e28810275f507850538e3ef5cf84376f08c

Hypothesis: with honest anchoring delays lognormal (median 60 s, sigma 1.5) and an adversary who backdates by an offset uniform on 0 to 3600 s, a grace window set at the honest 99th percentile (about 1970 s) rejects about 1% of honest records but still accepts between 0.50 and 0.60 of backdated records.

Metric: /grace_sweep/backdate_accept_rate_at_p99_window in results/1726-grace-sim.json. Expected: between 0.50 and 0.60 (about 0.55).

Falsifier: a backdate acceptance rate at the honest p99 window below 0.50 or above 0.60 over 20000 trials, seed 7.

Method: model-free simulation, own xorshift64* PRNG. The adversary anchors with the same honest delay distribution, so the apparent delay is delay plus offset; this is a design choice of the simulation and tests the harness, not any real anchoring service. The window is the empirical p99 of the honest sample. This section is written before the run.

Outcome (appended after the run): backdate acceptance at the honest p99 window is 0.46655 (outside 0.50 to 0.60, refuted). The empirical p99 window is 1852.0423655352124 s, below the analytic 1970 s, and honest rejection there is 0.01. At the fixed 1970 s window acceptance is 0.49835 with honest rejection 0.00875. Falsifier fired.

## 2026-12-04T18:07:09Z quorum-sim proposal:2df0bceedcd7a808ee01923af0955dd4eae8671f602a7642a3fc8783f7662504

Hypothesis: with n=5 witnesses each independently unavailable with probability 0.05, an all-of-5 policy blocks 0.2262 of releases (1-0.95^5) while a 3-of-5 policy blocks under 0.002, and forging a quorum needs 5 colluders under all-of-5 against 3 under 3-of-5.

Metric: /quorum_sweep/blocked_rate_all_of_n in results/1740-quorum-sim.json. Expected: between 0.215 and 0.237 over 20000 trials at seed 7.

Falsifier: blocked_rate_all_of_n outside 0.215 to 0.237, or the 3-of-5 blocked rate at or above 0.002.

Method: model-free simulation, own xorshift64* PRNG, seed 7. Outages are independent per witness and per release; this is a design choice that tests the harness, not any real witness service. A release is blocked when fewer than k witnesses are available; forging needs k colluding witnesses. This section is written before the run.

Outcome (appended after the run): all-of-5 blocked rate is 0.22625 (within 0.215 to 0.237, holds). The 3-of-5 blocked rate is 0.0013 (below 0.002, holds). Colluders needed to forge are 5 under all-of-5 and 3 under 3-of-5. Falsifier did not fire.

## 2026-12-04T18:54:04Z rebuild-sim proposal:a435bf98e5208b084d7edeb5915700f8e598f419e279143c7aa1fa88000f0645

Hypothesis: with 0.5 of honest rebuilds carrying a nondeterministic embedded timestamp field, a strict byte-equality verifier falsely rejects about 0.5 of honest rebuilds (between 0.48 and 0.52 over 20000 trials) while a verifier that normalises the timestamp field falsely rejects 0.0; the normalised verifier misses every tamper confined to the timestamp field (undetected share 1.0) but catches every tamper elsewhere.

Metric: /false_reject_rate/strict in results/1751-rebuild-sim.json. Expected: between 0.48 and 0.52.

Falsifier: a strict false-reject rate outside 0.48 to 0.52, or a normalised-verifier false-reject rate above 0.0, or a normalised verifier detecting any tamper confined to the normalised field.

Method: model-free simulation, own xorshift64* PRNG, seed 7. Artifacts are abstract (body bytes plus a timestamp field); this is a design choice that tests the harness, not any real archive format. This section is written before the run, and reruns the section reverted at iter 1748.

Outcome (appended after the run): strict false-reject rate is 0.5042 (within 0.48 to 0.52, holds). Normalised false-reject rate is 0.0. A tamper confined to the timestamp field is detected at 0.0 by the normalised verifier (undetected share 1.0) and at 1.0 by the strict verifier; a body tamper is detected at 1.0 by both. Falsifier did not fire.

## 2026-12-04T19:26:24Z identity-sim proposal:ec71f6287a9e52e2ff3dbddf64c56b757128e3119616ff71dded1fb227f30d51

Hypothesis: with 0.6 of legitimate builds signed through a reusable workflow and 0.3 of impostor bundles carrying a fork or tag ref that matches a wildcard ref pattern, a caller-pinned policy falsely rejects about 0.6 of legitimate builds (0.57 to 0.63 over 20000 trials) and the wildcard policy falsely accepts about 0.3 of impostors (0.28 to 0.32) with false reject 0.0, while a called-workflow-pinned policy has false reject 0.0 and false accept 0.0.

Metric: /false_accept_rate/wildcard in results/1758-identity-sim.json. Expected: between 0.28 and 0.32.

Falsifier: wildcard false-accept rate outside 0.28 to 0.32, or caller-pinned false-reject outside 0.57 to 0.63, or any false accept under the called-workflow-pinned policy.

Method: model-free simulation, own xorshift64* PRNG, seed 7. Identities are abstract words (signer workflow, ref kind); this is a design choice that tests the harness, not any real Sigstore or GitHub certificate format. This section is written before the run.

Outcome (appended after the run): wildcard false-accept rate is 0.29275 (within 0.28 to 0.32, holds). Caller-pinned false-reject rate is 0.59385 (within 0.57 to 0.63, holds); wildcard false-reject rate is 0.0. The called-workflow-pinned policy has false-reject 0.0 and false-accept 0.0, and caller-pinned false-accept is 0.0. Falsifier did not fire. Note: in the simulation a build with no reusable workflow is its own called workflow; the first draft of the code omitted this and was corrected before the reported run.
