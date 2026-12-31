//! Spectra obtained by factorisation or by a change of derivative.

use crate::tools::dirichlet_eigenvalue;
use crate::{Basis, Check, Paper, Trial};
use physis_numeric::Ratio;

const EXTENDED: Paper = Paper {
    arxiv: "2606.22107v2",
    title: "Spectral and thermodynamic properties of supersymmetric quantum systems with self-adjoint deformed momentum",
    published: "Condens. Matter Phys. 29 (2026) 23704",
    why: "Claims exact spectra for two deformations that map to solved textbook potentials.",
};

const DUNKL: Paper = Paper {
    arxiv: "2610.04322v1",
    title: "Generalized Dunkl Quantum Systems with Energy-Dependent Interactions: Exact Solvability and Thermodynamic Properties",
    published: "preprint",
    why: "Every operator identity and the spectrum are explicit, and one symmetry claim can be tested on polynomials.",
};

/// Checks in this module.
pub const CHECKS: &[Check] = &[
    Check {
        id: "extended-momentum.linear-spectrum",
        paper: EXTENDED,
        locator: "Eqs. (3.11), (3.19), (3.22)",
        quote: "the explicit expression of the energy spectrum is obtained: E_n = ħω(n+1/2) - (ħ²α²/2m)(n² + n - 1/2) - …",
        method: "With u = ln(1+αx)/α the paper's Hamiltonian is a Morse oscillator. Solve it at α = 0.3 and compare four levels. Level differences must match the printed formula. Control: replace -1/2 by +1/4.",
        basis: Basis::Numeric,
        scope: "Every level is too high by 3ħ²α²/(8m); differences are right. The cause is Ω = α in Eq. (3.11), where matching Eq. (3.9) to Eq. (3.2) needs Ω = α/2.",
        run: linear,
    },
    Check {
        id: "extended-momentum.quadratic-spectrum",
        paper: EXTENDED,
        locator: "Eqs. (4.4), (4.10), (4.11)",
        quote: "it not only ensures the internal consistency of the supersymmetric framework, but also enables the exact determination of the energy spectrum",
        method: "With u = arctan(√α x)/√α the Hamiltonian is a Pöschl-Teller well with levels α(N² + (2N+1)λ), αλ = (α + sqrt(α²+4a))/2. Confirm the N = 1 state by substitution in Eq. (4.2), then look for the printed n = 0 energy among the levels at α = 0.1, a = 1. The α → 0 limit must be Eq. (4.12). Control: Ω = αx in Eq. (4.4).",
        basis: Basis::Numeric,
        scope: "Tested at β_rep = 0, where the paper's root g = -1 selects odd states. The thermodynamic section uses these energies and was not tested separately.",
        run: quadratic,
    },
    Check {
        id: "dunkl.square-hermitian",
        paper: DUNKL,
        locator: "Eq. (4); sentence before Eq. (9)",
        quote: "The generalized Dunkl operator is Hermitian with respect to the weighted inner product defined by the Dunkl measure |x|^(2η).",
        method: "Read as a statement about D², the only form that enters Eqs. (5) to (13). Compare ⟨f, D²g⟩ with ⟨D²f, g⟩ on [-1,1] for even and odd polynomials that vanish at the ends, at γ = 1/2, η = 1. Control: the same test for the momentum (ħ/i)D.",
        basis: Basis::Exact,
        scope: "D itself is not symmetric up to a factor i unless γ = 0: its two sides carry 1-γ and 1+γ. The paper's results use only D².",
        run: hermitian,
    },
    Check {
        id: "dunkl.oscillator-spectrum",
        paper: DUNKL,
        locator: "Eqs. (4), (28), (35)",
        quote: "the spectrum can be rewritten in the compact form … (35)",
        method: "Substitute Eq. (35) into the quantisation condition Eq. (27) for both parities over a grid of ν, γ, λ, and check Eq. (4) for D² on x⁴ and x³. Control: drop the factor 1-γ² under the root.",
        basis: Basis::Numeric,
        scope: "Covers the spectrum, not the Euler-Maclaurin thermodynamics.",
        run: dunkl_spectrum,
    },
];

fn linear() -> Trial {
    let a = 0.3;
    let solve = |n| {
        0.5 * dirichlet_eigenvalue(
            n,
            (-16.0, 7.0),
            |_| 1.0,
            |u: f64| ((a * u).exp_m1() / a).powi(2),
            40.0,
            12_000,
        )
    };
    let levels: Vec<f64> = (0..4).map(solve).collect();
    let formula = |n: usize, k: f64| {
        let n = n as f64;
        n + 0.5 - 0.5 * a * a * (n * n + n + k)
    };
    let close = |x: f64, y: f64| (x - y).abs() < 1e-5;
    let ok = |k: f64| (0..4).all(|n| close(levels[n], formula(n, k)));
    let spacing = (1..4).all(|n| close(levels[n] - levels[0], formula(n, -0.5) - formula(0, -0.5)));
    Trial {
        fidelity: Some(spacing),
        holds: Some(ok(-0.5)),
        control: Some(ok(0.25)),
        detail: format!(
            "At α = 0.3, ħ = m = ω = 1 the ground level is {:.5}; Eq. (3.22) gives {:.5}.",
            levels[0],
            formula(0, -0.5)
        ),
    }
}

/// `2mE/ħ²` for `n = 0`, `g = -1` from the factorisation with `Ω = kαx`.
fn factorised_ground(alpha: f64, a: f64, k: f64) -> f64 {
    // Matching x² terms: c² - αc - k(k+1)α² = a - 2α². Then ε₀ = kα + c - g(α+2c).
    let c =
        0.5 * (alpha + (alpha * alpha + 4.0 * (a + (k * (k + 1.0) - 2.0) * alpha * alpha)).sqrt());
    k * alpha + c + alpha + 2.0 * c - alpha
}

fn quadratic() -> Trial {
    let (alpha, a) = (0.1_f64, 1.0);
    let c = 0.5 * (alpha + (alpha * alpha + 4.0 * a).sqrt());
    let level = |n: f64| alpha * n * n + (2.0 * n + 1.0) * c;
    // ψ = x F^(-ν), 2ν = λ + 2: Hψ/ψ - α from Eq. (4.2).
    let nu = 0.5 * (c / alpha + 2.0);
    let ratio = |x: f64| {
        let f = 1.0 + alpha * x * x;
        let q = 1.0 / x - 2.0 * nu * alpha * x / f;
        let dq = -1.0 / (x * x) - 2.0 * nu * alpha * (1.0 - alpha * x * x) / (f * f);
        -f * f * (q * q + dq) - 4.0 * alpha * x * f * q - 2.0 * alpha * alpha * x * x + a * x * x
            - alpha
    };
    let solved = [0.3, 1.0, 2.5]
        .iter()
        .all(|&x| (ratio(x) - level(1.0)).abs() < 1e-9);
    // Eq. (4.10) at n = 0, g = -1, with c from Eq. (4.11).
    let printed = |alpha: f64| {
        let c = 0.5 * (alpha + (alpha * alpha + 4.0 * (a + 4.0 * alpha * alpha)).sqrt());
        2.0 * alpha + 3.0 * c
    };
    let is_level = |e: f64| (0..50).any(|n| (level(f64::from(n)) - e).abs() < 1e-6);
    Trial {
        fidelity: Some(solved && (printed(1e-9) - 3.0).abs() < 1e-6),
        holds: Some(is_level(printed(alpha))),
        control: Some(is_level(factorised_ground(alpha, a, 1.0))),
        detail: format!(
            "2mE/ħ² is {:.5} for the first odd state; Eq. (4.10) gives {:.5}, which matches no level.",
            level(1.0),
            printed(alpha)
        ),
    }
}

/// Coefficients by power of `x`.
type Poly = Vec<Ratio>;

fn int(n: i128) -> Ratio {
    Ratio::int(n)
}

/// `Df = f' + (ν/x)(1-R)f + γ (d/dx) R f`.
fn dunkl(f: &Poly, nu: Ratio, gamma: Ratio) -> Poly {
    (1..f.len())
        .map(|p| {
            let parity = if p % 2 == 0 { int(1) } else { int(-1) };
            let slope = int(p as i128) * (int(1) + gamma * parity);
            f[p] * (slope + nu * (int(1) - parity))
        })
        .collect()
}

/// `∫ x² f g dx` over `[-1, 1]`.
fn weighted(f: &Poly, g: &Poly) -> Ratio {
    let mut sum = int(0);
    for (i, a) in f.iter().enumerate() {
        for (j, b) in g.iter().enumerate() {
            if (i + j) % 2 == 0 {
                sum = sum + *a * *b * Ratio::new(2, (i + j + 3) as i128);
            }
        }
    }
    sum
}

fn hermitian() -> Trial {
    // η = ν/(1-γ) = 1.
    let half = Ratio::new(1, 2);
    let d = |f: &Poly| dunkl(f, half, half);
    let poly = |c: &[i128]| -> Poly { c.iter().map(|&n| int(n)).collect() };
    let (e, e2) = (poly(&[1, 0, -1]), poly(&[0, 0, 1, 0, -1]));
    let (o, o2) = (poly(&[0, 1, 0, -1]), poly(&[0, 0, 0, 1, 0, -1]));
    let square = [(&e, &e2), (&o, &o2), (&e, &o)]
        .iter()
        .all(|(f, g)| weighted(f, &d(&d(g))) == weighted(&d(&d(f)), g));
    let (left, right) = (weighted(&e, &d(&o)), int(0) - weighted(&d(&e), &o));
    Trial {
        fidelity: None,
        holds: Some(square),
        control: Some(left == right),
        detail: format!(
            "D² is symmetric on all three pairs. For D the two sides are {:.5} and {:.5}.",
            left.to_f64(),
            right.to_f64()
        ),
    }
}

fn dunkl_spectrum() -> Trial {
    let square = [(1, 2), (2, 5), (-1, 3)].iter().all(|&(n, d)| {
        let (gamma, nu) = (Ratio::new(n, d), Ratio::new(3, 7));
        let eta = nu / (int(1) - gamma);
        let front = int(1) - gamma * gamma;
        let mut even = vec![int(0); 5];
        even[4] = int(1);
        let mut odd = vec![int(0); 4];
        odd[3] = int(1);
        let twice = |f: &Poly| dunkl(&dunkl(f, nu, gamma), nu, gamma);
        twice(&even)[2] == front * (int(12) + int(8) * eta)
            && twice(&odd)[1] == front * (int(6) + int(4) * eta)
    });
    let ok = |root: bool| {
        [(0.2, 0.1, 0.5), (0.0, -0.4, 0.1), (0.7, 0.6, 2.0)]
            .iter()
            .all(|&(nu, gamma, lambda): &(f64, f64, f64)| {
                let eta = nu / (1.0 - gamma);
                let w = 1.0 - gamma * gamma;
                (0..8).all(|k| {
                    let s = f64::from(k) + eta + 0.5;
                    let under = if root { w } else { 1.0 };
                    let e = 0.5
                        * s
                        * (w * lambda * s + (4.0 * under + (w * lambda * s).powi(2)).sqrt());
                    // Eq. (27): E = 2N sqrt((1+λE)(1-γ²)) with 2N = s.
                    (e - s * ((1.0 + lambda * e) * w).sqrt()).abs() < 1e-9 * (1.0 + e)
                })
            })
    };
    Trial {
        fidelity: Some(square),
        holds: Some(ok(true)),
        control: Some(ok(false)),
        detail: "Eq. (4) holds exactly on x⁴ and x³ at three values of γ, and Eq. (35) solves Eq. (27) at 24 grid points.".into(),
    }
}
