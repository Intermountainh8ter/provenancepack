use provenancepack::quorumsim::{simulate, N_WITNESSES};
use provenancepack::Xorshift64;

#[test]
fn deterministic_for_seed() {
    let a = simulate(2000, &mut Xorshift64::new(7));
    let b = simulate(2000, &mut Xorshift64::new(7));
    assert_eq!(a, b);
}

#[test]
fn blocked_rate_rises_with_k_and_collusion_equals_k() {
    let r = simulate(20000, &mut Xorshift64::new(7));
    assert_eq!(r.len(), N_WITNESSES);
    for w in r.windows(2) {
        assert!(w[1].blocked_rate >= w[0].blocked_rate);
    }
    for x in &r {
        assert_eq!(x.colluders_to_forge, x.k);
    }
}

#[test]
fn all_of_n_matches_analytic_rate() {
    let r = simulate(20000, &mut Xorshift64::new(7));
    assert!((r[N_WITNESSES - 1].blocked_rate - 0.2262).abs() < 0.015);
}
