//! Reusable pieces: second-order jets, static-metric observables, a
//! Sturm–Liouville eigenvalue solver, quadrature and exact identities.

use physis_numeric::Ratio;
use std::ops::{Add, Div, Mul, Sub};

/// A value with its first two derivatives in one variable.
#[derive(Clone, Copy, Debug)]
pub struct Jet {
    /// Value.
    pub v: f64,
    /// First derivative.
    pub d: f64,
    /// Second derivative.
    pub dd: f64,
}

impl Jet {
    /// The independent variable at `x`.
    pub fn var(x: f64) -> Self {
        Jet {
            v: x,
            d: 1.0,
            dd: 0.0,
        }
    }

    /// A constant.
    pub fn c(v: f64) -> Self {
        Jet { v, d: 0.0, dd: 0.0 }
    }

    fn chain(self, g: f64, g1: f64, g2: f64) -> Self {
        Jet {
            v: g,
            d: g1 * self.d,
            dd: g2 * self.d * self.d + g1 * self.dd,
        }
    }

    /// Real power.
    pub fn powf(self, p: f64) -> Self {
        let v = self.v.powf(p);
        self.chain(v, p * v / self.v, p * (p - 1.0) * v / (self.v * self.v))
    }

    /// Arctangent.
    pub fn atan(self) -> Self {
        let q = 1.0 / (1.0 + self.v * self.v);
        self.chain(self.v.atan(), q, -2.0 * self.v * q * q)
    }
}

impl Add for Jet {
    type Output = Jet;
    fn add(self, o: Jet) -> Jet {
        Jet {
            v: self.v + o.v,
            d: self.d + o.d,
            dd: self.dd + o.dd,
        }
    }
}

impl Sub for Jet {
    type Output = Jet;
    fn sub(self, o: Jet) -> Jet {
        self + Jet::c(-1.0) * o
    }
}

impl Mul for Jet {
    type Output = Jet;
    fn mul(self, o: Jet) -> Jet {
        Jet {
            v: self.v * o.v,
            d: self.d * o.v + self.v * o.d,
            dd: self.dd * o.v + 2.0 * self.d * o.d + self.v * o.dd,
        }
    }
}

impl Div for Jet {
    type Output = Jet;
    fn div(self, o: Jet) -> Jet {
        self * o.chain(1.0 / o.v, -1.0 / (o.v * o.v), 2.0 / (o.v * o.v * o.v))
    }
}

/// `ds² = -f dt² + dr²/f + ρ² dΩ²`, given as functions of a jet.
pub struct StaticMetric<F, R> {
    /// Lapse function `f(r)`.
    pub f: F,
    /// Areal radius `ρ(r)`.
    pub rho: R,
}

/// Thin-disk summary for a [`StaticMetric`].
#[derive(Clone, Copy, Debug)]
pub struct Disk {
    /// Coordinate radius of the innermost stable circular orbit.
    pub isco: f64,
    /// Binding efficiency `1 - E(isco)`.
    pub efficiency: f64,
    /// Radius where the Novikov–Thorne flux is largest.
    pub peak: f64,
    /// Largest value of the flux in units of `Mdot/(4π r_unit²)`.
    pub flux: f64,
}

impl<F: Fn(Jet) -> Jet, R: Fn(Jet) -> Jet> StaticMetric<F, R> {
    fn at(&self, r: f64) -> (Jet, Jet) {
        ((self.f)(Jet::var(r)), (self.rho)(Jet::var(r)))
    }

    /// Outermost root of `f` below `from`.
    pub fn horizon(&self, from: f64) -> Option<f64> {
        outer_root(|r| self.at(r).0.v, from)
    }

    /// `f'(r_h)/(4π)`.
    pub fn temperature(&self, from: f64) -> Option<f64> {
        let h = self.horizon(from)?;
        Some(self.at(h).0.d / (4.0 * std::f64::consts::PI))
    }

    /// Outermost circular null orbit below `from`.
    pub fn photon_sphere(&self, from: f64) -> Option<f64> {
        outer_root(
            |r| {
                let (f, p) = self.at(r);
                2.0 * f.v * p.d - p.v * f.d
            },
            from,
        )
    }

    /// Critical impact parameter for an observer at infinity.
    pub fn shadow(&self, from: f64) -> Option<f64> {
        let (f, p) = self.at(self.photon_sphere(from)?);
        Some(p.v / f.v.sqrt())
    }

    /// Orbital frequency and Lyapunov exponent of the photon sphere.
    pub fn null_orbit(&self, from: f64) -> Option<(f64, f64)> {
        let (f, p) = self.at(self.photon_sphere(from)?);
        let barrier = f / (p * p);
        let lyapunov = (-0.5 * f.v * p.v * p.v * barrier.dd).sqrt();
        Some((f.v.sqrt() / p.v, lyapunov))
    }

    /// Specific energy, angular momentum and frequency of a circular orbit.
    pub fn circular(&self, r: f64) -> (f64, f64, f64) {
        let (f, p) = self.at(r);
        let den = 2.0 * f.v * p.d - p.v * f.d;
        (
            (2.0 * f.v * f.v * p.d / den).sqrt(),
            (p.v.powi(3) * f.d / den).sqrt(),
            (f.d / (2.0 * p.v * p.d)).sqrt(),
        )
    }

    /// Outermost radius below `from` where `dL²/dr` changes sign.
    pub fn isco(&self, from: f64) -> Option<f64> {
        outer_root(
            |r| {
                let (f, p) = self.at(r);
                let num = p.v.powi(3) * f.d;
                let den = 2.0 * f.v * p.d - p.v * f.d;
                let dnum = 3.0 * p.v * p.v * p.d * f.d + p.v.powi(3) * f.dd;
                let dden = f.d * p.d + 2.0 * f.v * p.dd - p.v * f.dd;
                dnum * den - num * dden
            },
            from,
        )
    }

    /// Novikov–Thorne disk with a stress-free inner edge, searched to `out`.
    pub fn disk(&self, from: f64, out: f64) -> Option<Disk> {
        let isco = self.isco(from)?;
        let n = 6000;
        let h = (out - isco) / n as f64;
        let e = 1e-5;
        let (mut integral, mut peak, mut flux) = (0.0, isco, 0.0);
        for i in 0..n {
            let mid = isco + (i as f64 + 0.5) * h;
            let (en, l, w) = self.circular(mid);
            let dl = (self.circular(mid + e).1 - self.circular(mid - e).1) / (2.0 * e);
            integral += h * (en - w * l) * dl;
            let r = isco + (i as f64 + 1.0) * h;
            let (en, l, w) = self.circular(r);
            let dw = (self.circular(r + e).2 - self.circular(r - e).2) / (2.0 * e);
            let here = -dw / (en - w * l).powi(2) * integral / r;
            if here > flux {
                (peak, flux) = (r, here);
            }
        }
        Some(Disk {
            isco,
            efficiency: 1.0 - self.circular(isco).0,
            peak,
            flux,
        })
    }
}

/// Outermost sign change of `g` below `from`, by geometric scan and bisection.
pub fn outer_root(g: impl Fn(f64) -> f64, from: f64) -> Option<f64> {
    let sign = g(from) > 0.0;
    let (mut hi, floor) = (from, from * 1e-6);
    while hi > floor {
        let mut lo = hi * 0.999;
        if (g(lo) > 0.0) != sign {
            for _ in 0..60 {
                let mid = 0.5 * (lo + hi);
                if (g(mid) > 0.0) == sign {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            return Some(0.5 * (lo + hi));
        }
        hi = lo;
    }
    None
}

/// Eigenvalue `n` (from zero) of `-ψ'' + V ψ = λψ` with `ψ = 0` at both ends.
///
/// The independent variable may be replaced by `u` with `dy = weight(u) du`,
/// `weight >= 0`. Prüfer angle, fixed-step RK4 and bisection on `0..upper`.
pub fn dirichlet_eigenvalue(
    n: u32,
    (a, b): (f64, f64),
    weight: impl Fn(f64) -> f64,
    potential: impl Fn(f64) -> f64,
    upper: f64,
    steps: u32,
) -> f64 {
    let h = (b - a) / f64::from(steps);
    let target = f64::from(n + 1) * std::f64::consts::PI;
    let angle = |lambda: f64| {
        let s = lambda.sqrt();
        let g = |u: f64, t: f64| {
            let (sin, cos) = t.sin_cos();
            weight(u) * (s * cos * cos + (lambda - potential(u)) / s * sin * sin)
        };
        let mut t = 0.0;
        for i in 0..steps {
            let u = a + f64::from(i) * h;
            let k1 = g(u, t);
            let k2 = g(u + 0.5 * h, t + 0.5 * h * k1);
            let k3 = g(u + 0.5 * h, t + 0.5 * h * k2);
            let k4 = g(u + h, t + h * k3);
            t += h / 6.0 * (k1 + 2.0 * k2 + 2.0 * k3 + k4);
        }
        t
    };
    let (mut lo, mut hi) = (1e-9, upper);
    for _ in 0..48 {
        let mid = 0.5 * (lo + hi);
        if angle(mid) < target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// Composite Simpson rule on `2·half` panels.
pub fn simpson(g: impl Fn(f64) -> f64, a: f64, b: f64, half: u32) -> f64 {
    let h = (b - a) / f64::from(2 * half);
    let mut sum = g(a) + g(b);
    for i in 1..2 * half {
        sum += g(a + f64::from(i) * h) * if i % 2 == 1 { 4.0 } else { 2.0 };
    }
    sum * h / 3.0
}

/// Whether `g` vanishes at `degree + 1` distinct positive integers.
///
/// If the caller can bound the degree of the numerator of `g` by `degree`,
/// `true` proves the rational identity `g = 0` in that variable. A `false`
/// is a counterexample whatever the degree.
pub fn vanishes(degree: i128, g: impl Fn(Ratio) -> Ratio) -> bool {
    (1..=degree + 1).all(|n| g(Ratio::int(n)).is_zero())
}

/// Whether `x` equals `printed` within half a unit of its last printed digit.
/// `slack` widens that for quantities read off a coarse grid.
pub fn matches_print(x: f64, printed: f64, last_digit: f64, slack: f64) -> bool {
    (x - printed).abs() <= 0.5 * last_digit * (1.0 + 1e-9) + slack
}

#[cfg(test)]
mod tests {
    use super::*;

    fn schwarzschild() -> StaticMetric<impl Fn(Jet) -> Jet, impl Fn(Jet) -> Jet> {
        StaticMetric {
            f: |r| Jet::c(1.0) - Jet::c(2.0) / r,
            rho: |r| r,
        }
    }

    #[test]
    fn schwarzschild_observables() {
        let m = schwarzschild();
        assert!((m.horizon(50.0).unwrap() - 2.0).abs() < 1e-12);
        assert!((m.photon_sphere(50.0).unwrap() - 3.0).abs() < 1e-12);
        assert!((m.shadow(50.0).unwrap() - 27f64.sqrt()).abs() < 1e-12);
        assert!((m.isco(50.0).unwrap() - 6.0).abs() < 1e-9);
        let t = m.temperature(50.0).unwrap();
        assert!((t * 8.0 * std::f64::consts::PI - 1.0).abs() < 1e-12);
        let (w, l) = m.null_orbit(50.0).unwrap();
        assert!((w - l).abs() < 1e-12);
    }

    #[test]
    fn box_and_oscillator_spectra() {
        let pi = std::f64::consts::PI;
        let e = dirichlet_eigenvalue(4, (0.0, 1.0), |_| 1.0, |_| 0.0, 1e4, 2000);
        assert!((e - 25.0 * pi * pi).abs() < 1e-6);
        let e = dirichlet_eigenvalue(3, (-9.0, 9.0), |_| 1.0, |x| x * x, 1e3, 6000);
        assert!((e - 7.0).abs() < 1e-6);
    }

    #[test]
    fn identity_testing_separates_equal_from_close() {
        let one = Ratio::int(1);
        assert!(vanishes(2, |x| (x + one) * (x - one) - (x * x - one)));
        assert!(!vanishes(2, |x| (x + one) * (x - one)
            - (x * x - Ratio::new(1001, 1000))));
    }
}
