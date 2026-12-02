//! Model-free simulation of one-byte tampers across a three-stage record
//! chain (corpus root, weight hash, deployment record) under three verifier
//! configurations.

use crate::Xorshift64;

const STAGE_LEN: usize = 64;

fn fold(seed: u64, bytes: &[u8]) -> u64 {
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

/// Stage hashes: corpus root, weight hash chained on it, deployment record
/// chained on the weight hash.
pub fn stage_hashes(stages: &[Vec<u8>; 3]) -> [u64; 3] {
    let root = fold(0, &stages[0]);
    let weight = fold(root, &stages[1]);
    let deploy = fold(weight, &stages[2]);
    [root, weight, deploy]
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Verifier {
    ManifestOnly,
    WeightFile,
    FullChain,
}

impl Verifier {
    /// Stages whose artifact this verifier re-reads and re-hashes.
    fn reads(self, stage: usize) -> bool {
        match self {
            Verifier::ManifestOnly => stage == 2,
            Verifier::WeightFile => stage >= 1,
            Verifier::FullChain => true,
        }
    }
}

/// True when the verifier recomputes a hash that differs from the recorded one.
/// A verifier that reads stage `s` recomputes that stage's own hash only.
pub fn detects(v: Verifier, recorded: &[u64; 3], tampered: &[Vec<u8>; 3]) -> bool {
    let now = stage_hashes(tampered);
    (0..3).any(|s| v.reads(s) && now[s] != recorded[s])
}

pub struct Detected {
    pub manifest_only: f64,
    pub weight_file: f64,
    pub full_chain: f64,
}

pub fn simulate(trials: usize, rng: &mut Xorshift64) -> Detected {
    let mut n = [0usize; 3];
    for _ in 0..trials {
        let mut stages: [Vec<u8>; 3] = [vec![], vec![], vec![]];
        for s in stages.iter_mut() {
            *s = (0..STAGE_LEN)
                .map(|_| (rng.next_f64() * 256.0) as u8)
                .collect();
        }
        let recorded = stage_hashes(&stages);
        let stage = ((rng.next_f64() * 3.0) as usize).min(2);
        let pos = ((rng.next_f64() * STAGE_LEN as f64) as usize).min(STAGE_LEN - 1);
        let bit = 1u8 << (((rng.next_f64() * 8.0) as u8).min(7));
        stages[stage][pos] ^= bit;
        for (i, v) in [Verifier::ManifestOnly, Verifier::WeightFile, Verifier::FullChain]
            .into_iter()
            .enumerate()
        {
            if detects(v, &recorded, &stages) {
                n[i] += 1;
            }
        }
    }
    let f = |c: usize| c as f64 / trials as f64;
    Detected {
        manifest_only: f(n[0]),
        weight_file: f(n[1]),
        full_chain: f(n[2]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> [Vec<u8>; 3] {
        [vec![1; 8], vec![2; 8], vec![3; 8]]
    }

    #[test]
    fn untouched_chain_is_never_flagged() {
        let s = fixture();
        let rec = stage_hashes(&s);
        for v in [Verifier::ManifestOnly, Verifier::WeightFile, Verifier::FullChain] {
            assert!(!detects(v, &rec, &s));
        }
    }

    #[test]
    fn chaining_propagates_upstream_tamper_downstream() {
        let mut s = fixture();
        let rec = stage_hashes(&s);
        s[0][0] ^= 1;
        // chained hashes change, so even the manifest-resident stage differs
        assert!(detects(Verifier::ManifestOnly, &rec, &s));
    }

    #[test]
    fn simulation_is_seeded_and_full_chain_is_one() {
        let a = simulate(500, &mut Xorshift64::new(7));
        let b = simulate(500, &mut Xorshift64::new(7));
        assert_eq!(a.manifest_only, b.manifest_only);
        assert_eq!(a.full_chain, 1.0);
        assert!(a.manifest_only <= a.weight_file);
    }
}
