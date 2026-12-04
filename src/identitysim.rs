//! Model-free simulation of signer-identity policies for artifact verification.
//!
//! A legitimate build is signed either by the caller workflow itself or, for a
//! stated share, through a reusable workflow whose identity differs from the
//! caller. An impostor bundle carries a random signer workflow; a stated share
//! of impostors carry a fork or tag ref that matches a wildcard ref pattern.
//! Three policies are compared: caller-pinned (signer must equal the caller
//! workflow), called-workflow-pinned (signer must equal the called workflow)
//! and wildcard (any signer, ref must match the pattern). The identity model is
//! a design choice of this simulation, not a real certificate format.

use crate::Xorshift64;

pub const REUSABLE_SHARE: f64 = 0.6;
pub const WILDCARD_REF_SHARE: f64 = 0.3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bundle {
    pub signer: u64,
    pub ref_matches_pattern: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Expected {
    pub caller: u64,
    pub called: u64,
}

fn word(rng: &mut Xorshift64) -> u64 {
    (rng.next_f64() * (1u64 << 53) as f64) as u64
}

pub fn caller_pinned(e: Expected, b: Bundle) -> bool {
    b.signer == e.caller
}

pub fn called_pinned(e: Expected, b: Bundle) -> bool {
    b.signer == e.called
}

pub fn wildcard(_e: Expected, b: Bundle) -> bool {
    b.ref_matches_pattern
}

#[derive(Debug, Clone, PartialEq)]
pub struct IdentityResult {
    pub false_reject: [f64; 3],
    pub false_accept: [f64; 3],
}

/// Order: caller-pinned, called-workflow-pinned, wildcard.
pub fn simulate(trials: usize, rng: &mut Xorshift64) -> IdentityResult {
    let policies: [fn(Expected, Bundle) -> bool; 3] = [caller_pinned, called_pinned, wildcard];
    let mut fr = [0usize; 3];
    let mut fa = [0usize; 3];
    for _ in 0..trials {
        let caller = word(rng);
        let called = word(rng) | (1 << 54);
        // A build with no reusable workflow is its own called workflow.
        let reusable = rng.next_f64() < REUSABLE_SHARE;
        let signer = if reusable { called } else { caller };
        let e = Expected { caller, called: signer };
        let legit = Bundle { signer, ref_matches_pattern: true };
        let imp = Bundle {
            signer: word(rng) | (1 << 55),
            ref_matches_pattern: rng.next_f64() < WILDCARD_REF_SHARE,
        };
        for (i, p) in policies.iter().enumerate() {
            if !p(e, legit) { fr[i] += 1; }
            if p(e, imp) { fa[i] += 1; }
        }
    }
    let n = trials as f64;
    let mut out = IdentityResult { false_reject: [0.0; 3], false_accept: [0.0; 3] };
    for i in 0..3 {
        out.false_reject[i] = fr[i] as f64 / n;
        out.false_accept[i] = fa[i] as f64 / n;
    }
    out
}
