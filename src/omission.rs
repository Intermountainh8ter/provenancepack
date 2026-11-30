//! Model-free simulation of record omission before append: which checks
//! notice a session in which records were dropped.

use crate::truncation::{anchors, build_chain, verifies};
use crate::Xorshift64;

/// Per-session detection fractions at one omission rate.
#[derive(Debug, Clone, PartialEq)]
pub struct Detection {
    pub chain_only: f64,
    pub chain_anchor: f64,
    pub count_witness: f64,
    pub count_witness_swap: f64,
    pub baseline: f64,
}

/// Run `trials` sessions of `session_len` expected records; each record is
/// independently omitted before append with probability `rate`. The chain is
/// built over the records actually appended. In the swap variant every
/// omitted record is replaced by a fabricated one, keeping the count.
pub fn simulate(
    session_len: usize,
    anchor_interval: usize,
    rate: f64,
    trials: usize,
    rng: &mut Xorshift64,
) -> Detection {
    let (mut c_only, mut c_anchor, mut c_count, mut c_swap) = (0usize, 0usize, 0usize, 0usize);
    for _ in 0..trials {
        let omitted = (0..session_len).filter(|_| rng.next_f64() < rate).count();
        let appended = session_len - omitted;
        let chain = build_chain(appended, rng);
        let a = anchors(&chain, anchor_interval, chain.len());
        if omitted > 0 {
            if !verifies(&chain, &[]) {
                c_only += 1;
            }
            if !verifies(&chain, &a) {
                c_anchor += 1;
            }
            if appended != session_len {
                c_count += 1;
            }
            if appended + omitted != session_len {
                c_swap += 1;
            }
        }
    }
    let f = |c: usize| c as f64 / trials as f64;
    Detection {
        chain_only: f(c_only),
        chain_anchor: f(c_anchor),
        count_witness: f(c_count),
        count_witness_swap: f(c_swap),
        baseline: 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chain_checks_never_detect_omission() {
        let d = simulate(40, 8, 0.05, 500, &mut Xorshift64::new(1));
        assert_eq!(d.chain_only, 0.0);
        assert_eq!(d.chain_anchor, 0.0);
        assert_eq!(d.baseline, 0.0);
        assert_eq!(d.count_witness_swap, 0.0);
    }

    #[test]
    fn count_witness_matches_binomial() {
        let d = simulate(40, 8, 0.02, 4000, &mut Xorshift64::new(7));
        let exact = 1.0 - 0.98f64.powi(40);
        assert!((d.count_witness - exact).abs() < 0.04);
    }

    #[test]
    fn zero_rate_detects_nothing_and_is_seeded() {
        let z = simulate(40, 8, 0.0, 100, &mut Xorshift64::new(2));
        assert_eq!(z.count_witness, 0.0);
        let a = simulate(40, 8, 0.1, 200, &mut Xorshift64::new(5));
        let b = simulate(40, 8, 0.1, 200, &mut Xorshift64::new(5));
        assert_eq!(a, b);
    }
}
