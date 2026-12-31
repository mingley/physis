//! Harmonic oscillator with mass `m0/(1+αx²)²`, in units ħ = m0 = ω = 1.

use crate::tools::{dirichlet_eigenvalue, simpson};
use crate::{Basis, Check, Paper, Trial};
use physis_numeric::Ratio;
use std::f64::consts::PI;

const PAPER: Paper = Paper {
    arxiv: "2505.15981v1",
    title: "Thermodynamic Analysis for Harmonic Oscillator with Position-Dependent Mass",
    published: "preprint",
    why: "Exactly solvable, and every thermodynamic result follows from two closed formulas.",
};

/// Checks in this module.
pub const CHECKS: &[Check] = &[
    Check {
        id: "pdm.level-formula",
        paper: PAPER,
        locator: "Eqs. (11), (13), (14)",
        quote: "Substituting back, the final expression for the energy spectrum becomes E_n = ħω(n+1/2) sqrt(1+α²ħ²/(4m0²ω²)) + αħ²/(2m0) (n² + 2n + 1/2)",
        method: "Exact comparison of Eq. (14) with E = αε/2, ε = λ + n(n+2λ) from Eqs. (11) and (13), at α = 5/6 where the root is rational, plus an independent numerical solution of Eq. (9). Level n = 0 must agree. Control: n² + n + 1/2.",
        basis: Basis::Exact,
        scope: "The paper takes Eq. (14) from its Ref. [34]; 2503.23043v2 prints the same bracket in its Eqs. (19) and (33). Eqs. (9) to (13) are correct.",
        run: levels,
    },
    Check {
        id: "pdm.partition-function",
        paper: PAPER,
        locator: "Eqs. (17), (18)",
        quote: "By inserting the expressions of the energy spectrum derived in Eq. (15) into Eq. (17) … we obtain the α-deformed partition function",
        method: "Eq. (18) against a direct sum over the paper's own levels, Eq. (15), at high temperature, where a sum and an integral over n must agree. Control: the same Gaussian integral over all n >= 0.",
        basis: Basis::Numeric,
        scope: "Uses the paper's levels, so it is independent of the error in Eq. (14). Eqs. (19) to (26) are derived from Eq. (18). The superstatistics section was not checked.",
        run: partition,
    },
    Check {
        id: "pdm.entropy-and-heat-fall-with-alpha",
        paper: PAPER,
        locator: "Abstract",
        quote: "increasing α leads to a decrease in entropy and specific heat",
        method: "Entropy and specific heat summed over the corrected levels for α = 0.1, 0.3, 0.9 at β = 0.5, 1, 2. Control: divide the levels by (1+α)², which narrows the spacing.",
        basis: Basis::Numeric,
        scope: "The trend survives on this grid although the printed formulas do not. The paper's Fig. 5(b) text reports entropy increasing with α, which the corrected sum does not show.",
        run: trend,
    },
];

fn printed_level(n: Ratio, alpha: Ratio, root: Ratio) -> Ratio {
    let half = Ratio::new(1, 2);
    (n + half) * root + alpha * half * (n * n + Ratio::int(2) * n + half)
}

fn levels() -> Trial {
    let half = Ratio::new(1, 2);
    let alpha = Ratio::new(5, 6);
    let kappa = Ratio::int(1) / alpha;
    let one = Ratio::int(1);
    let four = Ratio::int(4);
    let (Some(r1), Some(root)) = (
        (one + four * kappa * kappa).checked_sqrt(),
        (one + alpha * alpha / four).checked_sqrt(),
    ) else {
        return Trial {
            fidelity: None,
            holds: None,
            control: None,
            detail: "no rational root".into(),
        };
    };
    let lambda = half + half * r1;
    let derived = |n: Ratio| alpha * half * (lambda + n * (n + Ratio::int(2) * lambda));
    let corrected = |n: Ratio| (n + half) * root + alpha * half * (n * n + n + half);
    let ns = || (1..=5).map(Ratio::int);
    // Eq. (9) directly, with walls just inside the poles of tan².
    let edge = PI / 2.0 - 1e-3;
    let k2 = kappa.to_f64().powi(2);
    let solved = 0.5
        * alpha.to_f64()
        * dirichlet_eigenvalue(
            1,
            (-edge, edge),
            |_| 1.0,
            |q| k2 * q.tan().powi(2),
            100.0,
            40_000,
        );
    let one_level = derived(one);
    let solver_agrees = (solved - one_level.to_f64()).abs() < 1e-3;
    Trial {
        fidelity: Some(
            solver_agrees && printed_level(Ratio::int(0), alpha, root) == derived(Ratio::int(0)),
        ),
        holds: Some(ns().all(|n| printed_level(n, alpha, root) == derived(n))),
        control: Some(ns().all(|n| corrected(n) == derived(n))),
        detail: format!(
            "At α = 5/6, n = 1, Eqs. (11) and (13) give E = {one_level}; solving Eq. (9) numerically gives {solved:.5}; Eq. (14) gives {}. The excess is αn/2: the bracket should be n² + n + 1/2.",
            printed_level(one, alpha, root)
        ),
    }
}

fn coefficients(alpha: f64) -> (f64, f64) {
    ((1.0 + alpha * alpha / 4.0).sqrt(), alpha / 2.0)
}

/// Mean and variance of the energy, and ln Z, over discrete levels.
fn canonical(energy: impl Fn(f64) -> f64, beta: f64) -> (f64, f64, f64) {
    let (mut z, mut e1, mut e2) = (0.0, 0.0, 0.0);
    for n in 0..20_000 {
        let e = energy(f64::from(n));
        let w = (-beta * e).exp();
        z += w;
        e1 += w * e;
        e2 += w * e * e;
        if beta * e > 60.0 {
            break;
        }
    }
    let mean = e1 / z;
    (mean, e2 / z - mean * mean, z.ln())
}

fn partition() -> Trial {
    let (a, b) = coefficients(0.3);
    let beta = 1e-3;
    let energy = |n: f64| a * (n + 0.5) + b * (n * n + 2.0 * n + 0.5);
    let sum = canonical(energy, beta).2.exp();
    let erf = |x: f64| 2.0 / PI.sqrt() * simpson(|t| (-t * t).exp(), 0.0, x, 400);
    let front = ((a * a + 2.0 * a * b + 2.0 * b * b) * beta / (4.0 * b)).exp() * PI.sqrt()
        / (2.0 * (b * beta).sqrt());
    let root = (beta / b).sqrt();
    let lower = erf(0.5 * (a + 2.0 * b) * root);
    let printed = front * (erf(0.5 * (a + 4.0 * b) * root) - lower);
    let whole = front * (1.0 - lower);
    let unit = simpson(|n| (-beta * energy(n)).exp(), 0.0, 1.0, 200);
    let close = |z: f64| (z / sum - 1.0).abs() < 0.05;
    let c_sum = beta * beta * canonical(energy, beta).1;
    let spread = energy(1.0) - energy(0.0);
    Trial {
        fidelity: None,
        holds: Some(close(printed)),
        control: Some(close(whole)),
        detail: format!(
            "At α = 0.3, β = 0.001 the sum is {sum:.2}, Eq. (18) gives {printed:.4}, and the integral over all n gives {whole:.2}. Eq. (18) equals the integral over 0 <= n <= 1 only ({unit:.4}): the second error function has its argument at n = 1 instead of infinity. The specific heat at this temperature is {c_sum:.3} k_B from the sum, while Eq. (18) cannot exceed {:.1e} k_B.",
            beta * beta * spread * spread / 4.0
        ),
    }
}

fn trend() -> Trial {
    let falls = |shrink: bool| {
        [0.5, 1.0, 2.0].iter().all(|&beta| {
            let values: Vec<(f64, f64)> = [0.1, 0.3, 0.9]
                .iter()
                .map(|&alpha| {
                    let (a, b) = coefficients(alpha);
                    let scale = if shrink { (1.0 + alpha).powi(-2) } else { 1.0 };
                    let (mean, var, lnz) =
                        canonical(|n| scale * (a * (n + 0.5) + b * (n * n + n + 0.5)), beta);
                    (lnz + beta * mean, beta * beta * var)
                })
                .collect();
            values
                .windows(2)
                .all(|w| w[1].0 < w[0].0 && w[1].1 < w[0].1)
        })
    };
    Trial {
        fidelity: None,
        holds: Some(falls(false)),
        control: Some(falls(true)),
        detail: "Both quantities fall with α at all nine grid points.".into(),
    }
}
