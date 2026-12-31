//! Orbits, shadows and disks of regular black holes.

use crate::tools::{matches_print, Jet, StaticMetric};
use crate::{Basis, Check, Paper, Trial};
use std::f64::consts::PI;

const DARK_MATTER: Paper = Paper {
    arxiv: "2605.04923v1",
    title: "Hawking Temperature, Sparsity and Energy Emission Rate of Regular Black Holes Supported by Primordial Dark Matter",
    published: "preprint",
    why: "Prints a numerical table and a claim about all frequencies.",
};

const PHANTOM: Paper = Paper {
    arxiv: "2606.31710v1",
    title: "Eikonal Ringing, Shadows, Lensing, Grey-Body Factors, and Binding Energy of Asymptotically Flat Regular Black Holes in Phantom Dirac-Born-Infeld Gravity",
    published: "Int. J. Gravit. Theor. Phys. 2 (2026) 3",
    why: "Same metric as 2605.04923, treated independently, with exact identities.",
};

const QUASI: Paper = Paper {
    arxiv: "2603.24212v1",
    title: "Thermodynamic, Optical, and Orbital Signatures of Regular Asymptotically Flat Black Holes in Quasi-Topological Gravity",
    published: "preprint",
    why: "Two tables of disk numbers, 50 entries, recomputable from one metric.",
};

/// Checks in this module.
pub const CHECKS: &[Check] = &[
    Check {
        id: "dark-matter-hole.shadow-table",
        paper: DARK_MATTER,
        locator: "Eqs. (3), (15), (44), Table I",
        quote: "TABLE I. The shadow radius has been tabulated numerically for a regular black hole with PDM.",
        method: "Photon sphere and shadow from Eq. (3), and the closed temperature formula Eq. (15) against f'(r_h)/(4π). Control: areal radius ρ = r.",
        basis: Basis::Numeric,
        scope: "Five shadow values and five temperatures.",
        run: shadow_table,
    },
    Check {
        id: "dark-matter-hole.emission-suppressed",
        paper: DARK_MATTER,
        locator: "Abstract; Fig. 7 caption",
        quote: "The PDM regularity scale suppresses the emission rate relative to the Schwarzschild case.",
        method: "Ratio of Eq. (54) to its Schwarzschild value over 0 < ωM <= 0.4 for the four plotted α, with the shadow cross-section of panel (b). Table I must be reproduced first. Control: the horizon cross-section of panel (a).",
        basis: Basis::Numeric,
        scope: "The claim holds for panel (a), near the peak, and for the total power. It fails at low frequency in panel (b), where the shadow grows faster than the temperature falls.",
        run: emission,
    },
    Check {
        id: "phantom-dbi.null-and-timelike-orbits",
        paper: PHANTOM,
        locator: "Eqs. (13), (16), (26), (38); Section 6",
        quote: "one finds an exact photon orbit at r = 3M and an exact identity Ω_ph = λ_ph",
        method: "Photon orbit, Ω and λ for four core sizes, the printed ISCO efficiencies 0.0522, 0.0430 and 0.0366, and the small-u series. Control: areal radius ρ = r.",
        basis: Basis::Numeric,
        scope: "Grey-body factors and strong lensing were not checked.",
        run: phantom,
    },
    Check {
        id: "quasi-topological.disk-tables",
        paper: QUASI,
        locator: "Tables 1 and 2",
        quote: "Quantitatively, for (µ, ν) = (3, 2) and β : 0 → 0.36, the efficiency increases η : 0.05719 → 0.06653",
        method: "ISCO, efficiency, luminosity ratio, flux peak and peak flux recomputed for all ten rows. Control: β raised by 0.02.",
        basis: Basis::Numeric,
        scope: "The tables. The derivation of the metric from the action was not checked.",
        run: disk_tables,
    },
];

/// Metric shared by 2605.04923 and 2606.31710, with M = 1.
fn core(a: f64, areal: bool) -> StaticMetric<impl Fn(Jet) -> Jet, impl Fn(Jet) -> Jet> {
    let c = Jet::c;
    StaticMetric {
        f: move |r: Jet| {
            let y = r / c(a);
            c(1.0) + c(3.0 / a) * (y - (c(1.0) + y * y) * (c(1.0) / y).atan())
        },
        rho: move |r: Jet| {
            if areal {
                (r * r + c(a * a)).powf(0.5)
            } else {
                r
            }
        },
    }
}

const TABLE_I: [(f64, f64); 5] = [
    (0.4, 5.22374),
    (0.8, 5.30499),
    (1.2, 5.43582),
    (1.6, 5.61041),
    (2.0, 5.82232),
];

fn table_i(areal: bool) -> bool {
    TABLE_I.iter().all(|&(a, printed)| {
        core(a, areal)
            .shadow(40.0)
            .is_some_and(|s| matches_print(s, printed, 1e-5, 1e-6))
    })
}

fn shadow_table() -> Trial {
    let temperatures = TABLE_I.iter().all(|&(a, _)| {
        let m = core(a, true);
        let (Some(h), Some(t)) = (m.horizon(40.0), m.temperature(40.0)) else {
            return false;
        };
        let x = h / a;
        let at = (1.0 / x).atan();
        let closed = (1.0 - x * at) / ((1.0 + x * x) * at - x) / (2.0 * PI * a);
        (closed / t - 1.0).abs() < 1e-8
    });
    Trial {
        fidelity: None,
        holds: Some(table_i(true) && temperatures),
        control: Some(table_i(false)),
        detail: "All five shadow radii match to the last printed digit, and Eq. (15) equals the surface gravity over 2π.".into(),
    }
}

fn emission() -> Trial {
    let ratio = |a: f64, w: f64, shadow: bool| -> Option<f64> {
        let m = core(a, true);
        let t = m.temperature(40.0)?;
        let (size, reference) = if shadow {
            (m.shadow(40.0)?, 27f64.sqrt())
        } else {
            (m.horizon(40.0)?, 2.0)
        };
        let planck = |t: f64| 1.0 / (w / t).exp_m1();
        Some((size / reference).powi(2) * planck(t) / planck(1.0 / (8.0 * PI)))
    };
    let suppressed = |shadow: bool| {
        [0.4, 0.8, 1.2, 1.6]
            .iter()
            .flat_map(|&a| (1..=80).map(move |i| (a, 0.005 * f64::from(i))))
            .map(|(a, w)| ratio(a, w, shadow).map(|x| x <= 1.0))
            .try_fold(true, |all, x| x.map(|x| all && x))
    };
    let crossing = (1..=4000)
        .map(|i| 1e-4 * f64::from(i))
        .find(|&w| ratio(1.6, w, true).is_some_and(|x| x < 1.0))
        .unwrap_or(f64::NAN);
    Trial {
        fidelity: Some(table_i(true)),
        holds: suppressed(true),
        control: suppressed(false),
        detail: format!(
            "At α/M = 1.6 and ωM = 0.005 the panel (b) rate is {:.3} times the Schwarzschild rate, and it stays above 1 up to ωM = {crossing:.3}. At small ω the ratio tends to (R_sh² T)/(R_sh² T)_Schw ≈ 1 + α²/(60M²).",
            ratio(1.6, 0.005, true).unwrap_or(f64::NAN)
        ),
    }
}

fn phantom() -> Trial {
    let test = |areal: bool| {
        let orbits = [0.1, 0.5, 1.0, 1.4].iter().all(|&u| {
            let m = core(3.0 * u, areal);
            let (Some(p), Some((w, l))) = (m.photon_sphere(40.0), m.null_orbit(40.0)) else {
                return false;
            };
            (p - 3.0).abs() < 1e-8 && (w / l - 1.0).abs() < 1e-7
        });
        let binding = [(0.5, 0.0522), (1.0, 0.0430), (1.4, 0.0366)]
            .iter()
            .all(|&(u, printed)| {
                let m = core(3.0 * u, areal);
                m.isco(60.0)
                    .is_some_and(|r| matches_print(1.0 - m.circular(r).0, printed, 1e-4, 1e-6))
            });
        let u = 0.05f64;
        let m = core(3.0 * u, areal);
        let shadow = 27f64.sqrt() * (1.0 + 0.3 * u * u - 111.0 / 1400.0 * u.powi(4));
        let isco = 6.0 * (1.0 + 0.35 * u * u);
        let series = m.shadow(40.0).is_some_and(|s| (s - shadow).abs() < 1e-6)
            && m.isco(60.0).is_some_and(|r| (r - isco).abs() < 1e-4);
        orbits && binding && series
    };
    Trial {
        fidelity: None,
        holds: Some(test(true)),
        control: Some(test(false)),
        detail: "The photon orbit is at 3M and Ω = λ to 1e-7 for u = 0.1, 0.5, 1.0, 1.4. The three efficiencies and both series are reproduced.".into(),
    }
}

/// μ, ν, β, then ISCO, η, luminosity ratio, peak radius, peak flux and its last digit.
type Row = (f64, f64, f64, f64, f64, f64, f64, f64, f64);

const DISKS: [Row; 10] = [
    (3.0, 2.0, 0.00, 3.000, 0.05719, 1.000, 4.775, 6.88e-4, 1e-6),
    (3.0, 2.0, 0.10, 2.968, 0.05773, 1.009, 4.725, 7.08e-4, 1e-6),
    (3.0, 2.0, 0.20, 2.867, 0.05946, 1.040, 4.570, 7.80e-4, 1e-6),
    (3.0, 2.0, 0.30, 2.679, 0.06296, 1.101, 4.278, 9.39e-4, 1e-6),
    (3.0, 2.0, 0.36, 2.504, 0.06653, 1.163, 4.009, 1.12e-3, 1e-5),
    (3.0, 1.0, 0.10, 2.002, 0.08203, 1.434, 3.199, 2.17e-3, 1e-5),
    (3.0, 2.0, 0.10, 2.968, 0.05773, 1.009, 4.725, 7.08e-4, 1e-6),
    (3.0, 3.0, 0.10, 2.999, 0.05721, 1.000, 4.773, 6.88e-4, 1e-6),
    (3.0, 4.0, 0.10, 3.000, 0.05719, 1.000, 4.774, 6.88e-4, 1e-6),
    (3.0, 6.0, 0.10, 3.000, 0.05719, 1.000, 4.775, 6.88e-4, 1e-6),
];

fn disk_tables() -> Trial {
    let schwarzschild = 1.0 - (8f64 / 9.0).sqrt();
    let rows = |shift: f64| {
        DISKS
            .iter()
            .filter(|&&(mu, nu, beta, isco, eta, lum, peak, flux, digit)| {
                let b = beta + shift;
                let metric = StaticMetric {
                    f: move |x: Jet| {
                        let core = x.powf(nu) + Jet::c(b.powf(nu));
                        Jet::c(1.0) - x.powf(mu - 1.0) * core.powf(-mu / nu)
                    },
                    rho: |x: Jet| x,
                };
                metric.disk(20.0, 8.0).is_some_and(|d| {
                    matches_print(d.isco, isco, 1e-3, 1e-6)
                        && matches_print(d.efficiency, eta, 1e-5, 1e-7)
                        && matches_print(d.efficiency / schwarzschild, lum, 1e-3, 1e-6)
                        && matches_print(d.peak, peak, 1e-3, 1.5e-3)
                        && matches_print(d.flux, flux, digit, 1e-8)
                })
            })
            .count()
    };
    let matched = rows(0.0);
    Trial {
        fidelity: None,
        holds: Some(matched == DISKS.len()),
        control: Some(rows(0.02) == DISKS.len()),
        detail: format!(
            "{matched} of 10 rows are reproduced to the printed digits; the flux-peak radius is allowed 0.0015 for its grid."
        ),
    }
}
