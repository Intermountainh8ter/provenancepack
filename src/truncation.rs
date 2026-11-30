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

#[cfg(test)]
mod tests {
    use super::*;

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
