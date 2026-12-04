//! Model-free simulation of record-level edits (swap-in, drop, adjacent
//! reorder) on a five-stage hash-linked lifecycle chain, under a chain-link
//! verifier and a per-record self-check verifier.

use crate::Xorshift64;

pub const STAGES: usize = 5;
const PAYLOAD_LEN: usize = 32;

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

#[derive(Debug, Clone, PartialEq)]
pub struct Record {
    pub payload: Vec<u8>,
    /// Link to the previous record's link value (0 for the first record).
    pub prev: u64,
    /// Hash of the payload alone.
    pub self_hash: u64,
}

impl Record {
    pub fn link(&self) -> u64 {
        fold(self.prev, &self.payload)
    }
}

pub fn build(payloads: &[Vec<u8>]) -> Vec<Record> {
    let mut prev = 0u64;
    payloads
        .iter()
        .map(|p| {
            let r = Record { payload: p.clone(), prev, self_hash: fold(0, p) };
            prev = r.link();
            r
        })
        .collect()
}

/// Every record's payload matches its own hash.
pub fn self_check_detects(chain: &[Record]) -> bool {
    chain.iter().any(|r| fold(0, &r.payload) != r.self_hash)
}

/// Every record's prev link matches the link of the record before it.
pub fn chain_link_detects(chain: &[Record]) -> bool {
    let mut prev = 0u64;
    chain.iter().any(|r| {
        let bad = r.prev != prev;
        prev = r.link();
        bad
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Edit {
    SwapIn,
    Drop,
    Reorder,
}

pub struct Detected {
    pub chain_link: f64,
    pub self_check: f64,
    pub chain_link_by_edit: [f64; 3],
    pub trials_by_edit: [usize; 3],
}

fn rand_bytes(rng: &mut Xorshift64) -> Vec<u8> {
    (0..PAYLOAD_LEN).map(|_| (rng.next_f64() * 256.0) as u8).collect()
}

fn pick(rng: &mut Xorshift64, n: usize) -> usize {
    ((rng.next_f64() * n as f64) as usize).min(n - 1)
}

pub fn simulate(trials: usize, rng: &mut Xorshift64) -> Detected {
    let mut link_hits = [0usize; 3];
    let mut counts = [0usize; 3];
    let mut self_hits = 0usize;
    for _ in 0..trials {
        let payloads: Vec<Vec<u8>> = (0..STAGES).map(|_| rand_bytes(rng)).collect();
        let mut chain = build(&payloads);
        let kind = pick(rng, 3);
        match kind {
            0 => {
                let i = pick(rng, STAGES);
                // foreign record: self-consistent, but linked to a foreign history
                let payload = rand_bytes(rng);
                let prev = (rng.next_f64() * u64::MAX as f64) as u64;
                chain[i] = Record { self_hash: fold(0, &payload), payload, prev };
            }
            1 => {
                let i = pick(rng, STAGES);
                chain.remove(i);
            }
            _ => {
                let i = pick(rng, STAGES - 1);
                chain.swap(i, i + 1);
            }
        }
        counts[kind] += 1;
        if chain_link_detects(&chain) {
            link_hits[kind] += 1;
        }
        if self_check_detects(&chain) {
            self_hits += 1;
        }
    }
    let t = trials as f64;
    let by = |k: usize| if counts[k] == 0 { 0.0 } else { link_hits[k] as f64 / counts[k] as f64 };
    Detected {
        chain_link: link_hits.iter().sum::<usize>() as f64 / t,
        self_check: self_hits as f64 / t,
        chain_link_by_edit: [by(0), by(1), by(2)],
        trials_by_edit: counts,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Vec<Record> {
        build(&(0..STAGES).map(|i| vec![i as u8; 8]).collect::<Vec<_>>())
    }

    #[test]
    fn untouched_chain_passes_both() {
        let c = fixture();
        assert!(!chain_link_detects(&c));
        assert!(!self_check_detects(&c));
    }

    #[test]
    fn dropping_final_record_is_invisible_to_links() {
        let mut c = fixture();
        c.pop();
        assert!(!chain_link_detects(&c));
    }

    #[test]
    fn dropping_middle_record_is_caught_by_links_not_self_check() {
        let mut c = fixture();
        c.remove(2);
        assert!(chain_link_detects(&c));
        assert!(!self_check_detects(&c));
    }

    #[test]
    fn reorder_is_caught_by_links_only() {
        let mut c = fixture();
        c.swap(1, 2);
        assert!(chain_link_detects(&c));
        assert!(!self_check_detects(&c));
    }

    #[test]
    fn simulation_is_seeded_and_self_check_is_zero() {
        let a = simulate(900, &mut Xorshift64::new(7));
        let b = simulate(900, &mut Xorshift64::new(7));
        assert_eq!(a.chain_link, b.chain_link);
        assert_eq!(a.self_check, 0.0);
        assert!(a.chain_link < 1.0);
    }
}
