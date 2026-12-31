//! One generation of Standard Model fermions, built from SU(5) weights.
//!
//! The `5` splits into a colour triplet and a weak doublet. Hypercharge is the
//! traceless generator that commutes with both, so `3a + 2b = 0`; `b = 1/2`
//! fixes the scale. The `10` is the antisymmetric square of the `5`. Nothing
//! here reads the Standard Model table: [`crate::gut`] compares with it.
//!
//! Dimensions do not distinguish `3` from `3̄`. The hypercharges do that work
//! in the comparison.

use physis_numeric::Ratio;

use crate::standard_model::WeylField;

/// Hypercharges `(triplet, doublet)` of the `5`.
#[derive(Clone, Copy, Debug)]
struct Fundamental {
    a: Ratio,
    b: Ratio,
}

impl Fundamental {
    fn traceless() -> Self {
        let b = Ratio::new(1, 2);
        Self {
            a: -(Ratio::int(2) * b / Ratio::int(3)),
            b,
        }
    }

    fn five_bar(self) -> [WeylField; 2] {
        [
            WeylField::new("5bar triplet", 3, 1, -self.a),
            WeylField::new("5bar doublet", 1, 2, -self.b),
        ]
    }

    fn ten(self) -> [WeylField; 3] {
        // Λ²(3 ⊕ 2) = Λ²3 ⊕ (3 ⊗ 2) ⊕ Λ²2.
        [
            WeylField::new("10 antitriplet", 3, 1, self.a + self.a),
            WeylField::new("10 mixed", 3, 2, self.a + self.b),
            WeylField::new("10 singlet", 1, 1, self.b + self.b),
        ]
    }

    fn generation(self, with_ten: bool) -> Vec<WeylField> {
        let mut out = self.five_bar().to_vec();
        if with_ten {
            out.extend(self.ten());
        }
        out
    }
}

/// `5̄ ⊕ 10`, or the `5̄` alone.
pub(crate) fn generation(with_ten: bool) -> Vec<WeylField> {
    Fundamental::traceless().generation(with_ten)
}

/// Fields of `target` that `have` does not supply, matched by colour
/// dimension, weak dimension and hypercharge, plus the number left over.
pub(crate) fn unmatched(have: &[WeylField], target: &[WeylField]) -> (Vec<&'static str>, usize) {
    let mut pool = have.to_vec();
    let mut missing = Vec::new();
    for t in target {
        match pool.iter().position(|f| f.same_charges(t)) {
            Some(i) => {
                pool.swap_remove(i);
            }
            None => missing.push(t.name),
        }
    }
    (missing, pool.len())
}

/// Electric charges `T₃ + Y` of every component, sorted and deduplicated.
pub(crate) fn electric_charges(fields: &[WeylField]) -> Vec<Ratio> {
    let half = Ratio::new(1, 2);
    let mut out: Vec<Ratio> = fields
        .iter()
        .flat_map(|f| match f.weak {
            2 => vec![f.y - half, f.y + half],
            _ => vec![f.y],
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard_model::SM_WEYL_FIELDS;

    #[test]
    fn five_bar_plus_ten_is_one_generation() {
        assert_eq!(unmatched(&generation(true), SM_WEYL_FIELDS), (vec![], 0));
        let (missing, extra) = unmatched(&generation(false), SM_WEYL_FIELDS);
        assert_eq!(missing, ["Q_L", "u_R^c", "e_R^c"]);
        assert_eq!(extra, 0);
        let thirds: Vec<Ratio> = (-3..=3).map(|n| Ratio::new(n, 3)).collect();
        assert_eq!(electric_charges(&generation(true)), thirds);
    }

    #[test]
    fn a_generator_with_a_trace_misses_the_generation() {
        let wrong = Fundamental {
            a: Ratio::new(-1, 4),
            b: Ratio::new(1, 2),
        };
        let (missing, _) = unmatched(&wrong.generation(true), SM_WEYL_FIELDS);
        assert!(missing.len() >= 3, "{missing:?}");
        // And its quark charges leave the thirds.
        assert!(electric_charges(&wrong.generation(true))
            .iter()
            .any(|q| (*q * Ratio::int(3)).den != 1));
    }
}
