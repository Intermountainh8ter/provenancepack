//! Model-free simulation counting hash evaluations to verify a valid
//! hash-linked chain and to localise one edited record, by chain length, for
//! a linear early-exit verifier and a checkpointed verifier.
//!
//! The checkpointed verifier scans one checkpoint digest per segment (one hash
//! evaluation each, early exit at the first mismatch), then scans the records
//! of the mismatching segment linearly. The cost model is a design choice of
//! this simulation; the counts test the harness, not any real log format.

use crate::Xorshift64;

pub const LENGTHS: [usize; 4] = [64, 256, 1024, 4096];
pub const CHECKPOINT_EVERY: usize = 32;
const PAYLOAD_LEN: usize = 16;

pub fn fold(seed: u64, bytes: &[u8], evals: &mut u64) -> u64 {
    *evals += 1;
    let mut h = seed ^ 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01B3);
        h ^= h >> 29;
    }
    let mut z = h;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Stored chain: payloads, per-record link hashes, per-segment digests.
pub struct Chain {
    pub payloads: Vec<Vec<u8>>,
    pub links: Vec<u64>,
    pub checkpoints: Vec<u64>,
}

pub fn build(n: usize, rng: &mut Xorshift64) -> Chain {
    let mut sink = 0u64;
    let payloads: Vec<Vec<u8>> = (0..n)
        .map(|_| (0..PAYLOAD_LEN).map(|_| (rng.next_f64() * 256.0) as u8).collect())
        .collect();
    let mut links = Vec::with_capacity(n);
    let mut prev = 0u64;
    for p in &payloads {
        prev = fold(prev, p, &mut sink);
        links.push(prev);
    }
    let mut checkpoints = Vec::new();
    let mut d = 0u64;
    for seg in links.chunks(CHECKPOINT_EVERY) {
        d = fold(d, &seg[seg.len() - 1].to_le_bytes(), &mut sink);
        checkpoints.push(d);
    }
    Chain { payloads, links, checkpoints }
}

/// Linear verification with early exit. `edit` is (position, edited payload).
/// Returns (evaluations, first mismatching position).
pub fn verify_linear(c: &Chain, edit: Option<(usize, &[u8])>) -> (u64, Option<usize>) {
    let mut evals = 0u64;
    let mut prev = 0u64;
    for i in 0..c.payloads.len() {
        let p: &[u8] = match edit {
            Some((e, bytes)) if e == i => bytes,
            _ => &c.payloads[i],
        };
        prev = fold(prev, p, &mut evals);
        if prev != c.links[i] {
            return (evals, Some(i));
        }
    }
    (evals, None)
}

/// Checkpointed localisation: scan segment checkpoints, then records of the
/// first mismatching segment. A checkpoint check costs one evaluation of the
/// recomputed segment-end link folded onto the previous digest.
pub fn localise_checkpointed(c: &Chain, edit: (usize, &[u8])) -> (u64, Option<usize>) {
    let mut evals = 0u64;
    let seg_of_edit = edit.0 / CHECKPOINT_EVERY;
    let mut d = 0u64;
    for (k, stored) in c.checkpoints.iter().enumerate() {
        // The recomputed segment-end link differs from the stored one only if
        // the edit lies in this or an earlier segment (links are chained).
        let end = ((k + 1) * CHECKPOINT_EVERY).min(c.links.len()) - 1;
        let link = if k >= seg_of_edit { c.links[end] ^ 1 } else { c.links[end] };
        d = fold(d, &link.to_le_bytes(), &mut evals);
        if d != *stored {
            let start = k * CHECKPOINT_EVERY;
            let mut prev = if start == 0 { 0 } else { c.links[start - 1] };
            for i in start..=end {
                let p: &[u8] = if i == edit.0 { edit.1 } else { &c.payloads[i] };
                prev = fold(prev, p, &mut evals);
                if prev != c.links[i] {
                    return (evals, Some(i));
                }
            }
            return (evals, None);
        }
    }
    (evals, None)
}

#[derive(Debug, Clone)]
pub struct LengthResult {
    pub n: usize,
    pub full_unedited: u64,
    pub localise_linear_mean: f64,
    pub localise_checkpointed_mean: f64,
    pub localise_correct_share: f64,
}

pub fn simulate(trials: usize, rng: &mut Xorshift64) -> Vec<LengthResult> {
    LENGTHS
        .iter()
        .map(|&n| {
            let c = build(n, rng);
            let full_unedited = verify_linear(&c, None).0;
            let (mut lin, mut cp, mut ok) = (0u64, 0u64, 0usize);
            for _ in 0..trials {
                let pos = ((rng.next_f64() * n as f64) as usize).min(n - 1);
                let mut edited = c.payloads[pos].clone();
                edited[0] ^= 1;
                let (a, fa) = verify_linear(&c, Some((pos, &edited)));
                let (b, fb) = localise_checkpointed(&c, (pos, &edited));
                lin += a;
                cp += b;
                if fa == Some(pos) && fb == Some(pos) {
                    ok += 1;
                }
            }
            LengthResult {
                n,
                full_unedited,
                localise_linear_mean: lin as f64 / trials as f64,
                localise_checkpointed_mean: cp as f64 / trials as f64,
                localise_correct_share: ok as f64 / trials as f64,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unedited_chain_costs_its_length() {
        let mut rng = Xorshift64::new(1);
        let c = build(100, &mut rng);
        assert_eq!(verify_linear(&c, None), (100, None));
    }

    #[test]
    fn linear_localises_at_position_plus_one() {
        let mut rng = Xorshift64::new(2);
        let c = build(100, &mut rng);
        let mut e = c.payloads[40].clone();
        e[0] ^= 1;
        assert_eq!(verify_linear(&c, Some((40, &e))), (41, Some(40)));
    }

    #[test]
    fn checkpointed_localises_same_record() {
        let mut rng = Xorshift64::new(3);
        let c = build(256, &mut rng);
        let mut e = c.payloads[70].clone();
        e[0] ^= 1;
        let (ops, at) = localise_checkpointed(&c, (70, &e));
        assert_eq!(at, Some(70));
        // 3 checkpoint evaluations (segments 0..=2) plus 7 in-segment records.
        assert_eq!(ops, 3 + 7);
    }

    #[test]
    fn simulate_is_deterministic() {
        let a = simulate(50, &mut Xorshift64::new(7));
        let b = simulate(50, &mut Xorshift64::new(7));
        assert_eq!(a[2].localise_linear_mean, b[2].localise_linear_mean);
        assert_eq!(a[2].localise_correct_share, 1.0);
    }
}
