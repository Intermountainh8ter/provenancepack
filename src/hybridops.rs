//! Model-free simulation counting hash evaluations in a hash chain of Merkle
//! batch roots: entries are grouped in batches of `b`, each batch has a Merkle
//! tree, and the batch roots are linked in a hash chain.
//!
//! Cost model (a design choice of this simulation, not a real log format):
//! a leaf hash, an internal-node hash and a chain link are one evaluation
//! each. Single-entry verification checks the leaf's Merkle path to its batch
//! root, then rehashes the chain links from that batch to the head. Edit
//! localisation walks the chain from the start until the link of the edited
//! batch (one evaluation per link; stored roots are cached so comparisons are
//! free), then descends the batch tree as in `merkleops::localise`.

use crate::merkleops::{build_tree, localise, verify_single, Tree};
use crate::verifyops::{build, fold};
use crate::Xorshift64;

pub const LENGTH: usize = 1024;
pub const BATCH_SIZES: [usize; 3] = [8, 32, 128];

pub struct Hybrid {
    pub trees: Vec<Tree>,
    pub links: Vec<u64>,
    pub build_evals: u64,
}

fn link(prev: u64, root: u64, evals: &mut u64) -> u64 {
    fold(prev, &root.to_le_bytes(), evals)
}

pub fn build_hybrid(payloads: &[Vec<u8>], b: usize) -> Hybrid {
    let mut evals = 0u64;
    let mut trees = Vec::new();
    let mut links = Vec::new();
    let mut prev = 0u64;
    for chunk in payloads.chunks(b) {
        let t = build_tree(chunk, &mut evals);
        prev = link(prev, t.levels.last().unwrap()[0], &mut evals);
        links.push(prev);
        trees.push(t);
    }
    Hybrid { trees, links, build_evals: evals }
}

/// Check entry `i`: Merkle path in its batch, then links from that batch to the head.
pub fn verify_single_entry(h: &Hybrid, payloads: &[Vec<u8>], i: usize, b: usize) -> (u64, bool) {
    let j = i / b;
    let (mut evals, ok) = verify_single(&h.trees[j], &payloads[i], i % b);
    let mut prev = if j == 0 { 0 } else { h.links[j - 1] };
    for k in j..h.trees.len() {
        prev = link(prev, h.trees[k].levels.last().unwrap()[0], &mut evals);
    }
    (evals, ok && prev == *h.links.last().unwrap())
}

/// Locate one edited entry: chain walk to its batch, then subtree descent.
pub fn localise_edit(h: &Hybrid, edited: &[Vec<u8>], pos: usize, b: usize) -> (u64, Option<usize>) {
    let j = pos / b;
    let mut evals = 0u64;
    let mut prev = 0u64;
    for k in 0..=j {
        prev = link(prev, h.trees[k].levels.last().unwrap()[0], &mut evals);
    }
    debug_assert_eq!(prev, h.links[j]);
    let (e, at) = localise(&h.trees[j], &edited[j * b..((j + 1) * b).min(edited.len())]);
    (evals + e, at.map(|x| j * b + x))
}

#[derive(Debug, Clone)]
pub struct BatchResult {
    pub b: usize,
    pub single_entry_mean: f64,
    pub full_verify_hashes: u64,
    pub localise_mean: f64,
    pub localise_correct_share: f64,
}

pub fn simulate(trials: usize, rng: &mut Xorshift64) -> Vec<BatchResult> {
    let c = build(LENGTH, rng);
    BATCH_SIZES
        .iter()
        .map(|&b| {
            let h = build_hybrid(&c.payloads, b);
            let mut edited = c.payloads.clone();
            let (mut single, mut loc, mut ok) = (0u64, 0u64, 0usize);
            for _ in 0..trials {
                let pos = ((rng.next_f64() * LENGTH as f64) as usize).min(LENGTH - 1);
                let (s, good) = verify_single_entry(&h, &c.payloads, pos, b);
                assert!(good);
                single += s;
                edited[pos][0] ^= 1;
                let (e, at) = localise_edit(&h, &edited, pos, b);
                edited[pos][0] ^= 1;
                loc += e;
                if at == Some(pos) {
                    ok += 1;
                }
            }
            BatchResult {
                b,
                single_entry_mean: single as f64 / trials as f64,
                full_verify_hashes: h.build_evals,
                localise_mean: loc as f64 / trials as f64,
                localise_correct_share: ok as f64 / trials as f64,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_entry_cost_is_path_plus_tail() {
        let c = build(64, &mut Xorshift64::new(1));
        let h = build_hybrid(&c.payloads, 8);
        // batch 0: leaf + 3 path + 8 links
        assert_eq!(verify_single_entry(&h, &c.payloads, 3, 8), (12, true));
        // last batch: leaf + 3 path + 1 link
        assert_eq!(verify_single_entry(&h, &c.payloads, 63, 8), (5, true));
    }

    #[test]
    fn full_cost_counts_trees_and_links() {
        let c = build(64, &mut Xorshift64::new(2));
        assert_eq!(build_hybrid(&c.payloads, 8).build_evals, 8 * 15 + 8);
    }

    #[test]
    fn localise_finds_edit() {
        let c = build(64, &mut Xorshift64::new(3));
        let h = build_hybrid(&c.payloads, 8);
        let mut e = c.payloads.clone();
        e[21][0] ^= 1;
        // 3 links (batches 0..=2) + 3 descent + 1 leaf
        assert_eq!(localise_edit(&h, &e, 21, 8), (7, Some(21)));
    }

    #[test]
    fn simulate_is_deterministic() {
        let a = simulate(20, &mut Xorshift64::new(7));
        let b = simulate(20, &mut Xorshift64::new(7));
        assert_eq!(a[1].single_entry_mean, b[1].single_entry_mean);
        assert_eq!(a[1].localise_correct_share, 1.0);
    }
}
