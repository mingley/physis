//! Algebras `[X, P] = iħ f(P)` with a largest momentum.
//!
//! One integral separates the cases. With `dy = dP/f(P)`, `X = iħ d/dy`, so
//! the wave number `y` runs over a range of length `B = ∫ dP/f(P)`.
//!
//! - `B` finite: `X` acts on a finite interval. Its levels are spaced like
//!   those of a box, so every potential that grows with `|X|` has infinitely
//!   many bound states with no upper bound, although `P²` is bounded.
//! - `B` infinite: there is no smallest `ΔX`, and a bounded `P²` can leave
//!   finitely many bound states below a continuum.
//!
//! The link between `B` and the smallest `ΔX` is arXiv:2302.04564.

use super::gup::{level, semiclassical};
use crate::tools::{dirichlet_eigenvalue, matches_print, outer_root, simpson};
use crate::{Basis, Check, Paper, Trial};
use physis_numeric::Ratio;
use std::f64::consts::PI;

const DEFORMED: Paper = Paper {
    arxiv: "1204.1642v1",
    title: "The Constraints and Spectra of a Deformed Quantum Mechanics",
    published: "Phys. Rev. D 86 (2012) 084053",
    why: "Cites the oscillator bound of 1110.2999 and extends it to every power-law potential.",
};

const NO_LENGTH: Paper = Paper {
    arxiv: "2010.05896v1",
    title: "Generalized uncertainty principle with maximal observable momentum and no minimal length indeterminacy",
    published: "Class. Quant. Grav. 38 (2021) 135005",
    why: "Cites 1110.2999 and makes the same oscillator claim for a different algebra; its black-hole formulas are closed forms.",
};

const CURVED: Paper = Paper {
    arxiv: "2008.01909v1",
    title: "Research on a new high-order generalized uncertainty principle in quantum system",
    published: "Eur. Phys. J. Plus 136 (2021) 293",
    why: "Cites 1110.2999 for its commutator; both operators are written out, so the commutator can be computed.",
};

const DSR: Paper = Paper {
    arxiv: "1807.11552v1",
    title: "New generalized uncertainty principle from the doubly special relativity",
    published: "Phys. Lett. B 785 (2018) 127",
    why: "Cites 1110.2999; introduces an algebra that later papers use and gives a closed-form spectrum.",
};

const HYDROGEN: Paper = Paper {
    arxiv: "1205.0937v2",
    title: "One-dimensional hydrogen atom with minimal length uncertainty and maximal momentum",
    published: "EPL 101 (2013) 30005",
    why: "Uses the algebra of 1110.2999 with a table of exact solutions, so it tests whether the algebra itself is sound.",
};

const IDEAL_GAS: Paper = Paper {
    arxiv: "2009.13838v1",
    title: "New Higher-Order Generalized Uncertainty Principle: Applications",
    published: "Int. J. Theor. Phys. 60 (2021) 2790",
    why: "Cites 1110.2999; every thermodynamic function follows from one printed integral.",
};

/// Checks in this module.
pub const CHECKS: &[Check] = &[
    Check {
        id: "deformed.power-law-energy-bounded",
        paper: DEFORMED,
        locator: "Sec. 5.4, Eqs. (74), (75)",
        quote: "Thus we conclude that there is a maximum energy in the bound state spectra of all power law potentials with the MCR (74).",
        method: "For f = 1/(1-βP²) the wave-number range is 4/(3√β), so level k of |X|^(2σ) is at least (9k√β/4)^(2σ). Compare with the largest energy Eq. (75) allows, (3+1/σ)/β, for σ = 1, 2, 3. Control: remove the potential.",
        basis: Basis::Exact,
        scope: "The paper calls this suggested by a leading semiclassical analysis. Its exact results for the other algebras are separate; see deformed.linear-algebra-terminates.",
        run: power_law,
    },
    Check {
        id: "deformed.square-root-energy-bounded",
        paper: DEFORMED,
        locator: "Sec. 5.4, last paragraph",
        quote: "Other examples of MCR's which involve a momentum cutoff are f = 1-βP² or f = sqrt(1-βP²). In a semi-classical analysis these result in a pole in the weight factor and thus a maximum energy to the bound state spectrum.",
        method: "The singularity of 1/sqrt(1-βP²) is integrable, so the wave-number range is π/√β and oscillator level k is at least k²β, against the claimed scale 1/β. Control: f = 1-βP², where the range is infinite.",
        basis: Basis::Exact,
        scope: "Half of the sentence is right: for f = 1-βP² the bound states do stop below 1/β.",
        run: square_root,
    },
    Check {
        id: "deformed.linear-algebra-terminates",
        paper: DEFORMED,
        locator: "Sec. 4.2, Eqs. (28), (29)",
        quote: "the bound state spectrum has a maximum energy limited by the depth of the well … the number of bound states supported by the well is finite.",
        method: "Levels of -d²/dρ² + (1-e^ρ)²/δ⁴ at δ² = 1/4 on a wide interval, against the closed form below the asymptote 1/δ⁴. Control: the finite-range potential of a q > 1 algebra.",
        basis: Basis::Numeric,
        scope: "One value of δ. Shows the paper's exact analysis is sound where the wave-number range is infinite.",
        run: linear_algebra,
    },
    Check {
        id: "maxmom.oscillator-spectrum-finite",
        paper: NO_LENGTH,
        locator: "Footnote 2; Eqs. (15) to (17); Sec. IV",
        quote: "due to the fact that the momentum is bounded, the energy spectrum for the harmonic oscillator is finite … a discrete energy spectrum which is bounded from above",
        method: "Eq. (15) puts the paper's own Eq. (16) on an interval of length π/√2 with a non-negative potential, so level k has E >= k²βmω²ħ². Test every bound up to 10^12/(βm). Control: remove the x² term.",
        basis: Basis::Exact,
        scope: "Uses ψ = 0 at the ends. Any other self-adjoint condition shifts the count by a fixed number and leaves the spectrum unbounded.",
        run: finite_spectrum,
    },
    Check {
        id: "maxmom.heat-capacity-peak",
        paper: NO_LENGTH,
        locator: "Text after Eq. (26); Eqs. (23), (24)",
        quote: "Remarkably, the maximum of C is achieved for the same value of the mass M at which there is a minimum in the evaporation rate",
        method: "With x = M² and a = β₀m_P²/8, Eq. (23) is x/(x+a)² and Eq. (26) squared is (x+a)³/x. Differentiate both at x = a. Control: the same test for C at x = a/2.",
        basis: Basis::Exact,
        scope: "Eqs. (23) and (26) are correct. The two masses differ by exactly √2, which the paper's own Figs. 3 and 4 also show.",
        run: heat_peak,
    },
    Check {
        id: "maxmom.evaporation-never-ends",
        paper: NO_LENGTH,
        locator: "Eq. (25)",
        quote: "the above integral does not converge, which means that the completion of the black hole evaporation would require an infinite amount of time",
        method: "The integrand x²(1+a/x²)² is at least a²/x², so the integral from ε exceeds a²(1/ε - 1/M). Control: a = 0, the uncorrected lifetime.",
        basis: Basis::Exact,
        scope: "Conditional on the heuristic temperature of Eq. (20).",
        run: evaporation,
    },
    Check {
        id: "maxmom.entropy",
        paper: NO_LENGTH,
        locator: "Eq. (27)",
        quote: "S = √2 π k_B ξ² sqrt(8 + β₀/ξ²) + (πβ₀k_B/4) ln[ξ² (4 + sqrt(16 + 2β₀/ξ²))²]",
        method: "Differentiate the printed entropy and compare with 1/T from Eq. (20). Control: halve the logarithm.",
        basis: Basis::Numeric,
        scope: "Conditional on Eq. (20).",
        run: entropy,
    },
    Check {
        id: "curved.momentum-bounded",
        paper: CURVED,
        locator: "Eqs. (7), (11) and the paragraph after Eq. (11)",
        quote: "the new form of GUP … also pointed out that the momentum of particles cannot exceed 1/√β",
        method: "Eq. (11) sets P = p/sqrt(1-βp²). Evaluate βP² over the allowed labels p, and compute [X,P] from the two printed operators. Control: the same bound applied to the label p.",
        basis: Basis::Exact,
        scope: "The commutator is iħ/(1-βp²), which looks like Eq. (7) but in the momentum operator P it is iħ(1+βP²). That is the 1995 Kempf-Mangano-Mann algebra in another variable, so the model is not new and has no largest momentum. The oscillator levels of Eq. (41) are correct for it.",
        run: curved_bound,
    },
    Check {
        id: "curved.position-states-finite-energy",
        paper: CURVED,
        locator: "Eq. (22) and the sentence after it",
        quote: "the expected value of the kinetic energy operator in this paper is a finite, not an infinite like in [15], that is to say, the formal position eigenvectors herein can be considered as the corresponding physical states",
        method: "Integrate P² = p²/(1-βp²) over the state of Eq. (18) with the measure of Eq. (13), stopping short of the endpoint. Control: integrate p² instead.",
        basis: Basis::Numeric,
        scope: "The printed 1/(4mβ) is the average of p²/2m, not of P²/2m. Eq. (32) has the same slip: it should be 1/(6mβ), not 1/(12mβ).",
        run: curved_energy,
    },
    Check {
        id: "dsr.minimal-length",
        paper: DSR,
        locator: "Eqs. (25) to (27); Conclusion, Eq. (80)",
        quote: "which gives the minimal length with the maximal momentum",
        method: "A smallest ΔX needs a finite wave-number range. Compute ∫ dP/(1-|P|/κ)² up to the cutoff. Control: the algebra of 1110.2999.",
        basis: Basis::Exact,
        scope: "Eq. (27) is a bound that depends on the state through ⟨|P|⟩ and can be made as small as wanted; Eq. (31) itself has X = x on the whole line, where a narrow packet has any ΔX. The general theorem is in arXiv:2302.04564.",
        run: minimal_length,
    },
    Check {
        id: "dsr.oscillator-levels",
        paper: DSR,
        locator: "Eqs. (64), (65), (75) to (78)",
        quote: "for the one dimensional box problem and harmonic oscillator problem we obtained the exact form of the wave function and energy levels",
        method: "Solve the paper's Eq. (64) at m = w = 1, κ = 10 on the whole line and compare the four lowest levels with Eq. (77). Eq. (77) must agree with its own expansion (78). Control: κ = 10^6.",
        basis: Basis::Numeric,
        scope: "Concerns the oscillator. The box levels of Eq. (57) follow from Eq. (55). Eq. (75) imposes regularity at s = 1+|p|/κ = 0, which no real p reaches, in place of matching at p = 0.",
        run: dsr_levels,
    },
    Check {
        id: "hydrogen.table-1",
        paper: HYDROGEN,
        locator: "Table 1; Eqs. (32), (33)",
        quote: "In Table 1, we have reported the first ten solutions of the quantization equations",
        method: "Solve Eqs. (32) and (33) at α√β = 1 and compare all twenty printed values. Control: drop the 1 in Eq. (32).",
        basis: Basis::Numeric,
        scope: "One entry is truncated instead of rounded. Checks the solutions, not the treatment of 1/X.",
        run: hydrogen,
    },
    Check {
        id: "ideal-gas.entropy-correction",
        paper: IDEAL_GAS,
        locator: "Eq. (25)",
        quote: "S/K_B ≃ 1/2 + ln (L/ħ) sqrt(m/2πβ) - α sqrt(m/2πβ)",
        method: "Every first-order correction is a multiple of x = α sqrt(m/2πβ), which scales as β^(-1/2). Derive the multiples of x in U, C and S from ln Z = … - 2x. U and C must match Eqs. (21) and (28). Control: a printed coefficient of -3.",
        basis: Basis::Exact,
        scope: "A dropped factor of 3. Eqs. (16), (18), (21) and (28) are correct, and C = T dS/dT already contradicts Eq. (25).",
        run: gas_entropy,
    },
    Check {
        id: "ideal-gas.hydrogen-bound",
        paper: IDEAL_GAS,
        locator: "Eqs. (29) to (31)",
        quote: "For a hydrogen atom, which has a mass m = 9.11 × 10^-31 kg, at room temperature T = 300 K, the evaluation of the ratio gives α × 7.3518 × 10^-26",
        method: "Reproduce the printed number from the printed mass, then use the mass of a hydrogen atom. Control: call it an electron.",
        basis: Basis::Numeric,
        scope: "The stated mass is the electron's. With hydrogen the ratio is 43 times larger, so the length bound of Eq. (31) tightens by the same factor.",
        run: hydrogen_mass,
    },
];

fn int(n: i128) -> Ratio {
    Ratio::int(n)
}

/// Some level `k` in `1..limit` has a certified lower bound above `cap`.
fn exceeds(cap: Ratio, limit: i128, lower: impl Fn(i128) -> Ratio) -> bool {
    std::iter::successors(Some(1), |k| Some(k * 2))
        .take_while(|k| *k < limit)
        .any(|k| lower(k) > cap)
}

fn power_law() -> Trial {
    let fidelity = (0..6).all(|n| (level(n, 0.01) / semiclassical(n, 0.01) - 1.0).abs() < 3e-3);
    // β = root², so √β stays rational.
    let bounded = |strength: i128| {
        [(1, 10), (1, 3), (1, 1)].iter().all(|&(a, b)| {
            let root = Ratio::new(a, b);
            (1..=3u32).all(|s| {
                let cap = (int(3) + Ratio::new(1, i128::from(s))) / (root * root);
                !exceeds(cap, 2000, |k| {
                    int(strength) * (Ratio::new(9 * k, 4) * root).pow(2 * s)
                })
            })
        })
    };
    Trial {
        fidelity: Some(fidelity),
        holds: Some(bounded(1)),
        control: Some(bounded(0)),
        detail: "For σ = 1, 2, 3 and three values of β some level lies above the largest energy Eq. (75) allows, and levels keep rising as k^(2σ). Eq. (75) counts states correctly only while the turning point stays inside |P| <= 1/√β. The paper's own Sec. 4.1 makes the right argument for q > 1: a finite interval gives a discrete spectrum that is unbounded above.".into(),
    }
}

fn square_root() -> Trial {
    let betas = [Ratio::new(1, 100), Ratio::new(1, 7), int(1)];
    let holds = betas
        .iter()
        .all(|&b| !exceeds(int(4) / b, 100_000, |k| int(k * k) * b));
    // f = 1-βP² gives (1/β) tanh²: levels 1/β - β(λ-n)² with β²λ(λ+1) = 1.
    // At λ = 4, in units of β, the ceiling 1/β is 20.
    let control = (0..4).all(|n| int(20) - int((4 - n) * (4 - n)) < int(20));
    Trial {
        fidelity: None,
        holds: Some(holds),
        control: Some(control),
        detail: "Oscillator levels pass 4/β at every β tried and grow as k²β. A singular weight limits the energy only when its integral diverges.".into(),
    }
}

fn linear_algebra() -> Trial {
    let ceiling = 16.0;
    let well = |u: f64| ceiling * (1.0 - u.exp()).powi(2);
    let finite = |u: f64| (1.0 + u.tan()).powi(2);
    let solve = |n| dirichlet_eigenvalue(n, (-40.0, 3.0), |_| 1.0, well, 60.0, 20_000);
    let levels: Vec<f64> = (0..4).map(solve).collect();
    let formula = |n: f64| ceiling - (4.0 - n - 0.5).powi(2);
    let agree = levels
        .iter()
        .enumerate()
        .all(|(n, e)| (e - formula(n as f64)).abs() < 1e-4);
    let next = solve(4);
    let edge = 0.5 * PI - 0.05;
    let high = dirichlet_eigenvalue(9, (-edge, edge), |_| 1.0, finite, 2000.0, 20_000);
    Trial {
        fidelity: None,
        holds: Some(agree && next > ceiling),
        control: Some(high < ceiling),
        detail: format!(
            "Four bound states, the highest at {:.4}, below the ceiling of 16. The next state sits at {next:.4} and belongs to the continuum. On a finite range the tenth level is {high:.0}.",
            levels[3]
        ),
    }
}

fn finite_spectrum() -> Trial {
    // E in units of 1/(βm), b = βmωħ: E_k >= k² b², and p²/2m <= 1/4.
    let bounded = |position: i128| {
        [Ratio::new(1, 100), Ratio::new(1, 3), int(1)]
            .iter()
            .all(|&b| {
                (0..=12u32).any(|j| {
                    !exceeds(int(10i128.pow(j)), 1 << 36, |k| {
                        int(position) * int(k * k) * b * b
                    })
                })
            })
    };
    Trial {
        fidelity: None,
        holds: Some(bounded(1)),
        control: Some(bounded(0)),
        detail: "No bound up to 10^12/(βm) survives, and k²βmω²ħ² passes any number. A bounded momentum caps p²/2m, not x².".into(),
    }
}

fn heat_peak() -> Trial {
    let a = int(1);
    let x = |n, d| Ratio::new(n, d);
    // Numerators of d/dx [x/(x+a)²] and d/dx [(x+a)³/x].
    let rate = |x: Ratio| a - x;
    let heat = |x: Ratio| int(2) * x - a;
    Trial {
        fidelity: Some(rate(x(1, 1)).is_zero()),
        holds: Some(heat(x(1, 1)).is_zero()),
        control: Some(heat(x(1, 2)).is_zero()),
        detail: "Emission peaks at M² = β₀m_P²/8 and C at M² = β₀m_P²/16, so the masses are 0.354√β₀ and 0.250√β₀ in Planck units.".into(),
    }
}

fn evaporation() -> Trial {
    let diverges = |a: Ratio| {
        (1..12u32).all(|j| {
            let eps = Ratio::new(1, 10i128.pow(j));
            a * a * (int(1) / eps - int(1)) > int(10i128.pow(j) / 2)
        })
    };
    Trial {
        fidelity: None,
        holds: Some(diverges(int(1))),
        control: Some(diverges(int(0))),
        detail: "The time to shrink to mass ε grows at least as 1/ε. Without the correction it stays below M³/3.".into(),
    }
}

fn entropy() -> Trial {
    let ok = |log: f64| {
        [0.2, 0.7, 1.0, 3.0].iter().all(|&x: &f64| {
            [0.3, 1.0, 5.0].iter().all(|&b: &f64| {
                let s = |x: f64| {
                    let q = b / (x * x);
                    2f64.sqrt() * PI * x * x * (8.0 + q).sqrt()
                        + log * PI * b / 4.0
                            * (x * x * (4.0 + (16.0 + 2.0 * q).sqrt()).powi(2)).ln()
                };
                let h = 1e-4;
                let slope = (s(x + h) - s(x - h)) / (2.0 * h);
                let inverse_t = 8.0 * PI * (x * x + b / 8.0).sqrt();
                (slope / inverse_t - 1.0).abs() < 1e-6
            })
        })
    };
    Trial {
        fidelity: None,
        holds: Some(ok(1.0)),
        control: Some(ok(0.5)),
        detail:
            "dS/dM = 1/T at twelve points to 1e-6. The logarithm has a positive sign, as stated."
                .into(),
    }
}

fn curved_bound() -> Trial {
    let one = int(1);
    // u = βp², and βP² = u/(1-u).
    let square = |u: Ratio| u / (one - u);
    // [X,P]/iħ = sqrt(1-u) d/dp [p/sqrt(1-u)] = 1/(1-u).
    let same_algebra = (2..40).all(|n| {
        let u = Ratio::new(1, n);
        (one / (one - u) - (one + square(u))).is_zero()
    });
    let labels = || (1..100).map(|n| Ratio::new(n, 100));
    Trial {
        fidelity: Some(same_algebra),
        holds: Some(labels().all(|u| square(u) <= one)),
        control: Some(labels().all(|u| u <= one)),
        detail: "At βp² = 16/25 the momentum is (4/3)/√β, and it grows without limit as p approaches 1/√β.".into(),
    }
}

fn curved_energy() -> Trial {
    // √β p = sin θ; averages of βP² = tan²θ and βp² = sin²θ over θ.
    let mean = |g: fn(f64) -> f64, gap: f64| simpson(g, 0.0, 0.5 * PI - gap, 20_000) / (0.5 * PI);
    let settles = |g: fn(f64) -> f64| (mean(g, 1e-3) / mean(g, 1e-2) - 1.0).abs() < 0.05;
    let label = mean(|t| t.sin().powi(2), 1e-6);
    Trial {
        fidelity: Some((label - 0.5).abs() < 1e-5),
        holds: Some(settles(|t| t.tan().powi(2))),
        control: Some(settles(|t| t.sin().powi(2))),
        detail: format!(
            "β⟨P²⟩ is {:.0} when the integral stops 0.01 rad before the endpoint and {:.0} at 0.001 rad: it diverges, exactly as in [15]. β⟨p²⟩ = {label:.3} gives the printed 1/(4mβ).",
            mean(|t| t.tan().powi(2), 1e-2),
            mean(|t| t.tan().powi(2), 1e-3)
        ),
    }
}

fn minimal_length() -> Trial {
    let one = int(1);
    // Wave number reached at momentum u, in units of the cutoff.
    let finite = |range: &dyn Fn(Ratio) -> Ratio| {
        (1..12u32).all(|j| range(one - Ratio::new(1, 10i128.pow(j))) < int(1000))
    };
    Trial {
        fidelity: None,
        holds: Some(finite(&|u| u / (one - u))),
        control: Some(finite(&|u| u - u * u * u / int(3))),
        detail: "The wave number is κu/(1-u) at P = κu and has no upper limit, so ΔX has no positive lower bound. A Gaussian ψ(x) of any width is an explicit example.".into(),
    }
}

fn dsr_energy(n: u32, kappa: f64) -> f64 {
    let (n, k2) = (f64::from(n), kappa * kappa);
    let r = (1.0 + 4.0 * k2 * k2).sqrt();
    let b = 1.0 + 2.0 * n * (1.0 + n + r) + r;
    k2 * b / (4.0 * k2 * k2 + 2.0 * b)
}

fn dsr_levels() -> Trial {
    let solve = |n, kappa: f64| {
        0.5 * dirichlet_eigenvalue(
            n,
            (-12.0, 12.0),
            |_| 1.0,
            |p| (p / (1.0 + p.abs() / kappa)).powi(2),
            60.0,
            6000,
        )
    };
    let agree = |kappa: f64| (0..4).all(|n| (solve(n, kappa) - dsr_energy(n, kappa)).abs() < 1e-3);
    let expansion = (0..4).all(|n| {
        let m = f64::from(n);
        let e = m + 0.5 - (6.0 * m * m + 6.0 * m + 1.0) / (4.0 * 400.0);
        (dsr_energy(n, 20.0) - e).abs() < 1e-3
    });
    let row = |f: &dyn Fn(u32) -> f64| {
        (0..4)
            .map(|n| format!("{:.4}", f(n)))
            .collect::<Vec<_>>()
            .join(", ")
    };
    Trial {
        fidelity: Some(expansion),
        holds: Some(agree(10.0)),
        control: Some(agree(1e6)),
        detail: format!(
            "At κ = 10 Eq. (64) has levels {} and Eq. (77) gives {}. The true shift is first order in 1/κ, -1/(κ√π) for the ground state, while Eq. (78) starts at 1/κ².",
            row(&|n| solve(n, 10.0)),
            row(&|n| dsr_energy(n, 10.0))
        ),
    }
}

fn hydrogen() -> Trial {
    const TABLE_1: [(f64, f64); 10] = [
        (0.366025, 0.335027),
        (0.207107, 0.196343),
        (0.145497, 0.140027),
        (0.112372, 0.109061),
        (0.091608, 0.089388),
        (0.077350, 0.075758),
        (0.066947, 0.065749),
        (0.059017, 0.058084),
        (0.052771, 0.052023),
        (0.047723, 0.047110),
    ];
    let ok = |extra: f64| {
        TABLE_1.iter().enumerate().all(|(i, &(kmm, full))| {
            let n = (i + 1) as f64;
            let g = |x: f64| (1.0 / x).atan() - (extra + n * PI) / (x + 1.0 / x);
            let root = outer_root(g, 0.6).unwrap_or(f64::NAN);
            matches_print(0.5 * ((1.0 + 2.0 / n).sqrt() - 1.0), kmm, 1e-6, 0.0)
                && matches_print(root, full, 2e-6, 0.0)
        })
    };
    Trial {
        fidelity: None,
        holds: Some(ok(1.0)),
        control: Some(ok(0.0)),
        detail: "All twenty values agree within one unit of the last printed digit.".into(),
    }
}

fn gas_entropy() -> Trial {
    // x ∝ β^s with s = -1/2. ln Z = … + z x.
    let (s, z) = (Ratio::new(-1, 2), int(-2));
    let energy = int(0) - s * z; // βU
    let heat = (int(1) - s) * energy; // C = -β² dU/dβ
    let entropy = z + energy; // S = ln Z + βU
    let fidelity = energy == int(-1) && heat == Ratio::new(-3, 2);
    Trial {
        fidelity: Some(fidelity),
        holds: Some(entropy == int(-1)),
        control: Some(entropy == int(-3)),
        detail: "The correction to S/K_B is -3x. Eq. (25) prints -x.".into(),
    }
}

fn hydrogen_mass() -> Trial {
    let ratio = |m: f64| 3.0 * (m * 1.380649e-23 * 300.0 / (2.0 * PI)).sqrt();
    let fidelity = (ratio(9.11e-31) / 7.3518e-26 - 1.0).abs() < 1e-3;
    let is = |m: f64| (m / 9.11e-31 - 1.0).abs() < 0.01;
    Trial {
        fidelity: Some(fidelity),
        holds: Some(is(1.6735e-27)),
        control: Some(is(9.1094e-31)),
        detail: format!(
            "Hydrogen at 300 K gives α × {:.3e}, not α × 7.35e-26.",
            ratio(1.6735e-27)
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::vanishes;

    /// `x/(x+a)²` and `(x+a)³/x` have the derivatives used in `heat_peak`.
    #[test]
    fn heat_peak_derivatives() {
        let a = int(1);
        let quotient = |n: Ratio, dn: Ratio, d: Ratio, dd: Ratio| (dn * d - n * dd) / (d * d);
        assert!(vanishes(8, |x| {
            let s = x + a;
            quotient(x, int(1), s * s, int(2) * s) - (a - x) / (s * s * s)
        }));
        assert!(vanishes(8, |x| {
            let s = x + a;
            quotient(s * s * s, int(3) * s * s, x, int(1)) - s * s * (int(2) * x - a) / (x * x)
        }));
    }
}
