//! Corrected black-hole thermodynamics, and orbits of the metrics built from it.

use crate::tools::{matches_print, vanishes, Jet, StaticMetric};
use crate::{Basis, Check, Paper, Trial};
use physis_numeric::Ratio;

const RN_QUANTUM: Paper = Paper {
    arxiv: "2602.22559v1",
    title: "Quantum corrected thermodynamics and horizon quantization of the Reissner–Nordström black hole",
    published: "Phys. Lett. B 875 (2026) 140317",
    why: "Gives a corrected metric, its stress tensor and its optical shifts in closed form, so each can be derived from the others.",
};

const SDS_QUANTUM: Paper = Paper {
    arxiv: "2602.01767v1",
    title: "Reduced phase space quantization and quantum corrected entropy of Schwarzschild-de Sitter horizons",
    published: "Phys. Lett. B 874 (2026) 140244",
    why: "Source of the method in 2602.22559; its logarithmic entropy term comes from one finite difference.",
};

const HIGHER_ORDER: Paper = Paper {
    arxiv: "2110.01363v1",
    title: "Thermodynamics of the Schwarzschild and Reissner-Nordström black holes under higher-order generalized uncertainty principle",
    published: "Eur. Phys. J. Plus 136 (2021) 918",
    why: "Cites 1110.2999 and quotes the oscillator bound; gives temperature, heat capacity and entropy in closed form.",
};

const EGUP: Paper = Paper {
    arxiv: "2511.20777v1",
    title: "The EGUP-Induced Critical Radius: A New Holographic Scale for Quantum Gravity",
    published: "J. Holography Appl. Phys. 6 (2025) 41",
    why: "Cites 1110.2999; its headline radius is defined as a stationary point of one explicit function.",
};

const REMNANT: Paper = Paper {
    arxiv: "2508.15467v1",
    title: "Thermodynamics of the Reissner-Nordström black hole with quintessence matter on the EGUP framework",
    published: "Phys. Lett. B 827 (2022) 136994",
    why: "Cites 1110.2999; states a positivity condition and then tabulates 200 remnant masses that can be tested against it.",
};

/// Checks in this module.
pub const CHECKS: &[Check] = &[
    Check {
        id: "rn-quantum.stress-tensor",
        paper: RN_QUANTUM,
        locator: "Eqs. (50), (54), (58) to (60)",
        quote: "T^t_t = T^r_r = 1/(16πr⁴) - Gm/(4πr⁵) + 3Gq²/(16πr⁶) … T^θ_θ = T^φ_φ = -1/(16πr⁴) + 3Gm/(8πr⁵) - 3Gq²/(8πr⁶)",
        method: "Derive the tensor from Eqs. (50) and (54) and test all three printed components and conservation as identities in r. Control: flip the sign of the mass term in T^θ_θ.",
        basis: Basis::Exact,
        scope: "Holds for the profile the paper itself calls representative.",
        run: stress_tensor,
    },
    Check {
        id: "rn-quantum.photon-sphere-shift",
        paper: RN_QUANTUM,
        locator: "Eqs. (52), (61)",
        quote: "the deformation induces tiny shifts in the photon sphere and the shadow observables: r_ph(Q) = r_ph(cl) (1 - G/(4 r_ph²)), D_sh(Q) ≃ D_sh(cl) (1 - G/(4 r_+²))",
        method: "Find the photon sphere and critical impact parameter of Eq. (50) at Gm = 10√G for three charges and test whether both move inward. Control: the opposite sign of the deformation.",
        basis: Basis::Numeric,
        scope: "Both shifts have the wrong sign. At zero charge they are +G/(6r_ph²) and +G/(4r_ph²). The size stays unobservable, as the paper says.",
        run: photon_shift,
    },
    Check {
        id: "rn-quantum.heat-capacity-finite",
        paper: RN_QUANTUM,
        locator: "Sec. 7",
        quote: "The logarithmic correction to the entropy ensures that the heat capacity remains finite near extremality, avoiding the divergence characteristic of the purely classical case.",
        method: "With M = r/2G and the corrected temperature of Eq. (39), C diverges where dT/dr = 0. Look for a sign change at fixed charge. The classical limit must give r² = 3Gq², Eq. (15). Control: the neutral classical hole.",
        basis: Basis::Exact,
        scope: "The divergence moves slightly and does not disappear. T vanishes at extremality and at infinity, so it must have a maximum between them.",
        run: rn_heat,
    },
    Check {
        id: "sds-quantum.log-coefficient",
        paper: SDS_QUANTUM,
        locator: "Sec. 4, Eqs. (28) to (30)",
        quote: "emitted during a transition from state n₁ to state n₁-1 for the BH's EH … The coefficient of the logarithmic term, equal to π/2, arises directly from the second-order term in the expansion of ΔM_i.",
        method: "Expand M(n) - M(n-1), the transition the text states for the black-hole horizon, about M(n) and read off the coefficient. Control: M(n+1) - M(n), which Eq. (28) uses for both horizons.",
        basis: Basis::Numeric,
        scope: "The stated transition gives -π/2, and expanding about the midpoint gives 0. The paper says its coefficient depends on the approximation; this shows that even its sign, and whether the term exists, are set by where the difference is expanded. The cosmological horizon is as stated.",
        run: log_coefficient,
    },
    Check {
        id: "higher-order.heat-capacity",
        paper: HIGHER_ORDER,
        locator: "Eqs. (3.6) to (3.8)",
        quote: "Following the simple algebra of Eq. (3.6), we find the corrected heat capacity function in the form of C = -128πG²M³/(c²βκħ³)",
        method: "Differentiate Eq. (3.7) with κ = c⁴/(4GM) and compare with Eq. (3.8). Holding κ fixed must reproduce the printed form. Control: hold κ fixed.",
        basis: Basis::Exact,
        scope: "The surface gravity was treated as independent of M. The printed C diverges as β → 0 where it should stay finite. Eq. (3.10) has the same error. The charged case, Eq. (4.10), carries the mass dependence.",
        run: higher_order_heat,
    },
    Check {
        id: "higher-order.entropy",
        paper: HIGHER_ORDER,
        locator: "Eqs. (3.11), (3.13), (3.14)",
        quote: "S(β) = 2πr₀²/ħ - (ħπβ/8) Ln[16r₀² + ħ²β]",
        method: "Differentiate the printed entropy and compare with dA/(4ħ') from Eq. (3.13), as an identity in r₀ and β. Control: a coefficient of 1/4.",
        basis: Basis::Exact,
        scope: "Conditional on the heuristic of Eq. (3.11).",
        run: higher_order_entropy,
    },
    Check {
        id: "egup.critical-radius",
        paper: EGUP,
        locator: "Eqs. (9), (12) to (15)",
        quote: "The critical radius occurs at maximum temperature: ∂T_GUP/∂r₊ = 0",
        method: "Differentiate Eq. (12) with the horizon temperature of the metric in Eq. (9) and evaluate at Eq. (15). The correction factor alone must be stationary there. Control: a constant T_H.",
        basis: Basis::Exact,
        scope: "Eq. (14) differentiates only the correction factor, which has a minimum at that radius, not a maximum. T_GUP grows without limit at both small and large radius, so it has no maximum at all, and the heat capacity does not diverge at Eq. (15).",
        run: critical_radius,
    },
    Check {
        id: "remnant.radius-allowed",
        paper: REMNANT,
        locator: "Text before Eq. (30); Eq. (21); Table III, ω_q = -1/3",
        quote: "In the case we examined, a black hole remnant occurs for r_h = (l_p l/2) sqrt(β₀/(l² - β₀η₀l_p²))",
        method: "Evaluate the paper's positivity condition, Eq. (21), at that radius for the tabulated values β₀ = 0.09 to 0.3 with η₀ = 0. Seven masses of Table III must be reproduced. Control: β₀ = 0.5 to 0.9.",
        basis: Basis::Exact,
        scope: "In these columns the listed radius is the inner horizon of a hole with the listed mass and the temperature there is negative. Evaporation would stop earlier, at r = |Q|/sqrt(1-α), with mass 0.2846. Columns from β₀ = 0.4 upward are consistent at η₀ = 0. The paper applies the condition itself in Tables I and II.",
        run: remnant,
    },
];

/// A sum of `coefficient · r^power`.
#[derive(Clone)]
struct Laurent(Vec<(i32, Ratio)>);

impl Laurent {
    fn d(&self) -> Self {
        Laurent(
            self.0
                .iter()
                .map(|&(p, c)| (p - 1, c * int(i128::from(p))))
                .collect(),
        )
    }

    fn at(&self, r: Ratio) -> Ratio {
        self.0.iter().fold(int(0), |s, &(p, c)| {
            let power = if p < 0 {
                int(1) / r.pow(p.unsigned_abs())
            } else {
                r.pow(p.unsigned_abs())
            };
            s + c * power
        })
    }
}

fn int(n: i128) -> Ratio {
    Ratio::int(n)
}

fn stress_tensor() -> Trial {
    // G = 1. δf = -(1/2r²)(1 - 2m/r + q²/r²); components are times 16π.
    let (m, q2) = (Ratio::new(3, 2), Ratio::new(5, 7));
    let half = Ratio::new(1, 2);
    let df = Laurent(vec![(-2, int(0) - half), (-3, m), (-4, int(0) - q2 * half)]);
    let (d1, d2) = (df.d(), df.d().d());
    let time = |r: Ratio| int(2) * (r * d1.at(r) + df.at(r)) / (r * r);
    let angle = |r: Ratio| int(2) * (r * d2.at(r) + int(2) * d1.at(r)) / (int(2) * r);
    let p_time = Laurent(vec![(-4, int(1)), (-5, int(-4) * m), (-6, int(3) * q2)]);
    let p_angle = |sign: i128| {
        Laurent(vec![
            (-4, int(-1)),
            (-5, int(6 * sign) * m),
            (-6, int(-6) * q2),
        ])
    };
    let trace = Laurent(vec![(-5, int(4) * m), (-6, int(-6) * q2)]);
    let ok = |sign: i128| {
        let a = p_angle(sign);
        vanishes(12, |r| time(r) - p_time.at(r))
            && vanishes(12, |r| angle(r) - a.at(r))
            && vanishes(12, |r| int(2) * (time(r) + angle(r)) - trace.at(r))
            && vanishes(12, |r| {
                p_time.d().at(r) + int(2) * (p_time.at(r) - a.at(r)) / r
            })
    };
    Trial {
        fidelity: None,
        holds: Some(ok(1)),
        control: Some(ok(-1)),
        detail: "16πT^t_t = 1/r⁴ - 4Gm/r⁵ + 3Gq²/r⁶, 16πT^θ_θ = -1/r⁴ + 6Gm/r⁵ - 6Gq²/r⁶, trace 4Gm/r⁵ - 6Gq²/r⁶, and the tensor is conserved.".into(),
    }
}

fn photon_shift() -> Trial {
    let orbit = |sign: f64, q2: f64| {
        let m = StaticMetric {
            f: move |r: Jet| {
                let r2 = r * r;
                (Jet::c(1.0) - Jet::c(0.5 * sign) / r2)
                    * (Jet::c(1.0) - Jet::c(20.0) / r + Jet::c(q2) / r2)
            },
            rho: |r| r,
        };
        (
            m.photon_sphere(200.0).unwrap_or(f64::NAN),
            m.shadow(200.0).unwrap_or(f64::NAN),
        )
    };
    let inward = |sign: f64| {
        [0.0, 30.0, 80.0].iter().all(|&q2| {
            let ((r0, b0), (r, b)) = (orbit(0.0, q2), orbit(sign, q2));
            r < r0 && b < b0
        })
    };
    let ((r0, b0), (r, b)) = (orbit(0.0, 0.0), orbit(1.0, 0.0));
    Trial {
        fidelity: Some((r0 - 30.0).abs() < 1e-9),
        holds: Some(inward(1.0)),
        control: Some(inward(-1.0)),
        detail: format!(
            "At q = 0 the photon sphere moves by {:+.4} and the shadow by {:+.4} in units of G/r_ph². The paper has -0.25 for the first and a negative value for the second. Both stay outward at q² = 0.3 and 0.8 Gm².",
            (r / r0 - 1.0) * r0 * r0,
            (b / b0 - 1.0) * r0 * r0
        ),
    }
}

fn rn_heat() -> Trial {
    // 4πT = 1/r - (Q + g/2)/r³ + Qg/(2r⁵) with Q = Gq², g = G.
    let slope = |q: i128, g: Ratio, r2: Ratio| {
        let (q, half) = (int(q), g / int(2));
        int(-1) / r2 + int(3) * (q + half) / r2.pow(2) - int(5) * q * half / r2.pow(3)
    };
    let regular = |q, g| {
        let signs = [3, 4, 6, 8, 12, 20, 40].map(|n| slope(q, g, Ratio::new(n, 2)) > int(0));
        signs.iter().all(|s| *s == signs[0])
    };
    Trial {
        fidelity: Some(slope(1, int(0), int(3)).is_zero()),
        holds: Some(regular(1, Ratio::new(1, 100))),
        control: Some(regular(0, int(0))),
        detail: "At G = Gq²/100, dT/dr changes sign between r² = 3Gq² and 4Gq², so C still has a pole. Close to extremality the classical C was already finite: it goes to zero with T.".into(),
    }
}

fn log_coefficient() -> Trial {
    // M ∝ √x with x = n + 1/2, and m_P²/(8M²) = 1/(4x).
    let coefficient = |lower: f64| {
        let x = 1e4_f64;
        let step = (x + lower + 1.0).sqrt() - (x + lower).sqrt();
        (1.0 - 2.0 * x.sqrt() * step) * 4.0 * x
    };
    let ok = |lower| (coefficient(lower) - 1.0).abs() < 0.01;
    Trial {
        fidelity: None,
        holds: Some(ok(-1.0)),
        control: Some(ok(0.0)),
        detail: format!(
            "In units of π/2 the coefficient is {:+.3} for n to n-1, {:+.3} for n+1 to n, and {:+.3} about the midpoint.",
            coefficient(-1.0),
            coefficient(0.0),
            coefficient(-0.5)
        ),
    }
}

fn higher_order_heat() -> Trial {
    // G = c = ħ = 1, r₀ = 2M, κ = 1/(4M). Compare 1/C with dT/dM, both ×64π.
    let printed = |m: Ratio, b: Ratio| int(0) - b / (int(8) * m.pow(4));
    let fixed = |m: Ratio, b: Ratio| {
        // 64πT = 16κ + κβ/(4M²)
        let kappa = int(1) / (int(4) * m);
        int(0) - kappa * b / (int(2) * m.pow(3))
    };
    let full = |m: Ratio, b: Ratio| {
        // 64πT = 4/M + β/(16M³)
        int(-4) / m.pow(2) - int(3) * b / (int(16) * m.pow(4))
    };
    let same = |g: &dyn Fn(Ratio, Ratio) -> Ratio| {
        (1..5).all(|b| vanishes(8, |m| g(m, int(b)) - printed(m, int(b))))
    };
    Trial {
        fidelity: Some(same(&fixed)),
        holds: Some(same(&full)),
        control: Some(same(&fixed)),
        detail: "The derivative gives C = -16πM²/(1 + 3β/(64M²)) in the paper's normalisation, which is finite at β = 0. Eq. (3.8) gives -512πM⁴/β.".into(),
    }
}

fn higher_order_entropy() -> Trial {
    let ok = |coefficient: Ratio| {
        (1..6).all(|b| {
            let b = int(b);
            vanishes(8, |r| {
                let inside = int(16) * r * r + b;
                // Both sides divided by π.
                let slope = int(4) * r - coefficient * b * int(32) * r / inside;
                let hbar = Ratio::new(1, 2) + b / (int(32) * r * r);
                slope - int(2) * r / hbar
            })
        })
    };
    Trial {
        fidelity: None,
        holds: Some(ok(Ratio::new(1, 8))),
        control: Some(ok(Ratio::new(1, 4))),
        detail: "dS/dr₀ = 2πr₀/ħ' holds identically.".into(),
    }
}

fn critical_radius() -> Trial {
    // L = 1. T_H ∝ 1/r + 3r and the factor is 1 + b/r² + gr², b = g r_c⁴.
    let cases = [(1, 10, 1, 100), (1, 100, 1, 10), (1, 3, 1, 50)];
    let stationary = |hawking: bool| {
        cases.iter().all(|&(a, b, c, d)| {
            let (r, g) = (Ratio::new(a, b), Ratio::new(c, d));
            let beta = g * r.pow(4);
            let factor = int(1) + beta / r.pow(2) + g * r * r;
            let slope = int(2) * g * r - int(2) * beta / r.pow(3);
            let (t, dt) = if hawking {
                (int(1) / r + int(3) * r, int(3) - int(1) / (r * r))
            } else {
                (int(1), int(0))
            };
            (dt * factor + t * slope).is_zero()
        })
    };
    Trial {
        fidelity: Some(stationary(false)),
        holds: Some(stationary(true)),
        control: Some(stationary(false)),
        detail: "At Eq. (15) the slope of T_GUP is T_H' times the correction factor, which vanishes only at r = L/√3 whatever β and γ are.".into(),
    }
}

fn remnant() -> Trial {
    let (q2, alpha) = (Ratio::new(9, 100), Ratio::new(1, 10));
    // (β₀, η₀, printed mass) at ω_q = -1/3.
    let table = [
        (0.09, 0.0, 0.367500),
        (0.1, 0.0, 0.355756),
        (0.3, 0.0, 0.287554),
        (0.9, 0.0, 0.308322),
        (0.2, 0.5, 0.296985),
        (0.5, 0.5, 0.293939),
        (0.9, 0.9, 0.531049),
    ];
    let fidelity = table.iter().all(|&(b, e, printed): &(f64, f64, f64)| {
        let r = 0.5 * (b / (1.0 - b * e)).sqrt();
        matches_print(0.5 * r * 0.9 + 0.045 / r, printed, 1e-6, 1e-9)
    });
    let allowed = |hundredths: &[i128]| {
        hundredths.iter().all(|&b| {
            let r2 = Ratio::new(b, 400);
            int(1) - alpha - q2 / r2 >= int(0)
        })
    };
    Trial {
        fidelity: Some(fidelity),
        holds: Some(allowed(&[9, 10, 20, 30])),
        control: Some(allowed(&[50, 60, 70, 80, 90])),
        detail: "Eq. (21) needs r² >= 0.1, that is β₀ >= 0.4. At β₀ = 0.09 the listed radius is 0.15 and the listed mass 0.3675, whose outer horizon is at 0.667.".into(),
    }
}
