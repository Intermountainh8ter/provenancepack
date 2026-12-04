//! Model-free simulation of a grace window: the tolerated delay between an
//! artifact's creation and its timestamp anchoring.
//!
//! Honest anchoring delays are lognormal (median 60 s, sigma 1.5). An
//! adversary backdates by an offset uniform on 0 to 3600 s and anchors with
//! the same honest delay distribution, so the apparent delay is the anchoring
//! delay plus the offset. A record is accepted when its apparent delay is at
//! most the window. The delay model is a design choice of this simulation.

use crate::Xorshift64;

pub const MEDIAN_S: f64 = 60.0;
pub const SIGMA: f64 = 1.5;
pub const MAX_BACKDATE_S: f64 = 3600.0;
pub const WINDOWS_S: [f64; 6] = [60.0, 300.0, 600.0, 1200.0, 1970.0, 3600.0];

#[derive(Debug, Clone, PartialEq)]
pub struct WindowResult {
    pub window_s: f64,
    pub honest_reject_rate: f64,
    pub backdate_accept_rate: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GraceResult {
    pub p99_window_s: f64,
    pub at_p99: WindowResult,
    pub sweep: Vec<WindowResult>,
}

fn normal(rng: &mut Xorshift64) -> f64 {
    let u1 = rng.next_f64().max(1e-300);
    let u2 = rng.next_f64();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

pub fn honest_delay(rng: &mut Xorshift64) -> f64 {
    MEDIAN_S * (SIGMA * normal(rng)).exp()
}

fn rates(window: f64, honest: &[f64], adv: &[f64]) -> WindowResult {
    let rej = honest.iter().filter(|&&d| d > window).count() as f64 / honest.len() as f64;
    let acc = adv.iter().filter(|&&d| d <= window).count() as f64 / adv.len() as f64;
    WindowResult { window_s: window, honest_reject_rate: rej, backdate_accept_rate: acc }
}

pub fn simulate(trials: usize, rng: &mut Xorshift64) -> GraceResult {
    let mut honest: Vec<f64> = (0..trials).map(|_| honest_delay(rng)).collect();
    let adv: Vec<f64> = (0..trials)
        .map(|_| honest_delay(rng) + rng.next_f64() * MAX_BACKDATE_S)
        .collect();
    let mut sorted = honest.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let idx = ((0.99 * trials as f64).ceil() as usize).clamp(1, trials) - 1;
    let p99 = sorted[idx];
    honest.shrink_to_fit();
    let at_p99 = rates(p99, &honest, &adv);
    let sweep = WINDOWS_S.iter().map(|&w| rates(w, &honest, &adv)).collect();
    GraceResult { p99_window_s: p99, at_p99, sweep }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_for_seed() {
        let a = simulate(2000, &mut Xorshift64::new(7));
        let b = simulate(2000, &mut Xorshift64::new(7));
        assert_eq!(a, b);
    }

    #[test]
    fn p99_window_rejects_about_one_percent_of_honest() {
        let r = simulate(20000, &mut Xorshift64::new(7));
        assert!((r.at_p99.honest_reject_rate - 0.01).abs() < 0.002);
    }

    #[test]
    fn accept_rate_is_monotone_in_window() {
        let r = simulate(5000, &mut Xorshift64::new(3));
        for w in r.sweep.windows(2) {
            assert!(w[1].backdate_accept_rate >= w[0].backdate_accept_rate);
            assert!(w[1].honest_reject_rate <= w[0].honest_reject_rate);
        }
    }
}
