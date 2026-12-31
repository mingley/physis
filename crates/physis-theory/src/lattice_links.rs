//! Explicit link variables and one-plaquette group integrals.
//!
//! The lattice-gauge verdicts are computed here instead of quoted: gauge
//! invariance from `SU(N)` matrices on six sites, string tensions from the
//! Weyl integral of the Wilson weight, and the running from the one-loop
//! coefficient.

use std::f64::consts::PI;

use physis_model::Complex;

/// Square complex matrix, row-major.
#[derive(Clone, Debug)]
struct Link {
    n: usize,
    a: Vec<Complex>,
}

impl Link {
    fn identity(n: usize) -> Self {
        let mut a = vec![Complex::ZERO; n * n];
        for i in 0..n {
            a[i * n + i] = Complex::ONE;
        }
        Self { n, a }
    }

    fn mul(&self, other: &Self) -> Self {
        let n = self.n;
        let mut a = vec![Complex::ZERO; n * n];
        for i in 0..n {
            for j in 0..n {
                for k in 0..n {
                    a[i * n + j] = a[i * n + j] + self.a[i * n + k] * other.a[k * n + j];
                }
            }
        }
        Self { n, a }
    }

    fn dagger(&self) -> Self {
        let n = self.n;
        let mut a = vec![Complex::ZERO; n * n];
        for i in 0..n {
            for j in 0..n {
                a[i * n + j] = self.a[j * n + i].conj();
            }
        }
        Self { n, a }
    }

    fn re_trace(&self) -> f64 {
        (0..self.n).map(|i| self.a[i * self.n + i].re).sum()
    }

    /// A fixed, generic group element for each `seed`: a phase for U(1), a
    /// product of SU(2)-subgroup rotations for SU(N).
    fn generic(n: usize, seed: usize) -> Self {
        let angle = |k: usize| (1.7 * (seed as f64 + 1.0) + 2.3 * k as f64).sin() * 2.5;
        if n == 1 {
            return Self {
                n,
                a: vec![Complex::new(angle(0).cos(), angle(0).sin())],
            };
        }
        let mut u = Self::identity(n);
        let mut k = 0;
        for p in 0..n {
            for q in (p + 1)..n {
                let (t, x, y) = (angle(k), angle(k + 1), angle(k + 2));
                k += 3;
                let mut r = Self::identity(n);
                let alpha = Complex::new(t.cos() * x.cos(), t.cos() * x.sin());
                let beta = Complex::new(t.sin() * y.cos(), t.sin() * y.sin());
                r.a[p * n + p] = alpha;
                r.a[p * n + q] = beta;
                r.a[q * n + p] = Complex::new(-beta.re, beta.im);
                r.a[q * n + q] = alpha.conj();
                u = u.mul(&r);
            }
        }
        u
    }
}

/// Which terms the encoded lattice action contains.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ActionTerms {
    /// 2×1 rectangle loop next to the 1×1 plaquettes.
    pub rectangle: bool,
    /// Fundamental hopping term `Re φ†(x) U φ(y)`.
    pub higgs: bool,
    /// Bare link term `Re Tr U`, the lattice Proca mass.
    pub link_mass: bool,
}

/// Change of the action and of the bare links under one gauge transformation.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GaugeShift {
    /// `|S[Uᵍ] − S[U]|`.
    pub action: f64,
    /// Largest change of `Re Tr U` over the links. Nonzero means that the
    /// transformation was not trivial.
    pub links: f64,
}

/// Directed links of a 2×1 patch with sites `3 4 5` above `0 1 2`.
const EDGES: [(usize, usize); 7] = [(0, 1), (1, 2), (3, 4), (4, 5), (0, 3), (1, 4), (2, 5)];

/// Transform every link by `U → g(x) U g(y)†` and recompute the action.
pub(crate) fn gauge_shift(group_n: usize, terms: ActionTerms) -> GaugeShift {
    gauge_shift_as(group_n, terms, true)
}

/// `close_with_dagger = false` is the control: a "plaquette" that forgets to
/// conjugate the links it traverses backwards.
fn gauge_shift_as(group_n: usize, terms: ActionTerms, close_with_dagger: bool) -> GaugeShift {
    let links: Vec<Link> = (0..EDGES.len())
        .map(|i| Link::generic(group_n, i))
        .collect();
    let g: Vec<Link> = (0..6).map(|s| Link::generic(group_n, 20 + s)).collect();
    // The scalar is the first column of a group element, so φ → g φ is the
    // same matrix product.
    let phi: Vec<Link> = (0..6).map(|s| Link::generic(group_n, 40 + s)).collect();

    let action = |u: &[Link], phi: &[Link]| -> f64 {
        let hop = |x: usize, y: usize| -> Link {
            match EDGES.iter().position(|e| *e == (x, y)) {
                Some(i) => u[i].clone(),
                None => {
                    let i = EDGES
                        .iter()
                        .position(|e| *e == (y, x))
                        .expect("loop steps are lattice edges");
                    if close_with_dagger {
                        u[i].dagger()
                    } else {
                        u[i].clone()
                    }
                }
            }
        };
        let wilson_loop = |sites: &[usize]| -> f64 {
            let mut acc = Link::identity(group_n);
            for w in 0..sites.len() {
                acc = acc.mul(&hop(sites[w], sites[(w + 1) % sites.len()]));
            }
            acc.re_trace()
        };
        let mut s = wilson_loop(&[0, 1, 4, 3]) + wilson_loop(&[1, 2, 5, 4]);
        if terms.rectangle {
            s += wilson_loop(&[0, 1, 2, 5, 4, 3]);
        }
        for (i, (x, y)) in EDGES.iter().enumerate() {
            if terms.higgs {
                let m = phi[*x].dagger().mul(&u[i]).mul(&phi[*y]);
                s += m.a[0].re;
            }
            if terms.link_mass {
                s += u[i].re_trace();
            }
        }
        s
    };

    let moved: Vec<Link> = EDGES
        .iter()
        .zip(&links)
        .map(|((x, y), u)| g[*x].mul(u).mul(&g[*y].dagger()))
        .collect();
    let moved_phi: Vec<Link> = phi.iter().zip(&g).map(|(p, g)| g.mul(p)).collect();
    GaugeShift {
        action: (action(&moved, &moved_phi) - action(&links, &phi)).abs(),
        links: links
            .iter()
            .zip(&moved)
            .map(|(a, b)| (a.re_trace() - b.re_trace()).abs())
            .fold(0.0, f64::max),
    }
}

/// `u = ⟨Re Tr U⟩/N` for one plaquette with weight `exp((β/N) Re Tr U)`, by
/// trapezoid quadrature of the Weyl integral over the maximal torus. Supports
/// U(1), SU(2) and SU(3); `None` for any other `n`.
pub(crate) fn plaquette_ratio(n: usize, beta: f64) -> Option<f64> {
    const GRID: usize = 192;
    let node = |j: usize| -PI + 2.0 * PI * (j as f64) / (GRID as f64);
    // Subtract the maximum of the exponent, so that large β cannot overflow.
    let mut num = 0.0;
    let mut den = 0.0;
    let mut add = |re_tr: f64, haar: f64| {
        let nf = n as f64;
        let w = haar * (beta * (re_tr / nf - 1.0)).exp();
        num += w * re_tr / nf;
        den += w;
    };
    match n {
        1 => (0..GRID).for_each(|j| add(node(j).cos(), 1.0)),
        2 => (0..GRID).for_each(|j| {
            let t = node(j);
            add(2.0 * t.cos(), t.sin().powi(2));
        }),
        3 => {
            for i in 0..GRID {
                for j in 0..GRID {
                    let (a, b) = (node(i), node(j));
                    let c = -a - b;
                    let vandermonde = |x: f64, y: f64| 4.0 * ((x - y) / 2.0).sin().powi(2);
                    add(
                        a.cos() + b.cos() + c.cos(),
                        vandermonde(a, b) * vandermonde(b, c) * vandermonde(a, c),
                    );
                }
            }
        }
        _ => return None,
    }
    Some(num / den)
}

/// Small-β limit of [`plaquette_ratio`] per unit β: 1/2 for U(1), 1/4 for
/// SU(2) and 1/(2N²) for N ≥ 3. SU(2) is not 1/(2N²) = 1/8, because its
/// fundamental representation is real: both `Tr U` and `Tr U†` contribute.
pub(crate) fn leading_ratio_per_beta(n: usize) -> f64 {
    match n {
        1 => 0.5,
        2 => 0.25,
        _ => 1.0 / (2.0 * (n * n) as f64),
    }
}

/// One-loop coefficient `b₀ = (11/3) C_A − (2/3) n_f − (1/6) n_s` for SU(N)
/// with `n_f` Dirac fermions and `n_s` complex scalars in the fundamental,
/// and `b₀ = −(4/3) n_f − (1/3) n_s` for U(1) with unit charges.
/// `dg/d ln μ = −b₀ g³/16π²`, so asymptotic freedom is `b₀ > 0`.
pub(crate) fn one_loop_b0(n: usize, dirac_flavours: u32, complex_scalars: u32) -> f64 {
    let (nf, ns) = (f64::from(dirac_flavours), f64::from(complex_scalars));
    if n == 1 {
        -(4.0 / 3.0) * nf - ns / 3.0
    } else {
        (11.0 / 3.0) * n as f64 - (2.0 / 3.0) * nf - ns / 6.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PURE: ActionTerms = ActionTerms {
        rectangle: false,
        higgs: false,
        link_mass: false,
    };

    /// `I_ν(x)` by its power series, independent of the quadrature.
    fn bessel_i(nu: i32, x: f64) -> f64 {
        let nu = nu.unsigned_abs();
        let mut term = (1..=nu).fold(1.0, |t, k| t * (x / 2.0) / f64::from(k));
        let mut sum = term;
        for k in 1..200 {
            term *= (x / 2.0).powi(2) / (f64::from(k) * f64::from(k + nu));
            sum += term;
        }
        sum
    }

    #[test]
    fn links_are_special_unitary() {
        for n in [1, 2, 3] {
            let u = Link::generic(n, 5);
            let unit = u.mul(&u.dagger());
            for i in 0..n {
                for j in 0..n {
                    let want = if i == j { 1.0 } else { 0.0 };
                    assert!((unit.a[i * n + j].re - want).abs() < 1e-12);
                    assert!(unit.a[i * n + j].im.abs() < 1e-12);
                }
            }
        }
    }

    #[test]
    fn wilson_loops_are_invariant_and_wrong_terms_are_not() {
        for n in [1, 2, 3] {
            for terms in [
                PURE,
                ActionTerms {
                    rectangle: true,
                    ..PURE
                },
                ActionTerms {
                    higgs: true,
                    ..PURE
                },
            ] {
                let s = gauge_shift(n, terms);
                assert!(s.action < 1e-12, "N = {n} {terms:?}: {s:?}");
                assert!(s.links > 0.1, "the transformation must be nontrivial");
            }
            let mass = ActionTerms {
                link_mass: true,
                ..PURE
            };
            assert!(gauge_shift(n, mass).action > 1e-2, "N = {n}");
            assert!(gauge_shift_as(n, PURE, false).action > 1e-2, "N = {n}");
        }
    }

    #[test]
    fn plaquette_ratio_matches_bessel_references() {
        for beta in [0.3, 1.0, 2.3, 6.0, 20.0] {
            let u1 = bessel_i(1, beta) / bessel_i(0, beta);
            assert!((plaquette_ratio(1, beta).unwrap() - u1).abs() < 1e-10);
            let su2 = bessel_i(2, beta) / bessel_i(1, beta);
            assert!((plaquette_ratio(2, beta).unwrap() - su2).abs() < 1e-10);
            // SU(3): Z(β) = Σ_n det I_{j−k+n}(β/3) and u = d ln Z/dβ.
            let z = |b: f64| -> f64 {
                (-12..=12)
                    .map(|n| {
                        let i = |k: i32| bessel_i(n + k, b / 3.0);
                        i(0) * (i(0) * i(0) - i(1) * i(-1)) - i(1) * (i(-1) * i(0) - i(1) * i(-2))
                            + i(2) * (i(-1) * i(-1) - i(0) * i(-2))
                    })
                    .sum()
            };
            let h = 1e-4;
            let su3 = (z(beta + h).ln() - z(beta - h).ln()) / (2.0 * h);
            let got = plaquette_ratio(3, beta).unwrap();
            assert!((got - su3).abs() < 1e-7, "β = {beta}: {got} vs {su3}");
        }
        assert!(plaquette_ratio(4, 1.0).is_none());
    }

    #[test]
    fn small_beta_limit_is_a_quarter_for_su2_not_an_eighth() {
        for n in [1, 2, 3] {
            let slope = plaquette_ratio(n, 1e-4).unwrap() / 1e-4;
            assert!(
                (slope - leading_ratio_per_beta(n)).abs() < 1e-5,
                "N = {n}: {slope}"
            );
        }
        assert!((leading_ratio_per_beta(2) - 0.125).abs() > 0.1);
    }

    #[test]
    fn one_loop_coefficient_knows_the_flavour_bound() {
        assert!((one_loop_b0(3, 0, 0) - 11.0).abs() < 1e-12);
        assert!(one_loop_b0(3, 16, 0) > 0.0);
        assert!(one_loop_b0(3, 17, 0) < 0.0);
        assert_eq!(one_loop_b0(1, 0, 0), 0.0);
        assert!(one_loop_b0(1, 1, 0) < 0.0);
    }
}
