//! Model-free simulation counting hash evaluations to verify one entry, the
//! full history, and to localise one edited entry, in a Merkle tree versus the
//! hash chain of `verifyops`, by chain length.
//!
//! Cost model (a design choice of this simulation, not a real log format):
//! a perfect binary tree over power-of-two lengths; a leaf hash and an
//! internal-node hash are one evaluation each. A single-entry chain check
//! rehashes from the entry to the head. Merkle localisation descends from the
//! root; each level costs one evaluation authenticating the stored child pair
//! against the parent, and the final leaf is rehashed (current node hashes are
//! assumed cached, so comparisons are free).

use crate::verifyops::{build, fold, verify_linear, Chain};
use crate::Xorshift64;

pub const LENGTHS: [usize; 4] = [64, 256, 1024, 4096];

pub struct Tree {
    /// levels[0] = leaf hashes, last level = [root].
    pub levels: Vec<Vec<u64>>,
}

fn pair(l: u64, r: u64, evals: &mut u64) -> u64 {
    let mut b = [0u8; 16];
    b[..8].copy_from_slice(&l.to_le_bytes());
    b[8..].copy_from_slice(&r.to_le_bytes());
    fold(0x4D45_524B, &b, evals)
}

pub fn build_tree(payloads: &[Vec<u8>], evals: &mut u64) -> Tree {
    let mut cur: Vec<u64> = payloads.iter().map(|p| fold(0x4C45_4146, p, evals)).collect();
    let mut levels = vec![cur.clone()];
    while cur.len() > 1 {
        cur = cur.chunks(2).map(|c| pair(c[0], c[1], evals)).collect();
        levels.push(cur.clone());
    }
    Tree { levels }
}

/// Inclusion proof check for leaf `i`: leaf hash plus one evaluation per sibling.
pub fn verify_single(t: &Tree, payload: &[u8], i: usize) -> (u64, bool) {
    let mut evals = 0u64;
    let mut h = fold(0x4C45_4146, payload, &mut evals);
    let mut idx = i;
    for lvl in &t.levels[..t.levels.len() - 1] {
        let sib = lvl[idx ^ 1];
        h = if idx % 2 == 0 { pair(h, sib, &mut evals) } else { pair(sib, h, &mut evals) };
        idx /= 2;
    }
    (evals, h == *t.levels.last().unwrap().first().unwrap())
}

/// Full verification: rehash every leaf and every internal node.
pub fn verify_full(t: &Tree, payloads: &[Vec<u8>]) -> (u64, bool) {
    let mut evals = 0u64;
    let r = build_tree(payloads, &mut evals);
    (evals, r.levels.last() == t.levels.last())
}

/// Subtree-descent localisation of one edited leaf.
pub fn localise(t: &Tree, edited: &[Vec<u8>]) -> (u64, Option<usize>) {
    let mut sink = 0u64;
    let cur = build_tree(edited, &mut sink);
    let mut evals = 0u64;
    let top = t.levels.len() - 1;
    if cur.levels[top][0] == t.levels[top][0] {
        return (0, None);
    }
    let mut idx = 0usize;
    for lvl in (0..top).rev() {
        let (l, r) = (t.levels[lvl][2 * idx], t.levels[lvl][2 * idx + 1]);
        let parent = pair(l, r, &mut evals);
        debug_assert_eq!(parent, t.levels[lvl + 1][idx]);
        idx = if cur.levels[lvl][2 * idx] != l { 2 * idx } else { 2 * idx + 1 };
    }
    evals += 1; // rehash the suspect leaf
    (evals, Some(idx))
}

/// Single-entry chain check: rehash from entry `i` to the head.
pub fn chain_single(c: &Chain, i: usize) -> (u64, bool) {
    let mut evals = 0u64;
    let mut prev = if i == 0 { 0 } else { c.links[i - 1] };
    for j in i..c.payloads.len() {
        prev = fold(prev, &c.payloads[j], &mut evals);
    }
    (evals, prev == *c.links.last().unwrap())
}

#[derive(Debug, Clone)]
pub struct LengthResult {
    pub n: usize,
    pub single_entry_hashes: u64,
    pub full_verify_hashes: u64,
    pub localise_mean: f64,
    pub localise_correct_share: f64,
    pub chain_single_mean: f64,
    pub chain_full: u64,
}

pub fn simulate(trials: usize, rng: &mut Xorshift64) -> Vec<LengthResult> {
    LENGTHS
        .iter()
        .map(|&n| {
            let c = build(n, rng);
            let mut sink = 0u64;
            let t = build_tree(&c.payloads, &mut sink);
            let chain_full = verify_linear(&c, None).0;
            let full = verify_full(&t, &c.payloads).0;
            let mut edited = c.payloads.clone();
            let (mut loc, mut ch, mut ok, mut single) = (0u64, 0u64, 0usize, 0u64);
            for _ in 0..trials {
                let pos = ((rng.next_f64() * n as f64) as usize).min(n - 1);
                let (s, good) = verify_single(&t, &c.payloads[pos], pos);
                assert!(good);
                single = s; // identical for every position at a power-of-two length
                ch += chain_single(&c, pos).0;
                edited[pos][0] ^= 1;
                let (e, at) = localise(&t, &edited);
                edited[pos][0] ^= 1;
                loc += e;
                if at == Some(pos) {
                    ok += 1;
                }
            }
            LengthResult {
                n,
                single_entry_hashes: single,
                full_verify_hashes: full,
                localise_mean: loc as f64 / trials as f64,
                localise_correct_share: ok as f64 / trials as f64,
                chain_single_mean: ch as f64 / trials as f64,
                chain_full,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_entry_is_leaf_plus_depth() {
        let c = build(1024, &mut Xorshift64::new(1));
        let mut s = 0;
        let t = build_tree(&c.payloads, &mut s);
        assert_eq!(s, 2047);
        assert_eq!(verify_single(&t, &c.payloads[5], 5), (11, true));
        assert_eq!(verify_full(&t, &c.payloads), (2047, true));
    }

    #[test]
    fn localise_finds_edit() {
        let c = build(64, &mut Xorshift64::new(2));
        let mut s = 0;
        let t = build_tree(&c.payloads, &mut s);
        let mut e = c.payloads.clone();
        e[37][0] ^= 1;
        assert_eq!(localise(&t, &e), (7, Some(37)));
        assert_eq!(localise(&t, &c.payloads), (0, None));
    }

    #[test]
    fn chain_single_costs_tail_length() {
        let c = build(100, &mut Xorshift64::new(3));
        assert_eq!(chain_single(&c, 40), (60, true));
    }

    #[test]
    fn simulate_is_deterministic() {
        let a = simulate(20, &mut Xorshift64::new(7));
        let b = simulate(20, &mut Xorshift64::new(7));
        assert_eq!(a[2].chain_single_mean, b[2].chain_single_mean);
        assert_eq!(a[2].single_entry_hashes, 11);
        assert_eq!(a[2].localise_correct_share, 1.0);
    }
}
