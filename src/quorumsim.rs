//! Model-free simulation of a k-of-n witness quorum under independent
//! per-witness outage. A release is blocked when fewer than k witnesses are
//! available; forging a quorum needs k colluding witnesses. Independence of
//! outages is a design choice of this simulation.

use crate::Xorshift64;

pub const N_WITNESSES: usize = 5;
pub const P_OUTAGE: f64 = 0.05;

#[derive(Debug, Clone, PartialEq)]
pub struct KResult {
    pub k: usize,
    pub blocked_rate: f64,
    pub colluders_to_forge: usize,
}

pub fn simulate(trials: usize, rng: &mut Xorshift64) -> Vec<KResult> {
    let mut blocked = [0usize; N_WITNESSES + 1];
    for _ in 0..trials {
        let avail = (0..N_WITNESSES).filter(|_| rng.next_f64() >= P_OUTAGE).count();
        for k in 1..=N_WITNESSES {
            if avail < k {
                blocked[k] += 1;
            }
        }
    }
    (1..=N_WITNESSES)
        .map(|k| KResult {
            k,
            blocked_rate: blocked[k] as f64 / trials as f64,
            colluders_to_forge: k,
        })
        .collect()
}
