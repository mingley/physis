//! Closed formulas for measured constants.

use crate::tools::matches_print;
use crate::{Basis, Check, Paper, Trial};
use std::f64::consts::PI;

const PAPER: Paper = Paper {
    arxiv: "2506.12859v3",
    title: "Particle Masses from First Principles: A Complete Derivation of the Fermion Spectrum from the Recognition Composition Law",
    published: "preprint",
    why: "Zero-parameter formulas for precisely measured numbers leave no room to hide.",
};

/// Checks in this module.
pub const CHECKS: &[Check] = &[
    Check {
        id: "recognition.alpha-and-muon",
        paper: PAPER,
        locator: "Eqs. (37), (64); Sections 9.8 and 12.2; Table 5",
        quote: "The muon is reproduced to sub-ppm accuracy",
        method: "Evaluate m_e φ^(11 + 1/(4π) - α²) and 4π·11 - w₈ ln φ + 103/(102π⁵), and compare with the paper's stated accuracy and with measurement. Control: drop -α².",
        basis: Basis::Numeric,
        scope: "The arithmetic and the stated accuracy survive. As exact predictions both numbers lie far outside the experimental uncertainty, and the paper reports the α residual itself. Whether the integers are derived or selected was not tested.",
        run: alpha_and_muon,
    },
    Check {
        id: "recognition.tau-row",
        paper: PAPER,
        locator: "Eqs. (38), (42), Table 5",
        quote: "τ 1776.74 1776.86 ~ -7 × 10⁻⁵",
        method: "Evaluate m_μ φ^(6 - 37α/2) from the predicted muon mass.",
        basis: Basis::Numeric,
        scope: "Undecided: the text says the table includes a transport to an anchor scale but gives no formula for it there, so the 0.03 MeV gap may be that step.",
        run: tau_row,
    },
];

const ALPHA_INV: f64 = 137.035999177;
const ALPHA_INV_SIGMA: f64 = 2.1e-8;
const ELECTRON: f64 = 0.51099895069;
const MUON: f64 = 105.6583755;
const MUON_SIGMA: f64 = 2.3e-6;

fn phi() -> f64 {
    0.5 * (1.0 + 5f64.sqrt())
}

fn muon(alpha_squared: f64) -> f64 {
    let a = 1.0 / ALPHA_INV;
    ELECTRON * phi().powf(11.0 + 0.25 / PI - alpha_squared * a * a)
}

fn alpha_inverse() -> f64 {
    let s = 2f64.sqrt();
    let w8 = (348.0 + 210.0 * s - (204.0 + 130.0 * s) * phi()) / 7.0;
    44.0 * PI - w8 * phi().ln() + 103.0 / (102.0 * PI.powi(5))
}

fn alpha_and_muon() -> Trial {
    let sub_ppm = |m: f64| (m / MUON - 1.0).abs() < 1e-6;
    let (m, a) = (muon(1.0), alpha_inverse());
    Trial {
        fidelity: Some(matches_print(a, 137.035, 1e-3, 0.0)),
        holds: Some(sub_ppm(m)),
        control: Some(sub_ppm(muon(0.0))),
        detail: format!(
            "Muon: {m:.6} MeV, {:.2} ppm from the measured value, which is {:.0} standard deviations. α⁻¹: {a:.6}, {:.1} ppm from CODATA 2022, which is {:.0} standard deviations.",
            (m / MUON - 1.0) * 1e6,
            (m - MUON).abs() / MUON_SIGMA,
            (a / ALPHA_INV - 1.0) * 1e6,
            (a - ALPHA_INV).abs() / ALPHA_INV_SIGMA
        ),
    }
}

fn tau_row() -> Trial {
    let tau = muon(1.0) * phi().powf(6.0 - 18.5 / ALPHA_INV);
    Trial {
        fidelity: None,
        holds: None,
        control: None,
        detail: format!("The formulas give {tau:.2} MeV; the table prints 1776.74."),
    }
}
