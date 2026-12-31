//! One-loop renormalization-group running of the gauge couplings.
//!
//! This turns "do the couplings unify?" from an asserted encoded fact into a
//! *computation*. At one loop each inverse coupling runs linearly in
//! `t = ln(μ/M_Z)`:
//!
//! ```text
//! α_i⁻¹(μ) = α_i⁻¹(M_Z) − (b_i / 2π) · t
//! ```
//!
//! with the standard one-loop coefficients `b_i` (GUT-normalized U(1)). Given
//! the measured couplings at `M_Z`, we fix the unification point from the two
//! electroweak lines (`α_1`, `α_2`), then *predict* `α_3(M_Z)` and compare it to
//! experiment. The minimal Standard Model misses by tens of percent; the MSSM
//! agrees to about a percent — the celebrated (approximate) unification.
//!
//! The same one-loop betas give the Georgi–Quinn–Weinberg prediction of
//! `sin²θ_W(M_Z)` from `α_em` and `α_s` alone (no measured mixing angle):
//! minimal SU(5) lands near 0.21 and misses; the MSSM lands on 0.231.
//! The GQW *centre* is an exact `Ratio`: `2π` cancels, so the prediction
//! is a rational function of recorded PDG decimals and the one-loop
//! betas. The empirical sibling encloses that function by the sourced
//! PDG 2022 one-sigma hulls of `α_em⁻¹(M_Z)` and `α_s(M_Z)` — not a 3%
//! remainder certificate. Complementary one-loop unification predicts
//! `α_3(M_Z)` from `α_em⁻¹` and `sin²θ_W`: `2π` cancels the same way,
//! so that centre is also a `Ratio`. The empirical sibling encloses it
//! by the sourced PDG 2024 mixing-angle hull and the PDG 2022
//! `α_em⁻¹` hull, versus the PDG `α_s` hull — not a 3% remainder
//! certificate, and not the GQW mixing-angle cell. The third vertex
//! predicts `α_em⁻¹(M_Z)` from `α_s` and `sin²θ_W`: `2π` cancels
//! the same way. That enclosure is compared to the tight PDG
//! `α_em⁻¹` hull — one-loop MSSM is still disjoint there, because
//! `α_em` is known much more precisely than `α_s`. `M_U` still uses
//! `ln`/`exp` and is approximate evidence.
//!
//! One loop is an approximation: two-loop terms and SUSY thresholds shift the
//! numbers at the percent level. The verdicts that consume this are therefore
//! tagged `Heuristic`, with the computed numbers as evidence.

use std::f64::consts::PI;

use physis_data::{pdg_2022_alpha_s_mz, pdg_2022_inv_alpha_em_mz, pdg_2024_sin2theta};
use physis_model::constants::{
    inverse_alpha_em_mz, strong_coupling_mz, weak_mixing_angle_sin2_mz, z_mass_gev,
};
use physis_numeric::{Interval, Ratio};

/// SM one-loop betas `(41/10, −19/6, −7)`, GUT-normalized U(1).
const SM_ONE_LOOP_B: [Ratio; 3] = [Ratio::new(41, 10), Ratio::new(-19, 6), Ratio::int(-7)];
/// MSSM one-loop betas `(33/5, 1, −3)`, GUT-normalized U(1).
const MSSM_ONE_LOOP_B: [Ratio; 3] = [Ratio::new(33, 5), Ratio::int(1), Ratio::int(-3)];

/// Recorded PDG `α_em⁻¹(M_Z) = 127.951` as a Ratio. This is the Gaussian
/// centre of the sourced PDG 2022 listing, not a certificate of the `f64`
/// bits.
fn inverse_alpha_em_mz_ratio() -> Ratio {
    pdg_2022_inv_alpha_em_mz()
        .gaussian_mu()
        .expect("PDG 2022 α_em^{-1} is a Gaussian")
}

/// Recorded PDG `α_s(M_Z) = 0.1179` as a Ratio.
fn strong_coupling_mz_ratio() -> Ratio {
    pdg_2022_alpha_s_mz()
        .gaussian_mu()
        .expect("PDG 2022 α_s is a Gaussian")
}

/// PDG 2024 all-data MS-bar fit at the Z mass as a Ratio.
fn weak_mixing_angle_sin2_mz_ratio() -> Ratio {
    pdg_2024_sin2theta()
        .gaussian_mu()
        .expect("PDG 2024 sin2theta is a Gaussian")
}

/// A running of the three SM gauge couplings from `M_Z` (one- and two-loop).
#[derive(Clone, Copy, Debug)]
pub struct GaugeRunning {
    /// One-loop beta coefficients `(b_1, b_2, b_3)`, GUT-normalized U(1).
    pub b: [f64; 3],
    /// Two-loop (gauge) beta matrix `b_ij`, GUT-normalized.
    pub b2: [[f64; 3]; 3],
    /// Inverse couplings at `M_Z`: `[α_1⁻¹, α_2⁻¹, α_3⁻¹]`.
    pub inv_alpha_mz: [f64; 3],
}

impl GaugeRunning {
    /// Inverse couplings at `M_Z` computed from the measured electroweak inputs.
    ///
    /// `α_2⁻¹ = sin²θ_W · α_em⁻¹`, `α_1⁻¹ = (3/5)·cos²θ_W · α_em⁻¹` (GUT
    /// normalization `α_1 = 5/3·α_Y`), and `α_3⁻¹ = 1/α_s`.
    fn measured_inv_alpha_mz() -> [f64; 3] {
        let inv_em = inverse_alpha_em_mz().value();
        let s2 = weak_mixing_angle_sin2_mz().value();
        let c2 = 1.0 - s2;
        let a1 = 0.6 * c2 * inv_em;
        let a2 = s2 * inv_em;
        let a3 = 1.0 / strong_coupling_mz().value();
        [a1, a2, a3]
    }

    /// The minimal Standard Model: one-loop `b = (41/10, −19/6, −7)` and the
    /// standard two-loop gauge matrix (GUT-normalized).
    pub fn standard_model() -> Self {
        Self {
            b: [
                SM_ONE_LOOP_B[0].to_f64(),
                SM_ONE_LOOP_B[1].to_f64(),
                SM_ONE_LOOP_B[2].to_f64(),
            ],
            b2: [
                [199.0 / 50.0, 27.0 / 10.0, 44.0 / 5.0],
                [9.0 / 10.0, 35.0 / 6.0, 12.0],
                [11.0 / 10.0, 9.0 / 2.0, -26.0],
            ],
            inv_alpha_mz: Self::measured_inv_alpha_mz(),
        }
    }

    /// The MSSM (supersymmetric SM): one-loop `b = (33/5, 1, −3)` and the
    /// standard two-loop gauge matrix (GUT-normalized).
    pub fn mssm() -> Self {
        Self {
            b: [
                MSSM_ONE_LOOP_B[0].to_f64(),
                MSSM_ONE_LOOP_B[1].to_f64(),
                MSSM_ONE_LOOP_B[2].to_f64(),
            ],
            b2: [
                [199.0 / 25.0, 27.0 / 5.0, 88.0 / 5.0],
                [9.0 / 5.0, 25.0, 24.0],
                [11.0 / 5.0, 9.0, 14.0],
            ],
            inv_alpha_mz: Self::measured_inv_alpha_mz(),
        }
    }

    /// `t = ln(μ/M_Z)` where the two electroweak lines (`α_1`, `α_2`) cross.
    pub fn unification_log(&self) -> f64 {
        2.0 * PI * (self.inv_alpha_mz[0] - self.inv_alpha_mz[1]) / (self.b[0] - self.b[1])
    }

    /// Inverse coupling of line `i` at running parameter `t`.
    fn inv_alpha_at(&self, i: usize, t: f64) -> f64 {
        self.inv_alpha_mz[i] - self.b[i] / (2.0 * PI) * t
    }

    /// The unified inverse coupling `α_GUT⁻¹`, from the `α_1`/`α_2` crossing.
    pub fn alpha_gut_inv(&self) -> f64 {
        self.inv_alpha_at(0, self.unification_log())
    }

    /// The unification scale `M_GUT` in GeV, `M_Z · exp(t*)`.
    pub fn unification_scale_gev(&self) -> f64 {
        z_mass_gev().value() * self.unification_log().exp()
    }

    /// Dimension-6 proton lifetime in units of `10^31` years.
    ///
    /// `τ / 10^31 yr = (M_GUT / 10^14 GeV)^4`. This is the Georgi–Glashow
    /// order-of-magnitude estimate, normalized so `10^14 GeV` yields the
    /// textbook `10^31 yr`. It is not a lattice matrix element and not a
    /// dimension-5 operator.
    pub fn dim6_proton_lifetime_units(&self) -> f64 {
        let x = self.unification_scale_gev() / 1.0e14;
        x * x * x * x
    }

    /// Predict `α_3(M_Z)` by demanding line 3 pass through the `α_1`/`α_2`
    /// crossing, then running it back down to `M_Z`.
    pub fn predicted_alpha3_mz(&self) -> f64 {
        let t = self.unification_log();
        // Force line 3 through (t*, α_GUT⁻¹): α_3⁻¹(M_Z) = α_GUT⁻¹ + (b_3/2π)·t*.
        let inv_a3_pred = self.alpha_gut_inv() + self.b[2] / (2.0 * PI) * t;
        1.0 / inv_a3_pred
    }

    /// The measured `α_3(M_Z)` for comparison.
    pub fn measured_alpha3_mz(&self) -> f64 {
        1.0 / self.inv_alpha_mz[2]
    }

    /// Fractional disagreement between the predicted and measured `α_3(M_Z)`.
    /// Small means the three couplings (nearly) meet at one point.
    pub fn unification_mismatch(&self) -> f64 {
        (self.predicted_alpha3_mz() / self.measured_alpha3_mz() - 1.0).abs()
    }

    /// One-loop `α_3(M_Z)` from `α_em⁻¹` and `sin²θ_W` as an exact Ratio.
    ///
    /// `2π` cancels: `α_i⁻¹(M_Z) = α_U⁻¹ + (b_i/2π) t` with `t ∝ 2π`
    /// from the `α_1`/`α_2` crossing, so the predicted strong coupling
    /// is a rational function of recorded `α_em⁻¹`, `sin²θ_W`, and the
    /// one-loop betas. This does **not** use the measured `α_s`. That
    /// is the comparison datum. Complementary to
    /// [`Self::predicted_sin2_mz_exact`], which uses `α_s` and does
    /// not use the mixing angle. Not P3N: the inputs are recorded PDG
    /// decimals, not a remainder certificate.
    pub fn predicted_alpha3_mz_exact(&self) -> Ratio {
        let [b1, b2, b3] = self.one_loop_betas_ratio();
        let inv_em = inverse_alpha_em_mz_ratio();
        let s2 = weak_mixing_angle_sin2_mz_ratio();
        let c2 = Ratio::int(1) - s2;
        let a1 = Ratio::new(3, 5) * c2 * inv_em;
        let a2 = s2 * inv_em;
        let inv_a3 = a1 - ((b1 - b3) / (b1 - b2)) * (a1 - a2);
        Ratio::int(1) / inv_a3
    }

    /// One-loop `α_3(M_Z)` as an interval, propagating the sourced
    /// PDG 2024 one-sigma hull of `sin²θ_W` and the PDG 2022 hull of
    /// `α_em⁻¹` through the exact rational function. This is input
    /// uncertainty, not a two-loop remainder certificate, and not
    /// P3N. Complementary to [`Self::predicted_sin2_mz_interval`].
    pub fn predicted_alpha3_mz_interval(&self) -> Interval {
        self.predicted_alpha3_mz_shifted_interval(Interval::point(Ratio::int(0)))
    }

    /// [`Self::predicted_alpha3_mz_interval`] with the unification relation shifted to
    /// `Σ w_i α_i⁻¹(M_Z) = S`. See [`crate::gut_threshold`] for `S`.
    pub fn predicted_alpha3_mz_shifted_interval(&self, shift: Interval) -> Interval {
        let (slope, offset) = self.unification_line();
        let inv_em = pdg_2022_inv_alpha_em_mz().statistical;
        let s2 = pdg_2024_sin2theta().statistical;
        (inv_em * (slope * s2 + offset) + shift).recip()
    }

    /// One-loop `α_em⁻¹(M_Z)` from `α_s` and `sin²θ_W` as an exact Ratio.
    ///
    /// Inverse of [`Self::predicted_alpha3_mz_exact`]: the same
    /// π-free algebra with the comparison datum swapped. This does
    /// **not** use the measured `α_em⁻¹`. That is the comparison
    /// datum. Complementary to GQW (predicts the mixing angle) and
    /// coupling unification (predicts `α_3`). Not P3N: the inputs
    /// are recorded PDG decimals, not a remainder certificate.
    pub fn predicted_inv_alpha_em_mz_exact(&self) -> Ratio {
        let [b1, b2, b3] = self.one_loop_betas_ratio();
        let alpha_s = strong_coupling_mz_ratio();
        let s2 = weak_mixing_angle_sin2_mz_ratio();
        let c2 = Ratio::int(1) - s2;
        let r = (b1 - b3) / (b1 - b2);
        let three_fifth = Ratio::new(3, 5);
        let coeff = three_fifth * c2 - r * (three_fifth * c2 - s2);
        (Ratio::int(1) / alpha_s) / coeff
    }

    /// One-loop `α_em⁻¹(M_Z)` as an interval, propagating the sourced
    /// PDG 2022 one-sigma hull of `α_s` and the PDG 2024 hull of
    /// `sin²θ_W` through the exact rational function. This is input
    /// uncertainty, not a two-loop remainder certificate, and not
    /// P3N. Complementary to [`Self::predicted_alpha3_mz_interval`].
    pub fn predicted_inv_alpha_em_mz_interval(&self) -> Interval {
        self.predicted_inv_alpha_em_mz_shifted_interval(Interval::point(Ratio::int(0)))
    }

    /// [`Self::predicted_inv_alpha_em_mz_interval`] with the unification relation shifted to
    /// `Σ w_i α_i⁻¹(M_Z) = S`. See [`crate::gut_threshold`] for `S`.
    pub fn predicted_inv_alpha_em_mz_shifted_interval(&self, shift: Interval) -> Interval {
        let (slope, offset) = self.unification_line();
        let alpha_s = pdg_2022_alpha_s_mz().statistical;
        let s2 = pdg_2024_sin2theta().statistical;
        (alpha_s.recip() - shift) / (slope * s2 + offset)
    }

    /// Measured `sin²θ_W(M_Z)` (PDG MS-bar). Input to `α_1`/`α_2`; *not* used
    /// by [`Self::predicted_sin2_mz`].
    pub fn measured_sin2_mz(&self) -> f64 {
        weak_mixing_angle_sin2_mz().value()
    }

    /// Weights `w` with `Σ w_i = 0` and `Σ w_i b_i = 0`, normalized to
    /// `w_3 = 1`. The one-loop unification relation is `Σ w_i α_i⁻¹(M_Z) = 0`;
    /// thresholds and higher loops replace the zero by a shift `S`.
    pub(crate) fn unification_weights(&self) -> [Ratio; 3] {
        let [b1, b2, b3] = self.one_loop_betas_ratio();
        [
            (b2 - b3) / (b1 - b2),
            -((b1 - b3) / (b1 - b2)),
            Ratio::int(1),
        ]
    }

    /// `(slope, offset)` of `α_3⁻¹ = α_em⁻¹ (slope · sin²θ_W + offset) + S`.
    ///
    /// Each input occurs once in this form, so evaluating it on intervals
    /// gives the exact range over the input box. Writing `α_1⁻¹` and `α_2⁻¹`
    /// separately uses each input several times and overstates that range.
    fn unification_line(&self) -> (Interval, Interval) {
        let [w1, w2, _] = self.unification_weights();
        let k = Ratio::new(3, 5) * w1;
        (Interval::point(k - w2), Interval::point(-k))
    }

    fn one_loop_betas_ratio(&self) -> [Ratio; 3] {
        if (self.b[2] - SM_ONE_LOOP_B[2].to_f64()).abs() < 1e-12 {
            SM_ONE_LOOP_B
        } else if (self.b[2] - MSSM_ONE_LOOP_B[2].to_f64()).abs() < 1e-12 {
            MSSM_ONE_LOOP_B
        } else {
            panic!(
                "GQW exact centre needs SM or MSSM one-loop betas, got b3={}",
                self.b[2]
            )
        }
    }

    /// `t = ln(M_U/M_Z)` implied by `α_em` + `α_s` under one-loop unification.
    fn gqw_log(&self) -> f64 {
        let inv_em = inverse_alpha_em_mz().value();
        let inv_s = self.inv_alpha_mz[2];
        let [b1, b2, b3] = self.b;
        let denom = (5.0 / 3.0) * (b1 - b3) + (b2 - b3);
        2.0 * PI * (inv_em - (8.0 / 3.0) * inv_s) / denom
    }

    /// Georgi–Quinn–Weinberg `sin²θ_W(M_Z)` as an exact Ratio.
    ///
    /// `2π` cancels: `α_i⁻¹(M_Z) = α_U⁻¹ + (b_i/2π) t` with
    /// `t ∝ 2π`, so the mixing angle is a rational function of
    /// recorded `α_em⁻¹`, `α_s`, and the one-loop betas. This does
    /// **not** use the measured mixing angle. At unification the
    /// same algebra is identically `3/8`; here it is the low-energy
    /// value after running. Not P3N: the inputs are recorded PDG
    /// decimals, not a remainder certificate.
    pub fn predicted_sin2_mz_exact(&self) -> Ratio {
        let [b1, b2, b3] = self.one_loop_betas_ratio();
        let inv_em = inverse_alpha_em_mz_ratio();
        let inv_s = Ratio::int(1) / strong_coupling_mz_ratio();
        let five_thirds = Ratio::new(5, 3);
        let eight_thirds = Ratio::new(8, 3);
        let denom = five_thirds * (b1 - b3) + (b2 - b3);
        let num = denom * inv_s + (b2 - b3) * (inv_em - eight_thirds * inv_s);
        num / (denom * inv_em)
    }

    /// One-loop GQW `sin²θ_W(M_Z)` as an interval, propagating the sourced
    /// PDG 2022 one-sigma hulls of `α_em⁻¹` and `α_s` through the exact
    /// rational function. This is input uncertainty, not a two-loop
    /// remainder certificate, and not P3N.
    pub fn predicted_sin2_mz_interval(&self) -> Interval {
        self.predicted_sin2_mz_shifted_interval(Interval::point(Ratio::int(0)))
    }

    /// [`Self::predicted_sin2_mz_interval`] with the unification relation shifted to
    /// `Σ w_i α_i⁻¹(M_Z) = S`. See [`crate::gut_threshold`] for `S`.
    pub fn predicted_sin2_mz_shifted_interval(&self, shift: Interval) -> Interval {
        let (slope, offset) = self.unification_line();
        let inv_em = pdg_2022_inv_alpha_em_mz().statistical;
        let alpha_s = pdg_2022_alpha_s_mz().statistical;
        ((alpha_s.recip() - shift) / inv_em - offset) / slope
    }

    /// IEEE-754 view of [`Self::predicted_sin2_mz_exact`]. Not a
    /// certificate of the float; use the Ratio for threshold cells.
    pub fn predicted_sin2_mz(&self) -> f64 {
        self.predicted_sin2_mz_exact().to_f64()
    }

    /// Unification scale implied by `α_em` + `α_s` (GQW), in GeV.
    pub fn gqw_unification_scale_gev(&self) -> f64 {
        z_mass_gev().value() * self.gqw_log().exp()
    }

    /// Fractional disagreement between GQW-predicted and measured `sin²θ_W(M_Z)`.
    pub fn sin2_mismatch(&self) -> f64 {
        (self.predicted_sin2_mz() / self.measured_sin2_mz() - 1.0).abs()
    }

    /// Two-loop RGE derivative `d(α_i⁻¹)/dt` at inverse couplings `y`:
    /// `−b_i/2π − (1/8π²) Σ_j b_ij α_j`, with `α_j = 1/y_j`.
    fn two_loop_deriv(&self, y: [f64; 3]) -> [f64; 3] {
        let mut d = [0.0; 3];
        for (i, di) in d.iter_mut().enumerate() {
            let two_loop: f64 = (0..3).map(|j| self.b2[i][j] / y[j]).sum();
            *di = -self.b[i] / (2.0 * PI) - two_loop / (8.0 * PI * PI);
        }
        d
    }

    /// One RK4 step of size `h` on the inverse-coupling vector.
    fn rk4_step(&self, y: [f64; 3], h: f64) -> [f64; 3] {
        let add =
            |a: [f64; 3], b: [f64; 3], s: f64| [a[0] + b[0] * s, a[1] + b[1] * s, a[2] + b[2] * s];
        let k1 = self.two_loop_deriv(y);
        let k2 = self.two_loop_deriv(add(y, k1, h / 2.0));
        let k3 = self.two_loop_deriv(add(y, k2, h / 2.0));
        let k4 = self.two_loop_deriv(add(y, k3, h));
        [
            y[0] + h / 6.0 * (k1[0] + 2.0 * k2[0] + 2.0 * k3[0] + k4[0]),
            y[1] + h / 6.0 * (k1[1] + 2.0 * k2[1] + 2.0 * k3[1] + k4[1]),
            y[2] + h / 6.0 * (k1[2] + 2.0 * k2[2] + 2.0 * k3[2] + k4[2]),
        ]
    }

    /// Integrate the two-loop RGEs up from `M_Z`, find the scale where `α_1⁻¹`
    /// and `α_2⁻¹` cross, and return `(ln(M_GUT/M_Z), α_GUT⁻¹, α_3⁻¹ there)`.
    fn two_loop_crossing(&self) -> (f64, f64, f64) {
        let h = 0.01;
        let mut y = self.inv_alpha_mz;
        let mut t = 0.0;
        for _ in 0..6000 {
            let y_next = self.rk4_step(y, h);
            let (d_now, d_next) = (y[0] - y[1], y_next[0] - y_next[1]);
            if d_now.signum() != d_next.signum() && d_now != 0.0 {
                // Linear interpolation to the crossing within this step.
                let frac = d_now / (d_now - d_next);
                let interp = |a: f64, b: f64| a + (b - a) * frac;
                let a1 = interp(y[0], y_next[0]);
                let a3 = interp(y[2], y_next[2]);
                return (t + h * frac, a1, a3);
            }
            y = y_next;
            t += h;
        }
        (t, y[0], y[2]) // no crossing found within range
    }

    /// Two-loop unification scale `M_GUT` in GeV.
    pub fn two_loop_unification_scale_gev(&self) -> f64 {
        z_mass_gev().value() * self.two_loop_crossing().0.exp()
    }

    /// Two-loop unification mismatch: the fractional gap between `α_3⁻¹` and the
    /// `α_1⁻¹ = α_2⁻¹` meeting value, at the two-loop crossing scale. Small means
    /// all three couplings meet there.
    pub fn two_loop_unification_mismatch(&self) -> f64 {
        let (_, a12, a3) = self.two_loop_crossing();
        (a3 - a12).abs() / a12.abs()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A representation: colour and weak dimensions, hypercharge, copies.
    type Rep = (i128, i128, Ratio, i128);

    /// One- and two-loop gauge coefficients from the field content
    /// (Machacek and Vaughn 1983), GUT-normalized U(1).
    fn betas(susy: bool, fermions: &[Rep], scalars: &[Rep]) -> ([Ratio; 3], [[Ratio; 3]; 3]) {
        let int = Ratio::int;
        let adj = [int(0), int(2), int(3)];
        let casimir = |(c, w, y, _): Rep| {
            [
                Ratio::new(3, 5) * y * y,
                if w == 2 { Ratio::new(3, 4) } else { int(0) },
                if c == 3 { Ratio::new(4, 3) } else { int(0) },
            ]
        };
        // S_i = C_i · dim R / dim G.
        let dim = [int(1), int(3), int(8)];
        // (per-multiplet b, own-Casimir and cross-Casimir two-loop weights)
        let (gauge1, gauge2) = if susy {
            (int(-3), int(-6))
        } else {
            (Ratio::new(-11, 3), Ratio::new(-34, 3))
        };
        let f = if susy {
            (int(1), int(2), int(4))
        } else {
            (Ratio::new(2, 3), Ratio::new(10, 3), int(2))
        };
        let s = (Ratio::new(1, 3), Ratio::new(2, 3), int(4));
        let mut b = [int(0); 3];
        let mut b2 = [[int(0); 3]; 3];
        for i in 0..3 {
            b[i] = gauge1 * adj[i];
            b2[i][i] = gauge2 * adj[i] * adj[i];
        }
        for (reps, (one, own, cross)) in [(fermions, f), (scalars, s)] {
            for &rep in reps {
                let cas = casimir(rep);
                let size = int(rep.0 * rep.1 * rep.3);
                for i in 0..3 {
                    let index = cas[i] * size / dim[i];
                    b[i] = b[i] + one * index;
                    b2[i][i] = b2[i][i] + own * adj[i] * index;
                    for j in 0..3 {
                        b2[i][j] = b2[i][j] + cross * cas[j] * index;
                    }
                }
            }
        }
        (b, b2)
    }

    #[test]
    fn beta_tables_follow_from_the_field_content() {
        let mut matter: Vec<Rep> = crate::standard_model::SM_WEYL_FIELDS
            .iter()
            .map(|f| (f.color, f.weak, f.y, 3))
            .collect();
        let doublet = |n| (1, 2, Ratio::new(1, 2), n);
        let check = |run: GaugeRunning, one: [Ratio; 3], (b, b2): ([Ratio; 3], [[Ratio; 3]; 3])| {
            assert_eq!(b, one);
            for i in 0..3 {
                assert!((run.b[i] - b[i].to_f64()).abs() < 1e-12);
                for j in 0..3 {
                    let (got, want) = (run.b2[i][j], b2[i][j].to_f64());
                    assert!(
                        (got - want).abs() < 1e-12,
                        "b[{i}][{j}] = {got}, want {want}"
                    );
                }
            }
        };
        check(
            GaugeRunning::standard_model(),
            SM_ONE_LOOP_B,
            betas(false, &matter, &[doublet(1)]),
        );
        matter.push(doublet(2));
        check(
            GaugeRunning::mssm(),
            MSSM_ONE_LOOP_B,
            betas(true, &matter, &[]),
        );
    }

    #[test]
    fn two_loop_integrator_reduces_to_one_loop_and_is_fourth_order() {
        for mut run in [GaugeRunning::standard_model(), GaugeRunning::mssm()] {
            // All two-loop terms act the same way as a positive beta.
            let y = run.inv_alpha_mz;
            let one = -run.b[0] / (2.0 * PI);
            assert!(run.two_loop_deriv(y)[0] < one);
            // Halving an RK4 step divides the local-to-global error by 2⁴.
            let go = |n: u32| (0..n).fold(y, |v, _| run.rk4_step(v, 32.0 / f64::from(n)))[2];
            let order = ((go(2) - go(4)) / (go(4) - go(8))).abs().log2();
            assert!((3.0..5.5).contains(&order), "order {order}");
            run.b2 = [[0.0; 3]; 3];
            let (t, a12, a3) = run.two_loop_crossing();
            assert!((t - run.unification_log()).abs() < 1e-6);
            assert!((a12 - run.alpha_gut_inv()).abs() < 1e-6);
            assert!((a3 - run.inv_alpha_at(2, t)).abs() < 1e-6);
        }
    }

    #[test]
    fn a_positive_shift_lowers_both_predictions() {
        let run = GaugeRunning::mssm();
        let at = |s: i128| Interval::point(Ratio::int(s));
        let below = |a: Interval, b: Interval| a.hi < b.lo;
        assert!(below(
            run.predicted_alpha3_mz_shifted_interval(at(1)),
            run.predicted_alpha3_mz_shifted_interval(at(0))
        ));
        assert!(below(
            run.predicted_inv_alpha_em_mz_shifted_interval(at(1)),
            run.predicted_inv_alpha_em_mz_shifted_interval(at(0))
        ));
    }

    #[test]
    fn dimension_six_lifetime_scales_as_the_fourth_power() {
        for run in [GaugeRunning::standard_model(), GaugeRunning::mssm()] {
            let slope =
                run.dim6_proton_lifetime_units().ln() / (run.unification_scale_gev() / 1.0e14).ln();
            assert!((slope - 4.0).abs() < 1e-9, "{slope}");
        }
    }

    #[test]
    fn gqw_scale_is_where_all_three_lines_meet() {
        for run in [GaugeRunning::standard_model(), GaugeRunning::mssm()] {
            let s2 = run.predicted_sin2_mz();
            let inv_em = inverse_alpha_em_mz().value();
            let start = [0.6 * (1.0 - s2) * inv_em, s2 * inv_em, run.inv_alpha_mz[2]];
            let at = |i: usize| start[i] - run.b[i] / (2.0 * PI) * run.gqw_log();
            assert!((at(0) - at(1)).abs() < 1e-9 && (at(1) - at(2)).abs() < 1e-9);
        }
    }

    #[test]
    fn two_loop_mssm_unifies_far_better_than_the_sm() {
        let sm = GaugeRunning::standard_model();
        let mssm = GaugeRunning::mssm();
        // Two-loop RK4 integration: SM misses, MSSM unifies to a few percent.
        let sm_m = sm.two_loop_unification_mismatch();
        let mssm_m = mssm.two_loop_unification_mismatch();
        assert!(sm_m > 0.08, "SM two-loop mismatch = {sm_m}");
        assert!(mssm_m < 0.05, "MSSM two-loop mismatch = {mssm_m}");
        assert!(mssm_m < sm_m / 2.0, "SUSY should unify much better");
        // Two-loop MSSM scale is the phenomenological ~2–3×10^16 GeV; the SM's is
        // far too low (~10^13 GeV), the reason its proton decay is excluded.
        let mssm_gut = mssm.two_loop_unification_scale_gev();
        assert!(
            (1e16..1e17).contains(&mssm_gut),
            "MSSM M_GUT = {mssm_gut:.2e}"
        );
        assert!((1e12..1e14).contains(&sm.two_loop_unification_scale_gev()));
    }

    #[test]
    fn two_loop_refines_one_loop() {
        // The two-loop scale differs measurably from the one-loop estimate.
        let mssm = GaugeRunning::mssm();
        let one = mssm.unification_scale_gev();
        let two = mssm.two_loop_unification_scale_gev();
        assert!(
            (one / two - 1.0).abs() > 0.05,
            "one={one:.2e}, two={two:.2e}"
        );
    }

    #[test]
    fn standard_model_misses_unification() {
        let sm = GaugeRunning::standard_model();
        // The SM predicts α_3(M_Z) tens of percent away from the measured value.
        assert!(
            sm.unification_mismatch() > 0.2,
            "SM mismatch = {}",
            sm.unification_mismatch()
        );
        // Its low unification scale (~10^13 GeV) is why proton decay is too fast.
        let m_gut = sm.unification_scale_gev();
        assert!((1e12..1e14).contains(&m_gut), "SM M_GUT = {m_gut:.2e} GeV");
        let tau = sm.dim6_proton_lifetime_units();
        assert!(
            tau < 2400.0,
            "minimal SU(5) dim-6 lifetime must sit below Super-K: {tau:.3e} × 10^31 yr"
        );
    }

    #[test]
    fn mssm_unifies_to_about_a_percent() {
        let mssm = GaugeRunning::mssm();
        // The celebrated near-success: predicted α_3 matches to a few percent.
        assert!(
            mssm.unification_mismatch() < 0.03,
            "MSSM mismatch = {}",
            mssm.unification_mismatch()
        );
        // With a unification scale near 2×10^16 GeV.
        let m_gut = mssm.unification_scale_gev();
        assert!(
            (5e15..1e17).contains(&m_gut),
            "MSSM M_GUT = {m_gut:.2e} GeV"
        );
        let tau = mssm.dim6_proton_lifetime_units();
        assert!(
            tau > 2400.0,
            "MSSM dim-6 lifetime must sit above Super-K: {tau:.3e} × 10^31 yr"
        );
    }

    #[test]
    fn susy_beats_the_sm_at_unification() {
        // The whole point: SUSY unification is dramatically better than the SM.
        let sm = GaugeRunning::standard_model();
        let mssm = GaugeRunning::mssm();
        assert!(mssm.unification_mismatch() < sm.unification_mismatch() / 5.0);
    }

    #[test]
    fn gqw_sin2_misses_in_the_sm_and_hits_in_the_mssm() {
        // Georgi–Quinn–Weinberg: α_em + α_s predict sin²θ_W(M_Z), without
        // using the measured mixing angle. Minimal SU(5) lands near 0.21;
        // the MSSM lands on 0.231.
        let sm = GaugeRunning::standard_model();
        let mssm = GaugeRunning::mssm();
        let measured = sm.measured_sin2_mz();
        assert_eq!(measured, weak_mixing_angle_sin2_mz_ratio().to_f64());
        let sm_pred = sm.predicted_sin2_mz();
        let mssm_pred = mssm.predicted_sin2_mz();
        assert!(
            sm_pred < 0.22 && sm_pred > 0.20,
            "SM GQW sin²θ_W = {sm_pred}"
        );
        assert!(
            (mssm_pred - measured).abs() < 0.005,
            "MSSM GQW sin²θ_W = {mssm_pred} vs {measured}"
        );
        assert!(sm.sin2_mismatch() > 0.05);
        assert!(mssm.sin2_mismatch() < 0.03);
        // The GQW scale for the MSSM is the phenomenological ~2×10^16 GeV.
        let mssm_u = mssm.gqw_unification_scale_gev();
        assert!(
            (1e16..1e17).contains(&mssm_u),
            "MSSM GQW M_U = {mssm_u:.2e}"
        );
        // And it is *not* the tautological 3/8: that is the GUT-scale value.
        assert!((sm_pred - 0.375).abs() > 0.1);
        assert!((mssm_pred - 0.375).abs() > 0.1);
    }

    #[test]
    fn gqw_sin2_is_an_exact_pi_free_ratio() {
        assert!(
            (inverse_alpha_em_mz_ratio().to_f64() - inverse_alpha_em_mz().value()).abs() < 1e-12
        );
        assert!((strong_coupling_mz_ratio().to_f64() - strong_coupling_mz().value()).abs() < 1e-12);
        let sm = GaugeRunning::standard_model();
        let mssm = GaugeRunning::mssm();
        let sm_exact = sm.predicted_sin2_mz_exact();
        let mssm_exact = mssm.predicted_sin2_mz_exact();
        assert_eq!(sm_exact, Ratio::new(12588941801, 60643400058));
        assert_eq!(mssm_exact, Ratio::new(522562687, 2262813435));
        assert_ne!(sm_exact, Ratio::new(3, 8));
        assert_ne!(mssm_exact, Ratio::new(3, 8));
        assert_eq!(sm_exact.round_to(100_000), Ratio::new(20759, 100000));
        assert_eq!(mssm_exact.round_to(100_000), Ratio::new(23093, 100000));
        // The closed form must not need 2π: rebuild it here from the same
        // recorded decimals and betas.
        let inv_em = inverse_alpha_em_mz_ratio();
        let inv_s = Ratio::int(1) / strong_coupling_mz_ratio();
        let [b1, b2, b3] = SM_ONE_LOOP_B;
        let denom = Ratio::new(5, 3) * (b1 - b3) + (b2 - b3);
        let rebuilt =
            (denom * inv_s + (b2 - b3) * (inv_em - Ratio::new(8, 3) * inv_s)) / (denom * inv_em);
        assert_eq!(rebuilt, sm_exact);
        assert!((sm_exact.to_f64() - sm.predicted_sin2_mz()).abs() < 1e-15);
    }

    #[test]
    fn gqw_input_interval_contains_the_centre_and_misses_the_pdg_hull() {
        let sm = GaugeRunning::standard_model();
        let mssm = GaugeRunning::mssm();
        let sm_i = sm.predicted_sin2_mz_interval();
        let mssm_i = mssm.predicted_sin2_mz_interval();
        assert!(sm_i.contains(sm.predicted_sin2_mz_exact().enclosure()));
        assert!(mssm_i.contains(mssm.predicted_sin2_mz_exact().enclosure()));
        let pdg = pdg_2024_sin2theta().statistical;
        assert!(
            sm_i.disjoint(pdg),
            "SU(5) input interval {sm_i} vs PDG {pdg}"
        );
        assert_eq!(
            Interval::parse_display(&sm_i.to_string()),
            Some(sm_i),
            "GQW input interval Display must independently parse"
        );
        assert_eq!(Interval::parse_display(&mssm_i.to_string()), Some(mssm_i));
        assert!(
            mssm_i.strictly_left_of(pdg),
            "one-loop MSSM misses the all-data fit interval: {mssm_i} vs {pdg}"
        );
        assert!(!sm_i.contains(pdg) && !pdg.contains(sm_i));
        // The 3% folklore band is not this enclosure.
        let folklore = sm
            .predicted_sin2_mz_exact()
            .enclosure()
            .relative_envelope(Ratio::new(3, 100));
        assert!(folklore.contains(sm_i));
        assert!(!sm_i.contains(folklore));
    }

    #[test]
    fn coupling_unification_alpha3_is_an_exact_pi_free_ratio() {
        let sm = GaugeRunning::standard_model();
        let mssm = GaugeRunning::mssm();
        let sm_exact = sm.predicted_alpha3_mz_exact();
        let mssm_exact = mssm.predicted_alpha3_mz_exact();
        assert_eq!(sm_exact, Ratio::new(10900000000, 153404164479));
        assert_eq!(mssm_exact, Ratio::new(20000000, 171582291));
        assert_eq!(sm_exact.round_to(10_000), Ratio::new(711, 10_000));
        assert_eq!(mssm_exact.round_to(10_000), Ratio::new(1166, 10_000));
        let inv_em = inverse_alpha_em_mz_ratio();
        let s2 = weak_mixing_angle_sin2_mz_ratio();
        let c2 = Ratio::int(1) - s2;
        let [b1, b2, b3] = SM_ONE_LOOP_B;
        let a1 = Ratio::new(3, 5) * c2 * inv_em;
        let a2 = s2 * inv_em;
        let rebuilt = Ratio::int(1) / (a1 - ((b1 - b3) / (b1 - b2)) * (a1 - a2));
        assert_eq!(rebuilt, sm_exact);
        let als = pdg_2022_alpha_s_mz().statistical;
        assert!(als.disjoint(sm_exact.enclosure()));
        assert!(
            als.disjoint(mssm_exact.enclosure()),
            "one-loop MSSM α_3 centre sits below the PDG 1σ hull"
        );
    }

    #[test]
    fn input_intervals_are_the_exact_corner_range() {
        // Each prediction is monotone in each input, so the true range over
        // the PDG box is attained at its corners. A form that repeats an
        // input overstates it and can hide a miss.
        let e = pdg_2022_inv_alpha_em_mz().statistical;
        let s2 = pdg_2024_sin2theta().statistical;
        let a = pdg_2022_alpha_s_mz().statistical;
        let range = |f: &dyn Fn(Ratio, Ratio) -> Ratio, x: Interval, y: Interval| {
            let c = [f(x.lo, y.lo), f(x.lo, y.hi), f(x.hi, y.lo), f(x.hi, y.hi)];
            Interval::new(*c.iter().min().unwrap(), *c.iter().max().unwrap())
        };
        // MSSM: 7 α_3⁻¹ = α_em⁻¹ (15 s² − 3).
        let (seven, k) = (Ratio::int(7), |s: Ratio| Ratio::int(15) * s - Ratio::int(3));
        let run = GaugeRunning::mssm();
        assert_eq!(
            run.predicted_alpha3_mz_interval(),
            range(&|e, s| seven / (e * k(s)), e, s2)
        );
        assert_eq!(
            run.predicted_inv_alpha_em_mz_interval(),
            range(&|a, s| seven / (a * k(s)), a, s2)
        );
        assert_eq!(
            run.predicted_sin2_mz_interval(),
            range(
                &|a, e| (seven / (a * e) + Ratio::int(3)) / Ratio::int(15),
                a,
                e
            )
        );
    }

    #[test]
    fn coupling_unification_input_interval_contains_the_centre_and_misses_the_pdg_hull() {
        let sm = GaugeRunning::standard_model();
        let mssm = GaugeRunning::mssm();
        let sm_i = sm.predicted_alpha3_mz_interval();
        let mssm_i = mssm.predicted_alpha3_mz_interval();
        assert!(sm_i.contains(sm.predicted_alpha3_mz_exact().enclosure()));
        assert!(mssm_i.contains(mssm.predicted_alpha3_mz_exact().enclosure()));
        let pdg = pdg_2022_alpha_s_mz().statistical;
        assert!(
            sm_i.disjoint(pdg),
            "SU(5) input interval {sm_i} vs PDG α_s {pdg}"
        );
        assert_eq!(
            Interval::parse_display(&sm_i.to_string()),
            Some(sm_i),
            "coupling-unification input interval Display must independently parse"
        );
        assert_eq!(Interval::parse_display(&mssm_i.to_string()), Some(mssm_i));
        assert_eq!(mssm_i.hi, Ratio::new(22_400, 191_913));
        assert!(mssm_i.hi < pdg.lo, "MSSM {mssm_i} vs PDG α_s {pdg}");
        assert!(!sm_i.contains(pdg) && !pdg.contains(sm_i));
        let folklore = sm
            .predicted_alpha3_mz_exact()
            .enclosure()
            .relative_envelope(Ratio::new(3, 100));
        assert!(folklore.contains(sm_i));
        assert!(!sm_i.contains(folklore));
    }

    #[test]
    fn inverse_alpha_em_is_an_exact_pi_free_ratio() {
        let sm = GaugeRunning::standard_model();
        let mssm = GaugeRunning::mssm();
        let sm_exact = sm.predicted_inv_alpha_em_mz_exact();
        let mssm_exact = mssm.predicted_inv_alpha_em_mz_exact();
        assert_eq!(sm_exact, Ratio::new(109000000000, 1413537291));
        assert_eq!(mssm_exact, Ratio::new(200000000, 1581039));
        assert_eq!(sm_exact.round_to(1000), Ratio::new(77112, 1000));
        assert_eq!(mssm_exact.round_to(1000), Ratio::new(126499, 1000));
        let alpha_s = strong_coupling_mz_ratio();
        let s2 = weak_mixing_angle_sin2_mz_ratio();
        let c2 = Ratio::int(1) - s2;
        let [b1, b2, b3] = SM_ONE_LOOP_B;
        let r = (b1 - b3) / (b1 - b2);
        let three_fifth = Ratio::new(3, 5);
        let coeff = three_fifth * c2 - r * (three_fifth * c2 - s2);
        let rebuilt = (Ratio::int(1) / alpha_s) / coeff;
        assert_eq!(rebuilt, sm_exact);
        let pdg = pdg_2022_inv_alpha_em_mz().statistical;
        assert!(pdg.disjoint(sm_exact.enclosure()));
        assert!(
            pdg.disjoint(mssm_exact.enclosure()),
            "one-loop MSSM inv-alpha-em centre sits below the PDG 1σ hull; the input-interval cell is also disjoint"
        );
    }

    #[test]
    fn inverse_alpha_em_input_interval_contains_the_centre_and_misses_the_pdg_hull() {
        let sm = GaugeRunning::standard_model();
        let mssm = GaugeRunning::mssm();
        let sm_i = sm.predicted_inv_alpha_em_mz_interval();
        let mssm_i = mssm.predicted_inv_alpha_em_mz_interval();
        assert!(sm_i.contains(sm.predicted_inv_alpha_em_mz_exact().enclosure()));
        assert!(mssm_i.contains(mssm.predicted_inv_alpha_em_mz_exact().enclosure()));
        let pdg = pdg_2022_inv_alpha_em_mz().statistical;
        assert!(
            sm_i.disjoint(pdg),
            "SU(5) input interval {sm_i} vs PDG inv-alpha-em {pdg}"
        );
        assert_eq!(
            Interval::parse_display(&sm_i.to_string()),
            Some(sm_i),
            "inverse-alpha input interval Display must independently parse"
        );
        assert_eq!(Interval::parse_display(&mssm_i.to_string()), Some(mssm_i));
        assert!(
            mssm_i.disjoint(pdg),
            "one-loop MSSM with sourced PDG input σ is still disjoint from the tight inv-alpha-em hull: {mssm_i} vs {pdg}"
        );
        assert!(!sm_i.contains(pdg) && !pdg.contains(sm_i));
        let folklore = sm
            .predicted_inv_alpha_em_mz_exact()
            .enclosure()
            .relative_envelope(Ratio::new(3, 100));
        assert!(folklore.contains(sm_i));
        assert!(!sm_i.contains(folklore));
    }
}
