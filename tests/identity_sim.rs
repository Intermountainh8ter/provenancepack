use provenancepack::identitysim::{simulate, called_pinned, caller_pinned, Bundle, Expected};
use provenancepack::Xorshift64;

#[test]
fn deterministic_for_seed() {
    let a = simulate(2000, &mut Xorshift64::new(7));
    let b = simulate(2000, &mut Xorshift64::new(7));
    assert_eq!(a, b);
}

#[test]
fn policy_shapes() {
    let r = simulate(20000, &mut Xorshift64::new(7));
    assert!((r.false_reject[0] - 0.6).abs() < 0.03);
    assert_eq!(r.false_reject[1], 0.0);
    assert_eq!(r.false_accept[0], 0.0);
    assert_eq!(r.false_accept[1], 0.0);
    assert_eq!(r.false_reject[2], 0.0);
    assert!((r.false_accept[2] - 0.3).abs() < 0.02);
}

#[test]
fn pinned_policies_compare_signer() {
    let e = Expected { caller: 1, called: 2 };
    let b = Bundle { signer: 2, ref_matches_pattern: true };
    assert!(!caller_pinned(e, b));
    assert!(called_pinned(e, b));
}
