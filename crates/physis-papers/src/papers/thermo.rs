//! First-law and heat-capacity checks. Units G = c = ħ = k_B = l_P = 1.

use crate::tools::{matches_print, vanishes, Jet, StaticMetric};
use crate::{Basis, Check, Paper, Trial};
use physis_numeric::Ratio;
use std::f64::consts::PI;

const GUP_SHADOW: Paper = Paper {
    arxiv: "2606.06548v1",
    title: "GUP-corrected black holes: Thermodynamic properties, evaporation time and shadow constraint from EHT Observations of M87* and Sgr A*",
    published: "arXiv lists doi:10.1140/epjp/s13360-024-05561-w; that version was not compared",
    why: "Chains temperature, entropy, heat capacity, lifetime and an observational bound, so each link can be tested.",
};

const EGB: Paper = Paper {
    arxiv: "2507.10092v2",
    title: "Thermodynamics of Einstein-Gauss-Bonnet Black Holes under the Generalized Uncertainty Principle",
    published: "preprint",
    why: "Draws a structural conclusion from one limit of a closed formula.",
};

const GEVAG: Paper = Paper {
    arxiv: "2604.01286v1",
    title: "Corrected Hawking Temperature and Final State of Black Hole Evaporation Under GEVAG Framework",
    published: "preprint",
    why: "The result is an exact cancellation, which is easy to break if wrong.",
};

const SIMPSON_VISSER: Paper = Paper {
    arxiv: "2609.17588v1",
    title: "First-Law Entropy and a Degenerate Extremal Remnant in a Minimal-Length Simpson-Visser-Type Regular Black Hole",
    published: "preprint, marked as an Eur. Phys. J. C manuscript",
    why: "Claims an entropy that departs from the area law and must satisfy the first law exactly.",
};

/// Checks in this module.
pub const CHECKS: &[Check] = &[
    Check {
        id: "gup-shadow.heat-capacity",
        paper: GUP_SHADOW,
        locator: "Eqs. (17), (26), (27), (28)",
        quote: "C_GUP = -16πM² , the result is completely consistent with the heat capacity of the semiclassical Schwarzschild black hole",
        method: "T (dS/dM)/(dT/dM) from the paper's Eqs. (17) and (26), with its calibration 2γ₁ = ln 2, against Eq. (28) as an exact identity in M at three (α, β). Control: Eq. (28) with 8π in place of 16π.",
        basis: Basis::Exact,
        scope: "The dependence on α, β and M in Eq. (28) is right; the overall factor is not. The normalisation of T cancels, so this does not depend on the next check.",
        run: heat_capacity,
    },
    Check {
        id: "gup-shadow.hawking-limit",
        paper: GUP_SHADOW,
        locator: "Eqs. (2), (16), (17), (26)",
        quote: "If the GUP parameters α and β tend to zero, the modified temperature reduces to the stationary black hole Hawking temperature",
        method: "First law dM = T dS with Eqs. (17) and (26) at α = β = 0, exact in M. Control: T = κ/(2π).",
        basis: Basis::Exact,
        scope: "Eq. (2) uses κ/(4π), half the Hawking temperature. The lifetime prefactor η inherits it.",
        run: hawking_limit,
    },
    Check {
        id: "gup-shadow.lifetime-table",
        paper: GUP_SHADOW,
        locator: "Eqs. (33), (37), Table II",
        quote: "TABLE II: The lifetime of the black hole for different amounts of α and β",
        method: "Integrate Eq. (33) to first order in α and β, with M_GUP from Eq. (19), and compare with the five printed rows. Control: treat dM_GUP as dM.",
        basis: Basis::Numeric,
        scope: "The table integrates to zero mass, not to the remnant mass the text describes. At M_i = 1 the remnant changes the rows by up to about 1e-3, more than the printed precision.",
        run: lifetime,
    },
    Check {
        id: "gup-shadow.eht-bounds-alpha",
        paper: GUP_SHADOW,
        locator: "Eqs. (19), (20b), (38), Table V",
        quote: "we constrained the spacetime parameter α using data from the EHT for both M87* and Sgr A*",
        method: "Shadow radius of the paper's metric divided by the mass read off the same metric at large radius, for α from 0 to 1.3. Control: a metric with an α/r² term.",
        basis: Basis::Numeric,
        scope: "Assumes that the mass in the EHT comparison is the one orbiting stars or gas respond to. The paper's bound needs a separate measurement of the bare M, which it does not describe.",
        run: eht,
    },
    Check {
        id: "egb.correction-vanishes-without-gauss-bonnet",
        paper: EGB,
        locator: "Text after Eq. (24); Discussion",
        quote: "in the limit α → 0 the second term vanishes, indicating the entropy is modified only at O(β⁴)",
        method: "Coefficient of β² in dS/dr, computed from the paper's temperature and mass at small β, in the limit α → 0. It must first match the derivative of Eq. (24) at α = 1/2. Control: the limit α → ∞, where the term does vanish.",
        basis: Basis::Numeric,
        scope: "Eq. (24) is correct. The sentence read from it, and the Discussion statement that the correction is purely due to the Gauss-Bonnet term, are not. Ref. [24] (1501.01482v2, Eq. (26)) has no β² term because it writes S as a function of T; the β² term appears when S is written in r₊ or the area, as here.",
        run: gauss_bonnet,
    },
    Check {
        id: "gevag.zero-temperature-at-minimum-mass",
        paper: GEVAG,
        locator: "Eqs. (12), (18) to (21)",
        quote: "driving the Hawking temperature to zero as the black hole approaches a minimum mass",
        method: "Exact: the temperature at the minimum of M(r), and dE = T dS for the energy of Eq. (21), as identities. Control: the first temperature term alone.",
        basis: Basis::Exact,
        scope: "Internal consistency only. It does not test the assumption that G_eff extends off the horizon.",
        run: gevag,
    },
    Check {
        id: "simpson-visser.first-law-entropy",
        paper: SIMPSON_VISSER,
        locator: "Abstract",
        quote: "Direct integration of the first law gives S = π [r_h R_h + ℓ² ln((r_h + R_h)/ℓ)]",
        method: "Exact identity dM = T dS on the rational parametrisation r = t²-1, ℓ = 2t, R = t²+1, and the sign change of dT/dr at M = ℓ/√2. Control: the area law S = πR².",
        basis: Basis::Exact,
        scope: "Checks the entropy and the Davies point. The geometrothermodynamic curvature and mode stability were not checked.",
        run: simpson_visser,
    },
];

/// Eq. (17) times 16π, and its M-derivative.
fn temperature(m: Ratio, a: Ratio, b: Ratio) -> (Ratio, Ratio) {
    let i = Ratio::int;
    (
        (i(1) - a / (i(8) * m) + b / (i(64) * m * m)) / m,
        i(0) - (i(64) * m * m - i(16) * a * m + i(3) * b) / (i(64) * m.pow(4)),
    )
}

/// `dS/dM / π` from Eq. (26) with `2γ₁ = ln 2` and `r0 = 2M`.
fn entropy_slope(m: Ratio, a: Ratio, b: Ratio) -> Ratio {
    let i = Ratio::int;
    (i(64) * m + i(3) * a * b / (i(16) * m * m) + i(8) * a - b / m) / i(8)
}

fn heat_capacity() -> Trial {
    let i = Ratio::int;
    let points = [
        (i(0), i(0)),
        (Ratio::new(1, 2), Ratio::new(1, 100)),
        (Ratio::new(3, 10), Ratio::new(1, 50)),
    ];
    let agrees = |front: i128| {
        points.iter().all(|&(a, b)| {
            vanishes(12, |m| {
                let (t, dt) = temperature(m, a, b);
                let derived = t * entropy_slope(m, a, b) / dt;
                let bracket = b / (i(64) * m * m) - a / (i(8) * m) + i(1);
                let printed = i(0)
                    - i(front) * m.pow(3) * bracket * i(8) * entropy_slope(m, a, b)
                        / (i(3) * b + i(64) * m * m - i(16) * a * m);
                derived - printed
            })
        })
    };
    Trial {
        fidelity: None,
        holds: Some(agrees(16)),
        control: Some(agrees(8)),
        detail: "Eq. (28) is exactly twice the value that follows from Eqs. (17), (26) and (27), for all M. With S = πr₀² and T ∝ 1/M the uncorrected value is -8πM², the standard Schwarzschild result, not -16πM².".into(),
    }
}

fn hawking_limit() -> Trial {
    let zero = Ratio::int(0);
    let first_law = |front: i128| {
        vanishes(4, |m| {
            temperature(m, zero, zero).0 * entropy_slope(m, zero, zero) / Ratio::int(front)
                - Ratio::int(1)
        })
    };
    Trial {
        fidelity: None,
        holds: Some(first_law(16)),
        control: Some(first_law(8)),
        detail: "At α = β = 0 Eq. (17) gives T = 1/(16πM) and Eq. (26) gives S = 4πM², so T dS = dM/2. The Hawking temperature is 1/(8πM).".into(),
    }
}

fn lifetime() -> Trial {
    const TABLE_II: [(f64, f64, f64); 5] = [
        (0.0, 0.0, 0.333333),
        (0.5, 0.01, 0.395677),
        (0.6, 0.02, 0.408021),
        (0.7, 0.03, 0.420365),
        (0.8, 0.04, 0.432708),
    ];
    // ∫ M² [1 + α/(4M) - β/(32M²)] (1 + jacobian β/(64M²)) dM, first order.
    let time = |a: f64, b: f64, jacobian: f64| 1.0 / 3.0 + a / 8.0 - b / 32.0 + jacobian * b / 64.0;
    let rows = |jacobian: f64| {
        TABLE_II
            .iter()
            .all(|&(a, b, t)| matches_print(time(a, b, jacobian), t, 1e-6, 5e-7))
    };
    Trial {
        fidelity: None,
        holds: Some(rows(1.0)),
        control: Some(rows(0.0)),
        detail: "All five rows are reproduced. Leaving out dM_GUP/dM = 1 + β/(64M²) looks like a factor-of-two error in β, but the paper includes it.".into(),
    }
}

fn eht() -> Trial {
    let ratio = |alpha: f64, inverse_square: bool| {
        let metric = StaticMetric {
            f: move |r: Jet| {
                if inverse_square {
                    Jet::c(1.0) - Jet::c(2.0) / r + Jet::c(0.5 * alpha) / (r * r)
                } else {
                    let m = 1.0 + alpha / 8.0 - 0.1 / 64.0;
                    Jet::c(1.0) - Jet::c(2.0 * m) / r
                }
            },
            rho: |r: Jet| r,
        };
        let far = 1e7;
        let mass = 0.5 * far * (1.0 - (metric.f)(Jet::var(far)).v);
        metric.shadow(60.0).map(|s| s / mass)
    };
    let varies = |inverse_square| {
        let values: Option<Vec<f64>> = [0.0, 0.05, 0.57, 1.3]
            .iter()
            .map(|&a| ratio(a, inverse_square))
            .collect();
        values.map(|v| v.iter().any(|x| (x - v[0]).abs() > 1e-4))
    };
    Trial {
        fidelity: Some(
            // Table III, α = 0.5, β = 0.1: b_c = 5.51279 at bare M = 1.
            ratio(0.5, false)
                .is_some_and(|x| matches_print(x * (1.0 + 0.0625 - 0.0015625), 5.51279, 1e-5, 1e-5)),
        ),
        holds: varies(false),
        control: varies(true),
        detail: "The metric is Schwarzschild with mass M_GUP, so the ratio is 3√3 for every α and β. The printed upper limits (0.05 at 1σ and 0.57 at 2σ for Sgr A*, 1.30 for M87*) come from dividing by the bare M, which no orbit measures.".into(),
    }
}

/// Coefficient of β² in dS/dr for the 5D Gauss–Bonnet hole.
fn beta2_slope(r: f64, alpha: f64) -> f64 {
    let slope = |b2: f64| {
        // r + 2α/r = (1/T + β²T)/(2π); smaller root for T.
        let s = 2.0 * PI * (r + 2.0 * alpha / r);
        let t = 2.0 / (s + (s * s - 4.0 * b2).sqrt());
        0.75 * PI * r / t
    };
    let b2 = 1e-4;
    (slope(b2) - slope(0.0)) / b2
}

fn gauss_bonnet() -> Trial {
    let r = 2.0;
    let eq24 = |alpha: f64| -0.375 * r * r / (r * r + 2.0 * alpha);
    let vanishes_at = |alpha: f64| beta2_slope(r, alpha).abs() < 1e-3;
    Trial {
        fidelity: Some((beta2_slope(r, 0.5) - eq24(0.5)).abs() < 1e-5),
        holds: Some(vanishes_at(1e-9)),
        control: Some(vanishes_at(1e5)),
        detail: format!(
            "At α → 0 the β² coefficient of dS/dr is {:.5}, that is -3/8. Eq. (24) itself tends to -(3/8) r₊ β², because sqrt(2α/r₊²) arctan(…) → 0 leaves 1 inside the bracket. The Gauss-Bonnet term reduces the β² correction; it does not cause it. A later paper, 2609.14096v3, Eq. (52), independently finds -(3/8) r₊ for this limit.",
            beta2_slope(r, 1e-9)
        ),
    }
}

fn gevag() -> Trial {
    // c1 = 4πk², G = 1: M = (r + k²/r)/2, so r = k at the minimum.
    let i = Ratio::int;
    let k = Ratio::new(3, 2);
    let u = |r: Ratio| i(1) + k * k / (r * r);
    // 4πT, with and without the G_eff' term.
    let full = |r: Ratio| i(1) / r - i(2) * k * k / (r * r * r * u(r));
    let first = |r: Ratio| i(1) / r;
    let mass_slope = |r: Ratio| (i(1) - k * k / (r * r)) / i(2);
    let consistent = |t: &dyn Fn(Ratio) -> Ratio| {
        t(k).is_zero() && vanishes(10, |r| t(r) / i(4) * i(2) * r * u(r) - mass_slope(r))
    };
    Trial {
        fidelity: None,
        holds: Some(consistent(&full)),
        control: Some(consistent(&first)),
        detail: "T vanishes exactly at the minimum mass and dE = T dS holds identically. The energy of Eq. (21) equals M for this entropy, and Eq. (25) with M = r_h f'(A)/(2G) gives E = M for every f, not only in the GR case the paper mentions.".into(),
    }
}

fn simpson_visser() -> Trial {
    let i = Ratio::int;
    let point = |t: Ratio| {
        let t2 = (t + i(1)) * (t + i(1));
        (t2 - i(1), i(2) * (t + i(1)), t2 + i(1))
    };
    let first_law = |area: bool| {
        vanishes(16, |t| {
            let (r, l, big) = point(t);
            let slope = if area {
                i(2) * r
            } else {
                big + (r * r + l * l) / big
            };
            r / (i(4) * big * big) * slope - r / (i(2) * big)
        })
    };
    // dT/dr ∝ R² - 2r² = ℓ² - r².
    let turn = |r: Ratio, l: Ratio| l * l - r * r;
    let davies = turn(i(1), i(1)).is_zero()
        && turn(Ratio::new(99, 100), i(1)) > i(0)
        && turn(Ratio::new(101, 100), i(1)) < i(0);
    Trial {
        fidelity: Some(davies),
        holds: Some(first_law(false)),
        control: Some(first_law(true)),
        detail: "The first law holds identically with T = r/(4πR²) and M = R/2. dT/dr changes sign at r_h = ℓ, which is M = ℓ/√2 as printed. The area law fails the same test.".into(),
    }
}
