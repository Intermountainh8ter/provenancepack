use provenancepack::manifestinputs::{simulate, strict_accepts, FIELDS};
use provenancepack::Xorshift64;

#[test]
fn full_omission_accepts_nothing_strict() {
    let s = simulate(1000, 1.0, &mut Xorshift64::new(7));
    assert_eq!(s.complete, 0.0);
    assert_eq!(s.strict_accept, 0.0);
    assert_eq!(s.accept_all, 1.0);
    assert_eq!(s.reject_all, 0.0);
}

#[test]
fn share_falls_with_rate() {
    let lo = simulate(5000, 0.05, &mut Xorshift64::new(7)).complete;
    let hi = simulate(5000, 0.3, &mut Xorshift64::new(7)).complete;
    assert!(lo > hi);
    assert!(!strict_accepts(&[false; FIELDS]));
}
