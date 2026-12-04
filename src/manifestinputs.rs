//! Model-free simulation of pack manifests that record four rebuild inputs
//! (source hash, tool version, quant parameters, seed), each independently
//! omitted at a given rate, and the share a strict verifier would accept.

use crate::Xorshift64;

pub const FIELDS: usize = 4;

pub struct Shares {
    pub complete: f64,
    pub strict_accept: f64,
    pub accept_all: f64,
    pub reject_all: f64,
}

/// A strict re-derivation verifier accepts only manifests with every field.
pub fn strict_accepts(present: &[bool; FIELDS]) -> bool {
    present.iter().all(|&p| p)
}

pub fn simulate(trials: usize, missing_rate: f64, rng: &mut Xorshift64) -> Shares {
    let (mut complete, mut strict) = (0usize, 0usize);
    for _ in 0..trials {
        let mut present = [true; FIELDS];
        for p in present.iter_mut() {
            *p = rng.next_f64() >= missing_rate;
        }
        if present.iter().all(|&p| p) {
            complete += 1;
        }
        if strict_accepts(&present) {
            strict += 1;
        }
    }
    let f = |c: usize| c as f64 / trials as f64;
    Shares {
        complete: f(complete),
        strict_accept: f(strict),
        accept_all: 1.0,
        reject_all: 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strict_needs_every_field() {
        assert!(strict_accepts(&[true; FIELDS]));
        assert!(!strict_accepts(&[true, true, false, true]));
    }

    #[test]
    fn rate_zero_is_all_complete_and_seeded() {
        let a = simulate(500, 0.0, &mut Xorshift64::new(7));
        assert_eq!(a.complete, 1.0);
        let b = simulate(500, 0.1, &mut Xorshift64::new(7));
        let c = simulate(500, 0.1, &mut Xorshift64::new(7));
        assert_eq!(b.complete, c.complete);
        assert_eq!(b.complete, b.strict_accept);
    }

    #[test]
    fn complete_share_near_binomial() {
        let s = simulate(20000, 0.1, &mut Xorshift64::new(7));
        assert!((s.complete - 0.6561).abs() < 0.02);
    }
}
