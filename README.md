# provenancepack

**Fine-tuning data provenance via membership-inference.** Three
state-of-the-art signals (loss-ratio to paraphrase, min-k% token
log-probability, zlib-ratio) with proper controls against a known-out
document bank, pre-registered thresholds, and a `likely_in` verdict.

![status: initial scaffold](https://img.shields.io/badge/status-initial%20scaffold-lightgrey)
![language: Rust](https://img.shields.io/badge/language-Rust-blue)
![license: MIT](https://img.shields.io/badge/license-MIT-blue)

## Why

Membership-inference papers exist in plenty; a usable auditor tool with
pre-registered thresholds and false-positive controls does not.
Lawsuits over training data (NYT v OpenAI, etc.) rely on hand-crafted
evidence; a reusable, documented tool would be cited.

## What is in this scaffold

- `loss_ratio_signal(original_loss, paraphrase_loss)`
- `min_k_signal(token_log_probs, k_frac)` with the Carlini-style
  low-probability tail.
- `zlib_ratio_signal(zlib_entropy_bits, nll_sum_nats)`
- `likely_in(signal, threshold)` single-condition shortcut.
- `empirical_p(target, bank)` upper-tail p-value against a known-out
  bank: `(1 + #{bank >= target}) / (1 + N)`.
- `MIN_BANK_SIZE = 100` constant (pre-reg §4).
- `SignalReport` + `score_signal(signal, bank, threshold, p_cutoff)`:
  §3's two-part flagging rule (signal >= threshold AND p < cutoff),
  returning `LikelyIn` / `NotIn` / `BankTooSmall` (bank below 100).
- `SummaryReport` + `summarize_three(...)`: §5's agreement count
  across the three signals, refusing to average them into a composite.
- CLI: one subcommand per signal (back-compat), plus `score-signal`
  and `summary`. Exit codes on `summary`: 0 none / 1 one / 2 two or
  three / 3 any bank too small.

- `bank-sim`: model-free seeded simulation of the false-accusation rate of
  a known-answer canary bank against a never-trained responder (iter 745,
  `results/745-canary-bank-fpr.json`). With chance hit rate 0.05 and a flag
  at 20% of canaries hit, the rate is 0.08685 at bank size 10 and 0.0 at
  bank size 100; an always-answer responder is accused at 1.0 at every
  size. The pre-registered claim of a rate above 0.10 at size 10 is
  refuted (0.08685); the claim of below 0.01 at size 100 holds.

- `truncation-sim`: model-free seeded simulation of tail truncation on a
  hash chain with an external anchor every N entries (iter 1270,
  `results/1270-truncation-sim.json`). With a 1000-entry chain and a cut at a
  uniformly random length, the mean undetectable suffix is 49.76555 entries
  at N=100, 4.5416 at N=10 and 100.1618 at N=200. The pre-registered range of
  45 to 55 at N=100 holds.

- `chain-tamper`: model-free seeded simulation of one-byte tampers across a
  three-stage record chain (corpus root, weight hash, deployment record)
  under manifest-only, weight-file and full-chain verifiers (iter 1566,
  `results/1566-chain-tamper.json`). All three detect 1.0 of tampers over
  20000 trials, because each stage hash is chained on the previous one. The
  pre-registered range of 0.30 to 0.36 for manifest-only is refuted (1.0).

- `omission-sim`: model-free seeded simulation of records dropped before
  append (iter 1275, `results/1275-omission-witness.json`). With sessions of
  40 records and an anchor every 8 entries, chain verification alone and
  chain plus anchor detect 0.0 of sessions at every omission rate tested,
  because the chain is built over what was actually appended. A per-session
  record-count witness detects 0.55485 of sessions at rate 0.02 (0.18255 at
  0.005, 0.8688 at 0.05); a paired omit-and-fabricate swap leaves it at 0.0.
  The pre-registered range of 0.52 to 0.59 holds.

- `lossy-witness-sim`: model-free seeded simulation of a record-count witness
  that itself misses records (iter 1277, `results/1277-lossy-witness.json`).
  With sessions of 40 records and omission rate 0.02, a witness missing each
  record at 0.01 detects 0.4482 of sessions, against 0.55985 for a lossless
  witness, and raises a false alarm on 0.3282391531236022 of sessions with no omissions
  (at rate 0.01). The pre-registered range of 0.41 to 0.49 holds.

- `rebuild-sim`: model-free seeded simulation of strict byte equality against
  a field-normalised comparison of rebuilds, where half of honest rebuilds
  carry a different embedded timestamp (iter 1751,
  `results/1751-rebuild-sim.json`). The strict verifier falsely rejects 0.5042
  of honest rebuilds and the normalised one 0.0. The normalised verifier
  detects 0.0 of tampers confined to the timestamp field (strict: 1.0) and 1.0
  of body tampers. The pre-registered range of 0.48 to 0.52 holds.

- `identity-sim`: model-free seeded simulation of signer-identity policies
  (iter 1758, `results/1758-identity-sim.json`). With 0.6 of legitimate builds
  signed through a reusable workflow and 0.3 of impostors carrying a ref that
  matches a wildcard pattern, a caller-pinned policy falsely rejects 0.59385
  of legitimate builds, the wildcard policy falsely accepts 0.29275 of
  impostors, and a called-workflow-pinned policy has 0.0 false reject and 0.0
  false accept. The pre-registered range of 0.28 to 0.32 holds.

- `grace-sim`: model-free seeded simulation of a grace window, the tolerated
  delay between creation and timestamp anchoring (iter 1726,
  `results/1726-grace-sim.json`). With lognormal honest delays (median 60 s,
  sigma 1.5) and backdating uniform on 0 to 3600 s, a window at the empirical
  honest p99 (1852.0423655352124 s) rejects 0.01 of honest records and accepts
  0.46655 of backdated ones. The pre-registered range of 0.50 to 0.60 is
  refuted (0.46655).

- `quorum-sim`: model-free seeded simulation of a k-of-n witness policy under
  independent per-witness outage (iter 1740, `results/1740-quorum-sim.json`).
  With 5 witnesses each unavailable with probability 0.05 over 20000 trials,
  an all-of-5 policy blocks 0.22625 of releases and a 3-of-5 policy blocks
  0.0013; forging a quorum needs 5 colluders under all-of-5 and 3 under
  3-of-5. The pre-registered range of 0.215 to 0.237 holds.

- `verify-ops`: model-free seeded count of hash evaluations to verify a valid
  hash-linked chain and to localise one edited record (iter 1712,
  `results/1712-verify-ops.json`). At chain length 1024 over 20000 trials a
  linear early-exit verifier localises the edit in a mean of 514.3158
  evaluations and a full verification of an unedited chain costs 1024; a
  checkpointed verifier (checkpoint every 32 records) needs 33.0426. The
  pre-registered range of 500 to 525 holds; the secondary prediction of about
  48 for the checkpointed verifier is refuted under this cost model.

- `chain-edit`: model-free seeded simulation of swap-in, drop and adjacent
  reorder edits on a five-stage hash-linked chain (iter 1708,
  `results/1708-chain-edit.json`). Over 20000 trials the chain-link verifier
  detects 0.931 of edits (1.0 for swap-in and reorder, 0.7924187725631769 for
  drop, where a dropped final record leaves a valid prefix) and a per-record
  self-check detects 0.0. The pre-registered range of 0.92 to 0.945 holds.

- `truncation-share-sim`: model-free seeded simulation of the share of
  fixed-size tail cuts left undetected (iter 1455,
  `results/1455-truncation-share.json`). With a 1000-entry chain and a cut of
  10 records at a random length, the undetected share is 1.0 with no anchor,
  0.9051 with an anchor every 100 entries and 0.0 with a per-record anchor.
  The periodic share is 0.5273 at a cut of 50 records and 0.0 at 100. The
  pre-registered range of 0.87 to 0.93 holds.

- `truncation-interval-sim`: model-free seeded simulation of the undetected
  share of a 10-record tail cut as the anchor interval varies (iter 1462,
  `results/1462-truncation-interval.json`). On a 1000-entry chain the share is
  0.0 at interval 10, 0.60265 at 25, 0.7993 at 50, 0.9064 at 100, 0.95935 at
  200 and 0.98925 at 500. The pre-registered range of 0.77 to 0.83 at
  interval 50 holds.

Not in this commit (openly tracked):

- `provenancepack probe --model <endpoint> --document <path>` end-to-end
  driver that computes the three signals from a document.
- Known-out document bank (public text known to be excluded from the
  model's training window).

## License

MIT. See `LICENSE`.
- `manifest-inputs-sim`: model-free seeded simulation of the share of pack
  manifests complete on four recorded-input fields (source hash, tool
  version, quant parameters, seed) and accepted by a strict re-derivation
  verifier (iter 1689, `results/1689-manifest-inputs.json`). With each field
  omitted independently at rate 0.10 over 20000 manifests, the complete share
  is 0.65365 and the strict verifier accepts the same share; it is 0.8155 at
  rate 0.05, 0.4103 at 0.20 and 0.2418 at 0.30. The pre-registered range of
  0.64 to 0.67 holds.


- `merkle-ops`: model-free seeded count of hash evaluations for a Merkle tree
  versus the hash chain (iter 1715, `results/1715-merkle-ops.json`). At chain
  length 1024 over 20000 trials a Merkle inclusion proof for one entry costs 11
  hash evaluations, against a mean of 510.6842 for a linear chain check of one
  entry to the head; Merkle edit localisation costs a mean of 11.0 and full
  Merkle verification costs 2047, against 1024 for the chain. The
  pre-registered value of 11 holds.

- `hybrid-ops`: model-free seeded count of hash evaluations in a hash chain of
  Merkle batch roots (iter 1718, `results/1718-hybrid-ops.json`). At chain
  length 1024 over 20000 trials with batch size 32, verifying one entry costs
  a mean of 22.42085 hash evaluations and localising one edit 22.57915; batch
  size 8 gives 68.47205 and batch size 128 gives 12.49715 for a single entry.
  The pre-registered range of 19 to 24 holds.
