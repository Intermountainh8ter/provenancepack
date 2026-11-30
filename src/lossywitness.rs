//! Model-free simulation of a record-count witness that itself drops
//! records: detection of omissions and false alarms on clean sessions.

use crate::Xorshift64;

/// Fractions for one (witness loss, omission rate) cell.
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    /// Sessions with omissions that the witness flags, over all sessions.
    pub detection: f64,
    /// Flagged sessions among those with no omissions.
    pub false_alarm: f64,
    pub baseline: f64,
}

/// Each record is omitted before append with probability `rate` and missed
/// by the witness with probability `loss`. The witness flags a session when
/// its count differs from the appended count, i.e. missed != omitted.
pub fn simulate(
    session_len: usize,
    rate: f64,
    loss: f64,
    trials: usize,
    rng: &mut Xorshift64,
) -> Cell {
    let (mut detected, mut clean, mut false_alarms) = (0usize, 0usize, 0usize);
    for _ in 0..trials {
        let mut omitted = 0usize;
        let mut missed = 0usize;
        for _ in 0..session_len {
            if rng.next_f64() < rate {
                omitted += 1;
            }
            if rng.next_f64() < loss {
                missed += 1;
            }
        }
        let flagged = missed != omitted;
        if omitted > 0 {
            if flagged {
                detected += 1;
            }
        } else {
            clean += 1;
            if flagged {
                false_alarms += 1;
            }
        }
    }
    Cell {
        detection: detected as f64 / trials as f64,
        false_alarm: if clean == 0 {
            0.0
        } else {
            false_alarms as f64 / clean as f64
        },
        baseline: 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lossless_witness_has_no_false_alarms() {
        let c = simulate(40, 0.02, 0.0, 2000, &mut Xorshift64::new(1));
        assert_eq!(c.false_alarm, 0.0);
        assert_eq!(c.baseline, 0.0);
        assert!(c.detection > 0.45);
    }

    #[test]
    fn false_alarm_matches_binomial() {
        let c = simulate(40, 0.02, 0.01, 20000, &mut Xorshift64::new(7));
        let exact = 1.0 - 0.99f64.powi(40);
        assert!((c.false_alarm - exact).abs() < 0.04);
    }

    #[test]
    fn loss_lowers_detection_and_is_seeded() {
        let a = simulate(40, 0.02, 0.0, 4000, &mut Xorshift64::new(3));
        let b = simulate(40, 0.02, 0.02, 4000, &mut Xorshift64::new(3));
        assert!(b.detection < a.detection);
        let c = simulate(40, 0.02, 0.02, 4000, &mut Xorshift64::new(3));
        assert_eq!(b, c);
    }
}
