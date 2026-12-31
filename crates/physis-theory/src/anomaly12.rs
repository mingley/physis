//! Exact ten-dimensional gravitational anomaly polynomials.
//!
//! The twelve-form anomalies of chiral fields are products
//! of power series in the skew eigenvalues `x_i` of the curvature two-form
//! (Alvarez-Gaumé and Witten 1984):
//!
//! - spin 1/2: `Â = ∏ (x_i/2)/sinh(x_i/2)`
//! - gravitino: `Â (Σ 2cosh x_i − 1)`
//! - self-dual tensor: `−L/8` with `L = ∏ x_i/tanh x_i`
//!
//! A twelve-form invariant has three coefficients, so three
//! independent choices of `x_i` decide whether a combination vanishes. All
//! arithmetic is `Ratio`.

use physis_numeric::Ratio;

/// Coefficients of `1, x², x⁴, x⁶` (a twelve-form is sixth order in `x`).
type Series = [Ratio; 4];

fn zero() -> Series {
    [Ratio::int(0); 4]
}

fn mul(a: &Series, b: &Series) -> Series {
    let mut out = zero();
    for i in 0..4 {
        for j in 0..4 - i {
            out[i + j] = out[i + j] + a[i] * b[j];
        }
    }
    out
}

/// Reciprocal of a series with constant term 1.
fn recip(a: &Series) -> Series {
    let mut out = zero();
    out[0] = Ratio::int(1);
    for n in 1..4 {
        for k in 1..=n {
            out[n] = out[n] - a[k] * out[n - k];
        }
    }
    out
}

fn factorial(n: i128) -> i128 {
    (1..=n).product()
}

/// `cosh x`.
fn cosh() -> Series {
    core::array::from_fn(|k| Ratio::new(1, factorial(2 * k as i128)))
}

/// `sinh(s x)/(s x)` with `s² = scale`.
fn sinhc(scale: Ratio) -> Series {
    core::array::from_fn(|k| scale.pow(k as u32) * Ratio::new(1, factorial(2 * k as i128 + 1)))
}

/// Twelve-form anomaly of each chiral field, with `k` unit eigenvalues and
/// `5 − k` zero ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TwelveForms {
    spin_half: Ratio,
    gravitino: Ratio,
    tensor: Ratio,
}

fn twelve_forms(k: usize) -> TwelveForms {
    let a_hat = recip(&sinhc(Ratio::new(1, 4)));
    let l_genus = mul(&cosh(), &recip(&sinhc(Ratio::int(1))));
    let mut a = zero();
    a[0] = Ratio::int(1);
    let mut l = a;
    for _ in 0..k {
        a = mul(&a, &a_hat);
        l = mul(&l, &l_genus);
    }
    let mut vector = cosh().map(|c| Ratio::int(2 * k as i128) * c);
    vector[0] = vector[0] + Ratio::int(2 * (5 - k as i128) - 1);
    TwelveForms {
        spin_half: a[3],
        gravitino: mul(&a, &vector)[3],
        tensor: -(l[3] / Ratio::int(8)),
    }
}

/// Net chiral content in ten dimensions, in Weyl units (a Majorana–Weyl field
/// counts one half; `tensors` counts self-dual minus anti-self-dual).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ChiralContent {
    pub(crate) gravitini: Ratio,
    pub(crate) spin_half: Ratio,
    pub(crate) tensors: Ratio,
}

impl ChiralContent {
    /// Type IIB: two same-chirality Majorana–Weyl gravitini, two dilatini of
    /// the opposite chirality, one self-dual four-form.
    pub(crate) fn type_iib() -> Self {
        Self {
            gravitini: Ratio::int(1),
            spin_half: Ratio::int(-1),
            tensors: Ratio::int(1),
        }
    }

    /// Type IIA: every chiral field comes with its mirror.
    pub(crate) fn type_iia() -> Self {
        let mirror = |n: i128| Ratio::int(n) - Ratio::int(n);
        Self {
            gravitini: mirror(1),
            spin_half: mirror(1),
            tensors: mirror(0),
        }
    }

    /// The gravitational anomaly at the three probe curvatures. All zero
    /// exactly when the twelve-form vanishes identically.
    pub(crate) fn anomaly(self) -> [Ratio; 3] {
        [1, 2, 3].map(|k| {
            let f = twelve_forms(k);
            self.gravitini * f.gravitino + self.spin_half * f.spin_half + self.tensors * f.tensor
        })
    }
}

/// Coefficient of the irreducible `tr R⁶`, up to a common factor.
///
/// With `k` unit eigenvalues the anomaly is `a k³ + b k² + c k`, where `c`
/// multiplies `Σ x_i⁶`. The third-order combination below isolates it.
fn irreducible(f: impl Fn(&TwelveForms) -> Ratio) -> Ratio {
    let v = [1, 2, 3].map(|k| f(&twelve_forms(k)));
    Ratio::int(3) * v[0] - Ratio::new(3, 2) * v[1] + v[2] / Ratio::int(3)
}

/// Number of gaugini that cancels the irreducible `tr R⁶` anomaly of one
/// `N = 1` ten-dimensional gravitino and its dilatino. Green–Schwarz cannot
/// remove that term, so this fixes the dimension of the gauge group.
pub(crate) fn green_schwarz_gauge_dimension() -> Ratio {
    let half = irreducible(|f| f.spin_half);
    let gravitino = irreducible(|f| f.gravitino);
    (half - gravitino) / half
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iib_gravitational_anomaly_cancels_and_needs_every_field() {
        let iib = ChiralContent::type_iib();
        assert!(iib.anomaly().iter().all(|r| r.is_zero()), "{iib:?}");
        for broken in [
            ChiralContent {
                tensors: Ratio::int(0),
                ..iib
            },
            ChiralContent {
                spin_half: Ratio::int(1),
                ..iib
            },
            ChiralContent {
                gravitini: Ratio::int(2),
                ..iib
            },
        ] {
            assert!(broken.anomaly().iter().any(|r| !r.is_zero()), "{broken:?}");
        }
    }

    #[test]
    fn green_schwarz_dimension_is_derived() {
        assert_eq!(green_schwarz_gauge_dimension(), Ratio::int(496));
    }
}
