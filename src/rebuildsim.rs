//! Model-free simulation of rebuild verification: strict byte equality against
//! a field-normalised comparison.
//!
//! An artifact is abstract: a body word and an embedded timestamp word. A
//! stated share of honest rebuilds carry a different timestamp from the
//! reference (a nondeterministic field). The strict verifier compares both
//! words; the normalised verifier compares the body only. Tampers are either
//! confined to the timestamp word or made in the body. The artifact model is a
//! design choice of this simulation, not any real archive format.

use crate::Xorshift64;

pub const NONDETERMINISTIC_SHARE: f64 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Artifact {
    pub body: u64,
    pub timestamp: u64,
}

fn word(rng: &mut Xorshift64) -> u64 {
    (rng.next_f64() * (1u64 << 53) as f64) as u64
}

pub fn strict_accepts(reference: Artifact, candidate: Artifact) -> bool {
    reference == candidate
}

pub fn normalised_accepts(reference: Artifact, candidate: Artifact) -> bool {
    reference.body == candidate.body
}

#[derive(Debug, Clone, PartialEq)]
pub struct RebuildResult {
    pub strict_false_reject: f64,
    pub normalised_false_reject: f64,
    pub strict_tamper_ts_detected: f64,
    pub normalised_tamper_ts_detected: f64,
    pub strict_tamper_body_detected: f64,
    pub normalised_tamper_body_detected: f64,
}

pub fn simulate(trials: usize, rng: &mut Xorshift64) -> RebuildResult {
    let mut sfr = 0usize;
    let mut nfr = 0usize;
    let mut sts = 0usize;
    let mut nts = 0usize;
    let mut sb = 0usize;
    let mut nb = 0usize;
    for _ in 0..trials {
        let r = Artifact { body: word(rng), timestamp: word(rng) };
        let honest = if rng.next_f64() < NONDETERMINISTIC_SHARE {
            Artifact { body: r.body, timestamp: r.timestamp ^ (word(rng) | 1) }
        } else {
            r
        };
        if !strict_accepts(r, honest) { sfr += 1; }
        if !normalised_accepts(r, honest) { nfr += 1; }
        let t_ts = Artifact { body: r.body, timestamp: r.timestamp ^ (word(rng) | 1) };
        if !strict_accepts(r, t_ts) { sts += 1; }
        if !normalised_accepts(r, t_ts) { nts += 1; }
        let t_b = Artifact { body: r.body ^ (word(rng) | 1), timestamp: r.timestamp };
        if !strict_accepts(r, t_b) { sb += 1; }
        if !normalised_accepts(r, t_b) { nb += 1; }
    }
    let n = trials as f64;
    RebuildResult {
        strict_false_reject: sfr as f64 / n,
        normalised_false_reject: nfr as f64 / n,
        strict_tamper_ts_detected: sts as f64 / n,
        normalised_tamper_ts_detected: nts as f64 / n,
        strict_tamper_body_detected: sb as f64 / n,
        normalised_tamper_body_detected: nb as f64 / n,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalised_ignores_timestamp_only() {
        let r = Artifact { body: 1, timestamp: 2 };
        assert!(!strict_accepts(r, Artifact { body: 1, timestamp: 3 }));
        assert!(normalised_accepts(r, Artifact { body: 1, timestamp: 3 }));
        assert!(!normalised_accepts(r, Artifact { body: 9, timestamp: 2 }));
    }

    #[test]
    fn simulation_shape_and_determinism() {
        let a = simulate(2000, &mut Xorshift64::new(7));
        let b = simulate(2000, &mut Xorshift64::new(7));
        assert_eq!(a, b);
        assert!((a.strict_false_reject - 0.5).abs() < 0.05);
        assert_eq!(a.normalised_false_reject, 0.0);
        assert_eq!(a.normalised_tamper_ts_detected, 0.0);
        assert_eq!(a.normalised_tamper_body_detected, 1.0);
        assert_eq!(a.strict_tamper_ts_detected, 1.0);
    }
}
