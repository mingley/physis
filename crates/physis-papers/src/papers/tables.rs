//! Metrics whose papers print tables of horizons, orbits and shadows.

use crate::tools::{matches_print, outer_root, Jet, StaticMetric};
use crate::{Basis, Check, Paper, Trial};
use physis_numeric::Ratio;
use std::f64::consts::PI;

const LOOP: Paper = Paper {
    arxiv: "2608.28186v1",
    title: "Photon Spheres and Shadows of Covariant Loop Quantum Black Holes in the general μ-scheme",
    published: "preprint",
    why: "Two explicit metrics, 30 printed orbit and shadow values, two closed-form critical curves and a comparison between columns.",
};

const DYONIC: Paper = Paper {
    arxiv: "2610.10866v1",
    title: "Observational Signatures of Dyonic Black Holes in Non-Linear Electrodynamics",
    published: "preprint",
    why: "Attributes orbit changes to nonlinear electrodynamics; the matching Maxwell holes can be computed.",
};

const KING: Paper = Paper {
    arxiv: "2607.08792v4",
    title: "Revisiting Black Hole Embedded in King Dark Matter Halo",
    published: "Phys. Dark Univ. 55 (2027) 102549",
    why: "Says it corrects an earlier inconsistent solution, so its own consistency is worth testing.",
};

/// Checks in this module.
pub const CHECKS: &[Check] = &[
    Check {
        id: "loop.orbit-tables",
        paper: LOOP,
        locator: "Tables I and II",
        quote: "photon-sphere radius r_ph and shadow radius R_sh as functions of s for fixed ξ",
        method: "Find the photon sphere and shadow of Eqs. (6) and (7) for every printed row. Control: move ξ from 0.3 to 0.35.",
        basis: Basis::Numeric,
        scope: "Allows one unit in the last printed digit, which four entries need.",
        run: loop_tables,
    },
    Check {
        id: "loop.critical-curves",
        paper: LOOP,
        locator: "Eqs. (12), (31)",
        quote: "ξ_c^h/M = (2s+1)^(s+1/2) / [2(s+1)^(s+1)] … ξ_c^PS/M = 3^(s+1) (2s+1)^(s+1/2) / [2^(s+2) (s+1)^(s+1) sqrt(s+2)]",
        method: "Test that the horizon and the photon sphere exist just below each curve and not just above it, for s = 0, 0.5, 1, 2. Control: swap the two curves.",
        basis: Basis::Numeric,
        scope: "Brackets each curve within 0.1 percent.",
        run: loop_curves,
    },
    Check {
        id: "loop.weakest-bound",
        paper: LOOP,
        locator: "Caption of Table III; Sec. III E 1",
        quote: "BH-I constraints are weakest at s = 1 (exact cancellation), whereas BH-II constraints are strongest at small s (slow decay) and weaken monotonically with s.",
        method: "Find the ξ at which the BH-I shadow shrinks by 7 percent for the four values of s in Table III. The four must agree with the printed bounds within 8 percent. Control: name s = 2 as the weakest.",
        basis: Basis::Numeric,
        scope: "The numbers in Table III are right and contradict the caption. The cancellation at s = 1 fixes the photon-sphere radius, not the shadow.",
        run: loop_weakest,
    },
    Check {
        id: "loop.correction-grows-with-s",
        paper: LOOP,
        locator: "Eq. (38) and the sentence after it",
        quote: "r_ph/M = 3 - 4(s+2) 3^(-2s-1) η + O(η²), where the correction is always negative and grows in magnitude with s through the prefactor (s+2)",
        method: "Evaluate the printed coefficient at s = 0, 1, 2, 3. Control: leave out the power of 3.",
        basis: Basis::Exact,
        scope: "The formula is right; the sentence about it is not. The correction shrinks for every s >= 0, as Table II shows.",
        run: loop_growth,
    },
    Check {
        id: "dyonic.orbit-tables",
        paper: DYONIC,
        locator: "Tables II, III, IV and VI",
        quote: "Locations of the event horizons and the ISCOs … Radiative efficiency … Photon sphere radius and shadow radius",
        method: "Recompute horizon, innermost stable orbit, efficiency, photon sphere and shadow for Reissner-Nordström and Magnetic 2. Control: charge 0.8 for Reissner-Nordström.",
        basis: Basis::Numeric,
        scope: "The Reissner-Nordström rows match q = 0.6, as in Table I and the figures. Tables III, IV, V and VI label them q = 0.8, which does not match. Rows that need the cubic of Eq. (3) or a cosmological constant were not recomputed.",
        run: dyonic_tables,
    },
    Check {
        id: "dyonic.nled-shrinks-isco",
        paper: DYONIC,
        locator: "Abstract; Tables II and III",
        quote: "It is found that modifications of NLED lead to a shrinkage of the ISCO radius, resulting in … an increase in the local effective temperature in comparison with the standard Schwarzschild and Reissner-Nordström solutions.",
        method: "Compare each hole with a Maxwell hole of the same charges: Magnetic 2 with p = 0.8, and the printed NLED 1 value with q = 0.8, p = 0.1. Control: reverse the sign of the coupling a.",
        basis: Basis::Numeric,
        scope: "The paper compares holes of different charge. At equal charge the magnetic correction moves the orbit slightly outward, and NLED 1 agrees with Reissner-Nordström in all printed digits of ISCO, photon sphere and shadow. NLED 2 and the AdS models were not tested.",
        run: nled_isco,
    },
    Check {
        id: "king.horizon-and-photon-sphere",
        paper: KING,
        locator: "Eqs. (3), (14); text above Fig. 2",
        quote: "the red dashed curve denotes the event horizon at r = 2.293 … the unstable circular photon orbit, represented by the yellow circle at r = 3.473",
        method: "Check that Eq. (14) returns the density of Eq. (3) through G^t_t, then find both radii at r_s = 2, ρ₀ = 0.0179, r₀ = 1. Control: flip the sign of the halo term.",
        basis: Basis::Numeric,
        scope: "Covers the metric and one parameter set, not the quasinormal modes or thermodynamics.",
        run: king,
    },
];

fn one() -> Jet {
    Jet::c(1.0)
}

/// Photon sphere and shadow of BH-I (`second = false`) or BH-II.
fn loop_orbit(second: bool, xi: f64, s: f64) -> Option<(f64, f64)> {
    let m = StaticMetric {
        f: move |r: Jet| {
            let base = one() - Jet::c(2.0) / r;
            if second {
                base + Jet::c(4.0 * xi * xi) * r.powf(-2.0 * s - 2.0)
            } else {
                base + Jet::c(xi * xi) * r.powf(-2.0 * s) * base * base
            }
        },
        rho: |r| r,
    };
    Some((m.photon_sphere(20.0)?, m.shadow(20.0)?))
}

fn loop_tables() -> Trial {
    const ROWS: [(bool, f64, f64, f64, f64); 18] = [
        (false, 0.3, 0.75, 3.001, 5.181),
        (false, 0.3, 1.0, 3.000, 5.188),
        (false, 0.3, 1.5, 2.999, 5.193),
        (false, 0.3, 2.0, 3.000, 5.195),
        (false, 1.0, 0.75, 3.014, 5.037),
        (false, 1.0, 1.0, 3.000, 5.103),
        (false, 1.0, 1.5, 2.994, 5.164),
        (false, 1.0, 2.0, 2.996, 5.186),
        (true, 0.3, 0.0, 2.737, 4.859),
        (true, 0.3, 0.25, 2.830, 5.003),
        (true, 0.3, 0.5, 2.892, 5.086),
        (true, 0.3, 0.75, 2.933, 5.134),
        (true, 0.3, 1.0, 2.958, 5.160),
        (true, 0.3, 1.5, 2.984, 5.184),
        (true, 0.3, 2.0, 2.994, 5.192),
        (true, 0.8, 1.0, 2.520, 4.851),
        (true, 0.8, 1.5, 2.867, 5.103),
        (true, 0.8, 2.0, 2.955, 5.167),
    ];
    let ok = |shift: f64| {
        ROWS.iter().all(|&(second, xi, s, orbit, shadow)| {
            let xi = if xi == 0.3 { xi + shift } else { xi };
            loop_orbit(second, xi, s).is_some_and(|(r, b)| {
                matches_print(r, orbit, 2e-3, 0.0) && matches_print(b, shadow, 2e-3, 0.0)
            })
        })
    };
    let absent = [0.0, 0.25, 0.5, 0.75]
        .iter()
        .all(|&s| loop_orbit(true, 0.8, s).is_none());
    Trial {
        fidelity: None,
        holds: Some(ok(0.0) && absent),
        control: Some(ok(0.05)),
        detail:
            "All 18 rows agree, and the four dashes in Table II are cases with no photon sphere."
                .into(),
    }
}

fn loop_curves() -> Trial {
    let horizon = |s: f64| (2.0 * s + 1.0).powf(s + 0.5) / (2.0 * (s + 1.0).powf(s + 1.0));
    let sphere = |s: f64| {
        3f64.powf(s + 1.0) * (2.0 * s + 1.0).powf(s + 0.5)
            / (2f64.powf(s + 2.0) * (s + 1.0).powf(s + 1.0) * (s + 2.0).sqrt())
    };
    let lapse = |xi: f64, s: f64, r: f64| 1.0 - 2.0 / r + 4.0 * xi * xi * r.powf(-2.0 * s - 2.0);
    // Minima of the two conditions are at known radii, so test the sign there.
    let has_horizon = |xi: f64, s: f64| lapse(xi, s, (2.0 * s + 1.0) / (s + 1.0)) < 0.0;
    let has_sphere = |xi: f64, s: f64| loop_orbit(true, xi, s).is_some();
    let brackets = |curve: &dyn Fn(f64) -> f64, exists: &dyn Fn(f64, f64) -> bool| {
        [0.0, 0.5, 1.0, 2.0]
            .iter()
            .all(|&s| exists(0.999 * curve(s), s) && !exists(1.001 * curve(s), s))
    };
    Trial {
        fidelity: None,
        holds: Some(brackets(&horizon, &has_horizon) && brackets(&sphere, &has_sphere)),
        control: Some(brackets(&sphere, &has_horizon) && brackets(&horizon, &has_sphere)),
        detail: format!(
            "At s = 1 the curves are at {:.4} and {:.4}; the paper quotes 0.650 and 0.844.",
            horizon(1.0),
            sphere(1.0)
        ),
    }
}

fn loop_weakest() -> Trial {
    let s = [0.55, 1.0, 1.5, 2.0];
    let printed = [1.2, 2.1, 3.4, 5.8];
    let target = 0.93 * 27f64.sqrt();
    let bound = s.map(|s| {
        outer_root(
            |xi| loop_orbit(false, xi, s).map_or(-1.0, |(_, b)| b - target),
            12.0,
        )
        .unwrap_or(f64::NAN)
    });
    let weakest = |i: usize| (0..4).all(|j| bound[j] <= bound[i]);
    Trial {
        fidelity: Some((0..4).all(|i| (bound[i] / printed[i] - 1.0).abs() < 0.08)),
        holds: Some(weakest(1)),
        control: Some(weakest(3)),
        detail: format!(
            "A 7 percent change needs ξ/M = {:.2}, {:.2}, {:.2}, {:.2} at s = 0.55, 1, 1.5, 2. The bound weakens steadily with s.",
            bound[0], bound[1], bound[2], bound[3]
        ),
    }
}

fn loop_growth() -> Trial {
    let grows = |power: bool| {
        let size = |s: u32| {
            let front = Ratio::int(4 * (i128::from(s) + 2));
            if power {
                front / Ratio::int(3).pow(2 * s + 1)
            } else {
                front
            }
        };
        (0..3).all(|s| size(s + 1) > size(s))
    };
    Trial {
        fidelity: None,
        holds: Some(grows(true)),
        control: Some(grows(false)),
        detail: "The coefficient is 8/3, 4/9, 16/243 and 20/2187 at s = 0, 1, 2, 3.".into(),
    }
}

/// Horizon, ISCO, efficiency, photon sphere and shadow for total squared
/// charge `q2` and the magnetic term `-2ap⁴/(5r⁶)`.
fn charged(q2: f64, ap4: f64) -> [f64; 5] {
    let m = StaticMetric {
        f: move |r: Jet| {
            let r2 = r * r;
            one() - Jet::c(2.0) / r + Jet::c(q2) / r2 - Jet::c(0.4 * ap4) / (r2 * r2 * r2)
        },
        rho: |r| r,
    };
    let isco = m.isco(20.0).unwrap_or(f64::NAN);
    [
        m.horizon(20.0).unwrap_or(f64::NAN),
        isco,
        1.0 - m.circular(isco).0,
        m.photon_sphere(20.0).unwrap_or(f64::NAN),
        m.shadow(20.0).unwrap_or(f64::NAN),
    ]
}

/// `a p⁴` for the Magnetic 2 model.
const MAGNETIC_2: f64 = 0.01 * 0.4096;

fn dyonic_tables() -> Trial {
    let digits = [1e-2, 1e-3, 1e-4, 1e-3, 1e-3];
    let same = |x: [f64; 5], printed: [f64; 5]| {
        (0..5).all(|i| matches_print(x[i], printed[i], digits[i], 0.0))
    };
    let rn = [1.79, 5.402, 0.0629, 2.729, 4.848];
    // Table IV prints 4.849 for the shadow, one unit above 4.8484.
    let ok = |q: f64| {
        let x = charged(q * q + 0.01, 0.0);
        same(x, rn) && matches_print(x[4], 4.849, 2e-3, 0.0)
    };
    let x = charged(0.64, MAGNETIC_2);
    let magnetic = matches_print(x[0], 1.60, 1e-2, 0.0)
        && matches_print(x[1], 4.891, 1e-3, 0.0)
        && matches_print(x[2], 0.0687, 1e-4, 0.0)
        && matches_print(x[4], 4.546, 1e-3, 0.0);
    Trial {
        fidelity: None,
        holds: Some(ok(0.6) && magnetic),
        control: Some(ok(0.8)),
        detail: "Nine printed values agree. With q = 0.8 the Reissner-Nordström orbit would be at 4.870, not 5.402.".into(),
    }
}

fn nled_isco() -> Trial {
    let maxwell = charged(0.64, 0.0)[1];
    let magnetic = charged(0.64, MAGNETIC_2)[1];
    let reversed = charged(0.64, -MAGNETIC_2)[1];
    let twin = charged(0.65, 0.0);
    // Printed NLED 1 values against Maxwell at the same q and p.
    let same = matches_print(twin[1], 4.870, 1e-3, 0.0)
        && matches_print(twin[3], 2.475, 1e-3, 0.0)
        && matches_print(twin[4], 4.534, 1e-3, 0.0);
    Trial {
        fidelity: Some(matches_print(magnetic, 4.891, 1e-3, 0.0)),
        holds: Some(magnetic < maxwell - 1e-6 || !same),
        control: Some(reversed < maxwell - 1e-6),
        detail: format!(
            "Magnetic 2 has its innermost stable orbit at {magnetic:.5} and the Maxwell hole of equal charge at {maxwell:.5}. NLED 1 is printed as 4.870, 2.475 and 4.534; Reissner-Nordström with the same charges gives {:.4}, {:.4} and {:.4}. The shrinkage comes from the larger charge.",
            twin[1], twin[3], twin[4]
        ),
    }
}

fn king() -> Trial {
    let halo = 8.0 * PI * 0.0179;
    let solve = |sign: f64| {
        let h = move |r: f64| {
            1.0 - 2.0 / r + sign * halo * (1.0 / (1.0 + r * r).sqrt() - r.asinh() / r)
        };
        let slope = move |r: f64| (h(r + 1e-5) - h(r - 1e-5)) / 2e-5;
        let density = [1.0, 2.5, 6.0].iter().all(|&r| {
            let g = -(r * slope(r) + h(r) - 1.0) / (r * r);
            (g / (halo * (1.0 + r * r).powf(-1.5)) - 1.0).abs() < 1e-6
        });
        let horizon = outer_root(h, 10.0).unwrap_or(f64::NAN);
        let orbit = outer_root(|r| 2.0 * h(r) - r * slope(r), 10.0).unwrap_or(f64::NAN);
        (density, horizon, orbit)
    };
    let ok = |(density, horizon, orbit): (bool, f64, f64)| {
        density
            && matches_print(horizon, 2.293, 1e-3, 0.0)
            && matches_print(orbit, 3.473, 1e-3, 0.0)
    };
    let found = solve(1.0);
    Trial {
        fidelity: None,
        holds: Some(ok(found)),
        control: Some(ok(solve(-1.0))),
        detail: format!(
            "The metric returns the King density, with horizon {:.4} and photon sphere {:.4}.",
            found.1, found.2
        ),
    }
}
