//! Model-free simulation of tail-truncation detection for a hash chain with
//! an external anchor every `interval` entries.

use crate::Xorshift64;

fn mix(prev: u64, idx: u64, payload: u64) -> u64 {
    let mut z = prev ^ idx.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ payload.rotate_left(17);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Hash chain of `len` entries; `chain[i]` is the head after entry `i + 1`.
pub fn build_chain(len: usize, rng: &mut Xorshift64) -> Vec<u64> {
    let mut prev = 0u64;
    (1..=len)
        .map(|i| {
            let payload = (rng.next_f64() * (1u64 << 53) as f64) as u64;
            prev = mix(prev, i as u64, payload);
            prev
        })
        .collect()
}

/// Anchors `(entry count, head hash)` published every `interval` entries
/// among the first `upto` entries.
pub fn anchors(chain: &[u64], interval: usize, upto: usize) -> Vec<(usize, u64)> {
    (1..=upto / interval)
        .map(|j| (j * interval, chain[j * interval - 1]))
        .collect()
}

/// A truncated chain verifies when every anchor is still matched by it.
pub fn verifies(kept: &[u64], anchors: &[(usize, u64)]) -> bool {
    anchors.iter().all(|&(n, h)| kept.get(n - 1) == Some(&h))
}

/// Largest number of tail entries removable from the first `k` entries
/// without any anchor noticing.
pub fn undetected_suffix(chain: &[u64], interval: usize, k: usize) -> usize {
    let a = anchors(chain, interval, k);
    let mut m = 0;
    while m < k && verifies(&chain[..k - m - 1], &a) {
        m += 1;
    }
    m
}

/// Mean undetectable suffix when the cut happens at a uniformly random
/// chain length in `1..=chain_len`.
pub fn mean_undetected_suffix(
    chain_len: usize,
    interval: usize,
    trials: usize,
    rng: &mut Xorshift64,
) -> f64 {
    let mut total = 0usize;
    for _ in 0..trials {
        let chain = build_chain(chain_len, rng);
        let k = 1 + ((rng.next_f64() * chain_len as f64) as usize).min(chain_len - 1);
        total += undetected_suffix(&chain, interval, k);
    }
    total as f64 / trials as f64
}

/// Share of tail cuts of `cut_len` records left undetected when the chain is
/// cut at a uniformly random length in `cut_len + 1..=chain_len`. `interval`
/// of `None` means no external anchor (chain verification only).
pub fn undetected_share(
    chain_len: usize,
    cut_len: usize,
    interval: Option<usize>,
    trials: usize,
    rng: &mut Xorshift64,
) -> f64 {
    let span = chain_len - cut_len;
    let mut undetected = 0usize;
    for _ in 0..trials {
        let chain = build_chain(chain_len, rng);
        let len = cut_len + 1 + ((rng.next_f64() * span as f64) as usize).min(span - 1);
        let a = interval.map_or_else(Vec::new, |n| anchors(&chain, n, len));
        if verifies(&chain[..len - cut_len], &a) {
            undetected += 1;
        }
    }
    undetected as f64 / trials as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn share_no_anchor_is_one_per_record_is_zero() {
        let mut r = Xorshift64::new(7);
        assert_eq!(undetected_share(200, 10, None, 100, &mut r), 1.0);
        assert_eq!(undetected_share(200, 10, Some(1), 100, &mut r), 0.0);
    }

    #[test]
    fn share_periodic_is_seeded_and_near_expected() {
        let a = undetected_share(500, 10, Some(100), 2000, &mut Xorshift64::new(7));
        let b = undetected_share(500, 10, Some(100), 2000, &mut Xorshift64::new(7));
        assert_eq!(a, b);
        assert!((0.85..0.95).contains(&a));
        assert_eq!(
            undetected_share(500, 100, Some(100), 200, &mut Xorshift64::new(7)),
            0.0
        );
    }

    #[test]
    fn share_rises_with_interval_and_is_zero_at_cut_len() {
        let at = |iv| undetected_share(500, 10, Some(iv), 1500, &mut Xorshift64::new(7));
        assert_eq!(at(10), 0.0);
        assert!(at(25) <= at(50) && at(50) <= at(200));
        assert!((0.7..0.9).contains(&at(50)));
    }

    #[test]
    fn suffix_equals_entries_after_last_anchor() {
        let chain = build_chain(300, &mut Xorshift64::new(3));
        assert_eq!(undetected_suffix(&chain, 100, 250), 50);
        assert_eq!(undetected_suffix(&chain, 100, 200), 0);
        assert_eq!(undetected_suffix(&chain, 100, 99), 99);
    }

    #[test]
    fn tampered_chain_fails_verification() {
        let mut chain = build_chain(200, &mut Xorshift64::new(3));
        let a = anchors(&chain, 50, 200);
        assert!(verifies(&chain, &a));
        chain[10] ^= 1;
        assert!(verifies(&chain[..40], &a[..0]));
        chain[49] ^= 1;
        assert!(!verifies(&chain, &a));
    }

    #[test]
    fn mean_is_seeded_and_near_half_interval() {
        let a = mean_undetected_suffix(200, 20, 300, &mut Xorshift64::new(7));
        let b = mean_undetected_suffix(200, 20, 300, &mut Xorshift64::new(7));
        assert_eq!(a, b);
        assert!((5.0..14.0).contains(&a));
    }
}
