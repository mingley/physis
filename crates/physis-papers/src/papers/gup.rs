//! `[X, P] = iħ/(1 - βP²)` and the claim that it bounds oscillator energies.
//!
//! In the momentum representation both papers write
//! `ψ'' + 2βp/(1-βp²) ψ' + (1-βp²)²(μ - p²)ψ = 0` on `|p| <= 1/√β`.
//! With `y = p - βp³/3` this is `-d²ψ/dy² + p(y)² ψ = μψ` on an interval of
//! length `4/(3√β)`, with `0 <= p² <= 1/β`. The potential is non-negative,
//! so by min-max level `k = 1, 2, …` obeys
//! `μ_k >= (3πk√β/4)² > (81/16) k² β`, which grows without limit.
//!
//! That bound uses `ψ = 0` at the walls, which is Eq. (55) of 1110.2999.
//! 2604.08953 states no wall condition, but the conclusion does not need one:
//! `-d²/dy²` plus a bounded potential on a finite interval has infinitely
//! many levels with no upper bound for every self-adjoint condition.

use crate::tools::{dirichlet_eigenvalue, matches_print, simpson};
use crate::{Basis, Check, Paper, Trial};
use physis_numeric::Ratio;
use std::f64::consts::PI;

const PEDRAM: Paper = Paper {
    arxiv: "1110.2999v5",
    title: "A Higher Order GUP with Minimal Length Uncertainty and Maximal Momentum",
    published: "Phys. Lett. B 714 (2012) 317",
    why: "Source of a widely reused algebra; states an exact equation, a table and a bound that can be compared.",
};

const FINITE_HOLE: Paper = Paper {
    arxiv: "2604.08953v1",
    title: "Finite Hilbert space and maximum mass of Schwarzschild black holes from a Generalized Uncertainty Principle",
    published: "doi:10.1016/j.physletb.2026.140427",
    why: "Recent paper whose headline rests on the oscillator bound above.",
};

/// Checks in this module.
pub const CHECKS: &[Check] = &[
    Check {
        id: "gup.oscillator-energy-bounded",
        paper: PEDRAM,
        locator: "Abstract; Eqs. (53), (55), (66), (67)",
        quote: "We show that the presence of the maximal momentum results in an upper bound on the energy spectrum of the momentum eigenstates and the harmonic oscillator.",
        method: "Exact lower bound on level k of the paper's own Eq. (53) against the claimed maximum 1/(mβ), at five deformation strengths. The ten printed eigenvalues of Table 2 must be reproduced first. Control: remove the X² term, where the paper's bound on p² is correct.",
        basis: Basis::Exact,
        scope: "Concerns the oscillator only. The bound for momentum eigenstates stands. Low levels and Table 2 are correct.",
        run: oscillator,
    },
    Check {
        id: "gup.black-hole-mass-bounded",
        paper: FINITE_HOLE,
        locator: "Abstract; Eqs. (8), (11), (12), (14)",
        quote: "leads to a finite and discrete mass spectrum, a strict upper bound on the BH mass",
        method: "The same exact bound applied to Eq. (8), under both normalisations the paper uses for the eigenvalue (M² in Eq. (8), 4M² in Eq. (5)). Low levels must agree with Eq. (11). Control: remove the x² term.",
        basis: Basis::Exact,
        scope: "The spectrum is discrete, as claimed, but infinite and unbounded. The limit β ≲ 1e-98, the finite Hilbert space and S_max < π/β all use the refuted bound. Says nothing about whether this quantisation describes black holes.",
        run: black_hole,
    },
    Check {
        id: "gup.black-hole-action-integral",
        paper: FINITE_HOLE,
        locator: "Eqs. (10), (11)",
        quote: "2 ∫_0^{p*} dp/(1-βp²) sqrt(4M²/m_P² - p²) = 2π(n + 1/2) … Evaluating the integral yields M_n² = m_P²/(2β) [1 - sqrt(1 - 2β(n + 1/2))]",
        method: "Evaluate the printed integral on the mass given by Eq. (11). Control: weight (1-βp²) over the full orbit, as in Eq. (63) of 1110.2999.",
        basis: Basis::Numeric,
        scope: "Eq. (11) is the right semiclassical formula for low levels, so this is an error in the printed derivation, not in Eq. (11).",
        run: action_integral,
    },
];

/// First level whose certified lower bound exceeds `limit`, in units β = 1/η.
/// `position` multiplies the X² term.
fn first_level_above(limit: Ratio, beta: Ratio, position: i128) -> Option<i128> {
    (1..20_000)
        .find(|&k| Ratio::new(81, 16) * Ratio::int(k * k) * beta * Ratio::int(position) > limit)
}

/// Level `n` of the oscillator in units where μ = 2E/ħω and β is mħωβ.
pub(super) fn level(n: u32, beta: f64) -> f64 {
    let eta = 1.0 / beta;
    let upper = (0.75 * PI * f64::from(n + 1)).powi(2) + eta * eta;
    let scaled = dirichlet_eigenvalue(
        n,
        (-1.0, 1.0),
        |u| 1.0 - u * u,
        |u| eta * eta * u * u,
        upper,
        3000,
    );
    scaled * beta
}

pub(super) fn semiclassical(n: u32, beta: f64) -> f64 {
    2.0 / beta * (1.0 - (1.0 - 2.0 * beta * (f64::from(n) + 0.5)).sqrt())
}

fn oscillator() -> Trial {
    const TABLE_2: [(f64, f64); 10] = [
        (1.00509, 1e-5),
        (3.02559, 1e-5),
        (5.06704, 1e-5),
        (7.13011, 1e-5),
        (9.21550, 1e-5),
        (11.3240, 1e-4),
        (13.4563, 1e-4),
        (15.6133, 1e-4),
        (17.7958, 1e-4),
        (20.0049, 1e-4),
    ];
    let fidelity = (0..10).all(|n| {
        let (printed, digit) = TABLE_2[n as usize];
        matches_print(level(n, 0.01), printed, digit, 1e-6)
    });
    let strengths = [
        Ratio::new(1, 1000),
        Ratio::new(1, 100),
        Ratio::new(1, 10),
        Ratio::new(1, 2),
        Ratio::int(1),
    ];
    let bounded = |position| {
        strengths
            .iter()
            .all(|&b| first_level_above(Ratio::int(2) / b, b, position).is_none())
    };
    let k = first_level_above(Ratio::int(200), Ratio::new(1, 100), 1).unwrap_or(0);
    Trial {
        fidelity: Some(fidelity),
        holds: Some(bounded(1)),
        control: Some(bounded(0)),
        detail: format!(
            "All ten eigenvalues of Table 2 are reproduced. For its γ = 0.01 the paper allows n <= 49 and 2E/ħω < 200. Exact arithmetic puts level n = {} above 200, and numerically n = 60 lies at {:.1} and n = 100 at {:.1}. For any γ the bound fails once n + 1 > 4√2/(9γ). Eq. (64) needs its turning point inside |p| <= 1/√β, which holds only for n + 1/2 <= 3/(8γ); the claimed maximum comes from continuing it past there.",
            k - 1,
            level(60, 0.01),
            level(100, 0.01)
        ),
    }
}

fn black_hole() -> Trial {
    let beta = 0.01;
    let fidelity = (0..6).all(|n| (level(n, beta) / semiclassical(n, beta) - 1.0).abs() < 3e-3);
    let strengths = [
        Ratio::new(1, 1000),
        Ratio::new(3, 100),
        Ratio::new(1, 4),
        Ratio::int(1),
    ];
    let bounded = |position| {
        strengths.iter().all(|&b| {
            [1, 4].iter().all(|&c| {
                first_level_above(Ratio::int(c) / (Ratio::int(2) * b), b, position).is_none()
            })
        })
    };
    let b = Ratio::new(3, 100);
    let k = first_level_above(Ratio::int(2) / b, b, 1).unwrap_or(0);
    Trial {
        fidelity: Some(fidelity),
        holds: Some(bounded(1)),
        control: Some(bounded(0)),
        detail: format!(
            "Levels 0 to 5 agree with Eq. (11) within 0.3%. For the paper's illustrative β = 0.03, Eq. (12) stops at n = 16; exact arithmetic puts level n = {} above M² = m_P²/(2β), using the 4M² normalisation. For every β the levels of Eq. (8) grow at least as (81/16)(n+1)²β.",
            k - 1
        ),
    }
}

fn action_integral() -> Trial {
    let beta: f64 = 0.03;
    let n = 5.5;
    let rho2 = 2.0 / beta * (1.0 - (1.0 - 2.0 * beta * n).sqrt());
    let rho = rho2.sqrt();
    let action = |orbit: f64, weight: fn(f64) -> f64| {
        orbit
            * simpson(
                |t| rho2 * t.cos().powi(2) * weight(beta * rho2 * t.sin().powi(2)),
                0.0,
                PI / 2.0,
                2000,
            )
            / (2.0 * PI)
    };
    let printed = action(2.0, |x| 1.0 / (1.0 - x));
    let full = action(4.0, |x| 1.0 / (1.0 - x));
    let corrected = action(4.0, |x| 1.0 - x);
    let agrees = |x: f64| (x - n).abs() < 1e-6;
    Trial {
        fidelity: None,
        holds: Some(agrees(printed) || agrees(full)),
        control: Some(agrees(corrected)),
        detail: format!(
            "At β = 0.03, n + 1/2 = 5.5 (2M/m_P = {rho:.3}) the printed integral gives {printed:.3}, or {full:.3} over the full orbit. Weight (1-βp²) over the full orbit gives {corrected:.6}."
        ),
    }
}
