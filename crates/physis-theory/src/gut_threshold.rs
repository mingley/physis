//! How far thresholds and two-loop running move the unification relation.
//!
//! One-loop unification with every new particle at one end of the running
//! is the exact relation `Σ w_i α_i⁻¹(M_Z) = 0` (see
//! [`GaugeRunning::unification_weights`]). Everything the one-loop claims
//! leave out enters as a single number `S` on the right-hand side:
//!
//! ```text
//! α_3⁻¹(M_Z) = −w_1 α_1⁻¹(M_Z) − w_2 α_2⁻¹(M_Z) + S
//! S = S_scheme + S_light + S_heavy + S_gauge2 + S_top
//! ```
//!
//! - `S_scheme = Σ w_i C_i / 12π`, `C = (0, 2, 3)`: finite matching between
//!   MS-bar inputs and the unified theory. No mass enters it.
//! - `S_light`, `S_heavy`: leading-log thresholds, `±Σ_i w_i b_i^R / 2π`
//!   times `ln M` for each multiplet `R`. `b_i^R` is computed from the
//!   representation, not typed in. Linear in every `ln M`, so the range over
//!   a box of independent masses is attained at a corner and is exact.
//! - `S_gauge2 = ∫ Σ_ij w_i b_ij α_j / 8π² dt`: two-loop gauge running.
//! - `S_top = −∫ Σ_i w_i C_i^t h_t² / 32π³ dt`: top Yukawa.
//!
//! The integrals are enclosed with an interval Euler method: outward-rounded
//! `f64` boxes that contain the trajectory over each step. That bounds the
//! arithmetic and truncation error of *this* order. It does not bound what
//! the order leaves out: three-loop terms, finite electroweak-scale
//! superpartner corrections, bottom/tau Yukawas (large `tan β`), two-loop
//! coefficients for a split spectrum between thresholds, and Planck-suppressed
//! operators.
//!
//! Mass ranges are predeclared: each superpartner multiplet independently in
//! `[M_Z, 10 TeV]`, each heavy multiplet independently within a factor 10 of a
//! common scale, `h_t² ∈ [0, 1.2]`. They are chosen assumptions, not
//! measurements and not a likelihood.

use std::f64::consts::PI;
use std::sync::OnceLock;

use physis_data::pdg_2022_alpha_s_mz;
use physis_model::constants::z_mass_gev;
use physis_numeric::{Interval, Ratio};

use crate::rge::GaugeRunning;

/// Upper end of the superpartner mass box, GeV. The lower end is `M_Z`.
pub const LIGHT_MASS_MAX_GEV: f64 = 10_000.0;
/// Each heavy multiplet lies within this factor of a common scale.
pub const HEAVY_SPLIT: f64 = 10.0;
/// Upper end of the top-Yukawa-squared box.
pub const TOP_YUKAWA_SQ_MAX: f64 = 1.2;

const STEP: f64 = 1.0 / 16.0;
const MAX_STEPS: usize = 1200;

/// Outward-rounded `f64` interval. Each operation is widened by more than
/// the half-ulp error of IEEE arithmetic (and of `ln`, taken as < 4 ulp).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bound {
    /// Lower end.
    pub lo: f64,
    /// Upper end.
    pub hi: f64,
}

impl Bound {
    /// The interval `[lo, hi]`, taken as exact floats.
    pub fn new(lo: f64, hi: f64) -> Self {
        assert!(lo <= hi, "reversed bound [{lo}, {hi}]");
        Self { lo, hi }
    }
    /// A single float.
    pub fn point(x: f64) -> Self {
        Self::new(x, x)
    }
    fn outward(lo: f64, hi: f64) -> Self {
        let pad = |x: f64| x.abs() * 4.0 * f64::EPSILON + f64::MIN_POSITIVE;
        Self::new(lo - pad(lo), hi + pad(hi))
    }
    fn ratio(r: Ratio) -> Self {
        let x = r.to_f64();
        Self::outward(x, x)
    }
    fn of_interval(i: Interval) -> Self {
        Self::ratio(i.lo).hull(Self::ratio(i.hi))
    }
    /// Smallest interval containing both.
    pub fn hull(self, o: Self) -> Self {
        Self::new(self.lo.min(o.lo), self.hi.max(o.hi))
    }
    /// Sum.
    pub fn plus(self, o: Self) -> Self {
        Self::outward(self.lo + o.lo, self.hi + o.hi)
    }
    /// Product.
    pub fn times(self, o: Self) -> Self {
        let c = [
            self.lo * o.lo,
            self.lo * o.hi,
            self.hi * o.lo,
            self.hi * o.hi,
        ];
        Self::outward(
            c.iter().copied().fold(f64::INFINITY, f64::min),
            c.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        )
    }
    fn recip(self) -> Self {
        assert!(self.lo > 0.0, "coupling left the perturbative domain");
        Self::outward(1.0 / self.hi, 1.0 / self.lo)
    }
    /// `ln` of a positive interval.
    pub fn ln(self) -> Self {
        assert!(self.lo > 0.0);
        Self::outward(self.lo.ln(), self.hi.ln())
    }
    fn width(self) -> f64 {
        self.hi - self.lo
    }
    /// Rational interval containing this one, on a `10^-6` grid.
    pub fn to_interval(self) -> Interval {
        const D: f64 = 1_000_000.0;
        // The extra unit absorbs the rounding of the product.
        Interval::new(
            Ratio::new((self.lo * D).floor() as i128 - 1, D as i128),
            Ratio::new((self.hi * D).ceil() as i128 + 1, D as i128),
        )
    }
}

fn pi() -> Bound {
    Bound::outward(PI, PI)
}

fn over_two_pi(r: Ratio) -> Bound {
    Bound::ratio(r).times(pi().times(Bound::point(2.0)).recip())
}

#[derive(Clone, Copy)]
enum Kind {
    /// Weyl fermion.
    Weyl,
    /// Complex scalar.
    Complex,
    /// Real scalar.
    Real,
    /// Chiral superfield: one Weyl fermion and one complex scalar.
    Chiral,
    /// Massive vector with its Goldstone mode, counted per complex pair.
    Vector,
    /// Massive vector supermultiplet, counted per complex pair.
    VectorSuper,
}

impl Kind {
    /// One-loop beta contribution per unit Dynkin index.
    fn weight(self) -> Ratio {
        match self {
            Kind::Weyl => Ratio::new(2, 3),
            Kind::Complex => Ratio::new(1, 3),
            Kind::Real => Ratio::new(1, 6),
            Kind::Chiral => Ratio::int(1),
            Kind::Vector => Ratio::int(-7),
            Kind::VectorSuper => Ratio::int(-4),
        }
    }
}

/// A multiplet with its own threshold.
#[derive(Clone, Copy)]
pub struct Multiplet {
    /// Name used in tables and evidence.
    pub name: &'static str,
    kind: Kind,
    color: i128,
    weak: i128,
    y: Ratio,
    copies: i128,
}

const fn m(
    name: &'static str,
    kind: Kind,
    color: i128,
    weak: i128,
    y: Ratio,
    copies: i128,
) -> Multiplet {
    Multiplet {
        name,
        kind,
        color,
        weak,
        y,
        copies,
    }
}

const ZERO: Ratio = Ratio::int(0);

/// MSSM states beyond the Standard Model. Three degenerate generations.
pub const SUPERPARTNERS: &[Multiplet] = &[
    m("gluino", Kind::Weyl, 8, 1, ZERO, 1),
    m("wino", Kind::Weyl, 1, 3, ZERO, 1),
    m("higgsino", Kind::Weyl, 1, 2, Ratio::new(1, 2), 2),
    m("heavy Higgs", Kind::Complex, 1, 2, Ratio::new(1, 2), 1),
    m("squark Q", Kind::Complex, 3, 2, Ratio::new(1, 6), 3),
    m("squark U", Kind::Complex, 3, 1, Ratio::new(2, 3), 3),
    m("squark D", Kind::Complex, 3, 1, Ratio::new(1, 3), 3),
    m("slepton L", Kind::Complex, 1, 2, Ratio::new(1, 2), 3),
    m("slepton E", Kind::Complex, 1, 1, Ratio::int(1), 3),
];

/// Heavy states of minimal supersymmetric SU(5). The octet and triplet of
/// the adjoint are degenerate there and share one mass.
pub const HEAVY_SUSY: &[&[Multiplet]] = &[
    &[m("X vector", Kind::VectorSuper, 3, 2, Ratio::new(5, 6), 1)],
    &[
        m("adjoint octet", Kind::Chiral, 8, 1, ZERO, 1),
        m("adjoint triplet", Kind::Chiral, 1, 3, ZERO, 1),
    ],
    &[m(
        "color-triplet Higgs",
        Kind::Chiral,
        3,
        1,
        Ratio::new(1, 3),
        2,
    )],
];

/// Heavy states of minimal non-supersymmetric SU(5).
pub const HEAVY_PLAIN: &[&[Multiplet]] = &[
    &[m("X vector", Kind::Vector, 3, 2, Ratio::new(5, 6), 1)],
    &[m("adjoint octet", Kind::Real, 8, 1, ZERO, 1)],
    &[m("adjoint triplet", Kind::Real, 1, 3, ZERO, 1)],
    &[m(
        "color-triplet Higgs",
        Kind::Complex,
        3,
        1,
        Ratio::new(1, 3),
        1,
    )],
];

impl Multiplet {
    /// `(b_1, b_2, b_3)` from the representation, GUT-normalized U(1).
    pub fn beta(&self) -> [Ratio; 3] {
        // Dynkin index of the fundamental is 1/2, of the adjoint N.
        let index = |dim: i128, n: i128| match dim {
            1 => ZERO,
            d if d == n => Ratio::new(1, 2),
            d if d == n * n - 1 => Ratio::int(n),
            d => panic!("no index for dimension {d} of SU({n})"),
        };
        let k = self.kind.weight() * Ratio::int(self.copies);
        [
            k * Ratio::new(3, 5) * Ratio::int(self.color * self.weak) * self.y * self.y,
            k * Ratio::int(self.color) * index(self.weak, 2),
            k * Ratio::int(self.weak) * index(self.color, 3),
        ]
    }
}

fn dot(w: [Ratio; 3], b: [Ratio; 3]) -> Ratio {
    w[0] * b[0] + w[1] * b[1] + w[2] * b[2]
}

fn sum_beta(group: &[Multiplet]) -> [Ratio; 3] {
    group.iter().fold([ZERO; 3], |a, f| {
        let b = f.beta();
        [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
    })
}

/// Masses and top Yukawa over which `S` is enclosed.
#[derive(Clone, Debug)]
pub struct Spectrum {
    /// `ln(M/M_Z)` for each entry of [`SUPERPARTNERS`].
    pub light: Vec<Bound>,
    /// `ln(M/M_common)` for each heavy group.
    pub heavy: Vec<Bound>,
    /// `h_t²` along the whole trajectory.
    pub top_yukawa_sq: Bound,
}

/// `S` and its parts.
#[derive(Clone, Copy, Debug)]
pub struct Shift {
    /// Finite scheme matching.
    pub scheme: Bound,
    /// Superpartner logs.
    pub light: Bound,
    /// Unification-scale logs.
    pub heavy: Bound,
    /// Two-loop gauge running.
    pub gauge2: Bound,
    /// Top Yukawa.
    pub top: Bound,
}

impl Shift {
    /// The full shift.
    pub fn total(&self) -> Bound {
        self.scheme
            .plus(self.light)
            .plus(self.heavy)
            .plus(self.gauge2)
            .plus(self.top)
    }
}

/// `ln(M/M_Z)` for a mass range in GeV.
pub fn log_mass(lo: f64, hi: f64) -> Bound {
    Bound::new(lo, hi)
        .times(Bound::point(z_mass_gev().value()).recip())
        .ln()
}

/// The supersymmetric or plain theory, with its Standard Model low end.
#[derive(Clone, Copy)]
pub struct ThresholdModel {
    susy: bool,
    high: GaugeRunning,
    low: GaugeRunning,
}

impl ThresholdModel {
    /// Build for either setting of the `supersymmetric` knob.
    pub fn new(susy: bool) -> Self {
        let low = GaugeRunning::standard_model();
        let high = if susy { GaugeRunning::mssm() } else { low };
        Self { susy, high, low }
    }

    /// The one-loop running above all superpartners.
    pub fn running(&self) -> &GaugeRunning {
        &self.high
    }

    /// Heavy multiplets, grouped by shared mass.
    pub fn heavy_groups(&self) -> &'static [&'static [Multiplet]] {
        if self.susy {
            HEAVY_SUSY
        } else {
            HEAVY_PLAIN
        }
    }

    /// Superpartners, empty without supersymmetry.
    pub fn light_multiplets(&self) -> &'static [Multiplet] {
        if self.susy {
            SUPERPARTNERS
        } else {
            &[]
        }
    }

    /// All superpartners at one mass, no heavy splitting, fixed `h_t²`.
    pub fn degenerate(&self, mass_gev: f64, top_yukawa_sq: f64) -> Spectrum {
        Spectrum {
            light: vec![log_mass(mass_gev, mass_gev); self.light_multiplets().len()],
            heavy: vec![Bound::point(0.0); self.heavy_groups().len()],
            top_yukawa_sq: Bound::point(top_yukawa_sq),
        }
    }

    /// Independent masses over a box.
    pub fn mass_box(&self, light_gev: (f64, f64), heavy_split: f64) -> Spectrum {
        let l = Bound::point(heavy_split).ln().hi;
        Spectrum {
            light: vec![log_mass(light_gev.0, light_gev.1); self.light_multiplets().len()],
            heavy: vec![Bound::new(-l, l); self.heavy_groups().len()],
            top_yukawa_sq: Bound::new(0.0, TOP_YUKAWA_SQ_MAX),
        }
    }

    /// The predeclared box from the module docs.
    pub fn declared_box(&self) -> Spectrum {
        self.mass_box((z_mass_gev().value(), LIGHT_MASS_MAX_GEV), HEAVY_SPLIT)
    }

    /// Coefficient of `ln M` in `S` for a superpartner.
    pub fn light_coefficient(&self, f: &Multiplet) -> Bound {
        over_two_pi(-dot(self.high.unification_weights(), f.beta()))
    }

    /// Coefficient of `ln M` in `S` for a heavy group.
    pub fn heavy_coefficient(&self, g: &[Multiplet]) -> Bound {
        over_two_pi(-dot(self.high.unification_weights(), sum_beta(g)))
    }

    /// Enclose `S` over `spectrum`.
    pub fn shift(&self, spectrum: &Spectrum) -> Shift {
        let w = self.high.unification_weights();
        let zero = Bound::point(0.0);
        let light_fields = self.light_multiplets();
        let groups = self.heavy_groups();
        assert_eq!(spectrum.light.len(), light_fields.len());
        assert_eq!(spectrum.heavy.len(), groups.len());

        let scheme =
            Bound::ratio(dot(w, [ZERO, Ratio::new(2, 12), Ratio::new(3, 12)])).times(pi().recip());
        let light = light_fields
            .iter()
            .zip(&spectrum.light)
            .fold(zero, |a, (f, l)| {
                a.plus(self.light_coefficient(f).times(*l))
            });
        let heavy = groups.iter().zip(&spectrum.heavy).fold(zero, |a, (g, l)| {
            a.plus(self.heavy_coefficient(g).times(*l))
        });

        // Thresholds move the α_1/α_2 meeting point, the upper limit of the
        // two-loop integrals. Widen it by the full one-loop effect.
        let split = |b: [Ratio; 3]| (b[0] - b[1]).to_f64().abs();
        let mut margin = 0.0;
        for (f, l) in light_fields.iter().zip(&spectrum.light) {
            margin += split(f.beta()) * l.width();
        }
        for (g, l) in groups.iter().zip(&spectrum.heavy) {
            margin += split(sum_beta(g)) * l.lo.abs().max(l.hi.abs());
        }
        margin /= (self.high.b[0] - self.high.b[1]).abs();

        let (gauge2, top) = match spectrum.light.iter().copied().reduce(Bound::hull) {
            None => self.integrals(None, margin, spectrum.top_yukawa_sq),
            Some(range) => {
                // One common superpartner scale for the two-loop pieces,
                // scanned over the whole range one step cell at a time.
                let first = (range.lo.max(0.0) / STEP).floor() as usize;
                let last = (range.hi.max(0.0) / STEP).floor() as usize;
                (first..=last)
                    .map(|cell| self.integrals(Some(cell), margin, spectrum.top_yukawa_sq))
                    .reduce(|a, b| (a.0.hull(b.0), a.1.hull(b.1)))
                    .expect("at least one cell")
            }
        };
        Shift {
            scheme,
            light,
            heavy,
            gauge2,
            top,
        }
    }

    /// Two-loop gauge and Yukawa parts of `S` when the common superpartner
    /// threshold lies somewhere in step `cell` (`None`: no threshold).
    fn integrals(&self, cell: Option<usize>, margin: f64, h2: Bound) -> (Bound, Bound) {
        let w = self.high.unification_weights().map(Bound::ratio);
        let eight_pi2 = pi().times(pi()).times(Bound::point(8.0)).recip();
        let two_pi = pi().times(Bound::point(2.0)).recip();
        let yuk = eight_pi2.times(pi().times(Bound::point(4.0)).recip());
        let h = Bound::point(STEP);
        let neg = |x: Bound| Bound::new(-x.hi, -x.lo);
        let real = |x: f64| Bound::outward(x, x);
        const TOP_SM: [f64; 3] = [1.7, 1.5, 2.0];
        const TOP_MSSM: [f64; 3] = [5.2, 6.0, 4.0];

        // (d(α_i⁻¹)/dt, gauge integrand, top integrand) for one regime.
        let regime = |run: &GaugeRunning, ct: [f64; 3], y: [Bound; 3]| {
            let mut d = [Bound::point(0.0); 3];
            let mut g = Bound::point(0.0);
            // Combine the weights before multiplying by the h_t² interval.
            let wc = (0..3).fold(Bound::point(0.0), |a, i| a.plus(w[i].times(real(ct[i]))));
            let t = neg(wc.times(h2).times(yuk));
            for i in 0..3 {
                let top = real(ct[i]).times(h2).times(yuk);
                d[i] = neg(real(run.b[i]).times(two_pi)).plus(top);
            }
            for j in 0..3 {
                let a = y[j].recip().times(eight_pi2);
                // Combine the weights first: w·b_·j is exact up to rounding.
                let mut wb = Bound::point(0.0);
                for i in 0..3 {
                    let bij = real(run.b2[i][j]);
                    d[i] = d[i].plus(neg(bij.times(a)));
                    wb = wb.plus(w[i].times(bij));
                }
                g = g.plus(wb.times(a));
            }
            (d, g, t)
        };
        let high_top = if self.susy { TOP_MSSM } else { TOP_SM };
        let rates = |k: usize, y: [Bound; 3]| match cell {
            Some(c) if k < c => regime(&self.low, TOP_SM, y),
            Some(c) if k == c => {
                let (a, b) = (
                    regime(&self.low, TOP_SM, y),
                    regime(&self.high, high_top, y),
                );
                (
                    [
                        a.0[0].hull(b.0[0]),
                        a.0[1].hull(b.0[1]),
                        a.0[2].hull(b.0[2]),
                    ],
                    a.1.hull(b.1),
                    a.2.hull(b.2),
                )
            }
            _ => regime(&self.high, high_top, y),
        };

        let mut y = self.input_box();
        let (mut g, mut t) = (Bound::point(0.0), Bound::point(0.0));
        // path[k] encloses both integrals up to any point of step k.
        let mut path = Vec::new();
        let (mut first, mut last) = (None, None);
        for k in 0..MAX_STEPS {
            // Picard: find a box the trajectory cannot leave in one step.
            let step = Bound::new(0.0, STEP);
            let mut trial = y.map(|v| Bound::new(v.lo - 0.05, v.hi + 0.05));
            let mut out = rates(k, trial);
            for attempt in 0.. {
                let image: [Bound; 3] = std::array::from_fn(|i| y[i].plus(step.times(out.0[i])));
                let inside =
                    (0..3).all(|i| trial[i].lo <= image[i].lo && image[i].hi <= trial[i].hi);
                if inside {
                    trial = image;
                    out = rates(k, trial);
                    break;
                }
                assert!(attempt < 40, "no enclosure for step {k}");
                trial = image.map(|v| Bound::new(v.lo - 0.05, v.hi + 0.05));
                out = rates(k, trial);
            }
            y = std::array::from_fn(|i| y[i].plus(h.times(out.0[i])));
            path.push((g.plus(step.times(out.1)), t.plus(step.times(out.2))));
            g = g.plus(h.times(out.1));
            t = t.plus(h.times(out.2));
            // α_1⁻¹ − α_2⁻¹ over the step decides where the lines can meet.
            if first.is_none() && trial[0].lo <= trial[1].hi {
                first = Some(k as f64 * STEP);
            }
            if last.is_none() && y[0].hi < y[1].lo {
                last = Some((k + 1) as f64 * STEP);
            }
            if let Some(end) = last {
                if (k + 1) as f64 * STEP >= end + margin {
                    let start = first.expect("crossing seen before it ended") - margin;
                    let from = (start.max(0.0) / STEP).floor() as usize;
                    return path[from..]
                        .iter()
                        .copied()
                        .reduce(|a, b| (a.0.hull(b.0), a.1.hull(b.1)))
                        .expect("nonempty path");
                }
            }
        }
        panic!("α_1 and α_2 did not meet within {MAX_STEPS} steps");
    }

    /// Inverse couplings at `M_Z` that feed the integrals: PDG one-sigma
    /// hulls, with `α_s` covering both its measurement and the one-loop
    /// prediction (the choice between them is a three-loop effect).
    fn input_box(&self) -> [Bound; 3] {
        let one = Interval::point(Ratio::int(1));
        let e = physis_data::pdg_2022_inv_alpha_em_mz().statistical;
        let s2 = physis_data::pdg_2024_sin2theta().statistical;
        let a_s = pdg_2022_alpha_s_mz()
            .statistical
            .hull(self.high.predicted_alpha3_mz_interval());
        [
            Interval::point(Ratio::new(3, 5)) * (one - s2) * e,
            s2 * e,
            a_s.recip(),
        ]
        .map(Bound::of_interval)
    }

    /// `S` a measured `α_s` hull would need, given the one-loop inputs:
    /// the range from the easiest to the hardest corner.
    pub fn needed_shift(&self) -> Interval {
        pdg_2022_alpha_s_mz().statistical.recip() - self.high.predicted_alpha3_mz_interval().recip()
    }
}

/// `S` over the predeclared box, as a rational interval. Computed once.
pub fn declared_shift(susy: bool) -> (Shift, Interval) {
    static CACHE: [OnceLock<Shift>; 2] = [OnceLock::new(), OnceLock::new()];
    let s = *CACHE[usize::from(susy)].get_or_init(|| {
        let model = ThresholdModel::new(susy);
        model.shift(&model.declared_box())
    });
    (s, s.total().to_interval())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn total_beta(low: [f64; 3], groups: &[&[Multiplet]]) -> [f64; 3] {
        let mut b = low;
        for f in groups.iter().flat_map(|g| g.iter()) {
            for (x, d) in b.iter_mut().zip(f.beta()) {
                *x += d.to_f64();
            }
        }
        b
    }

    #[test]
    fn multiplet_tables_complete_the_betas() {
        // The superpartner table is exactly MSSM − SM.
        let sm = GaugeRunning::standard_model();
        let mssm = GaugeRunning::mssm();
        let got = total_beta(sm.b, &[SUPERPARTNERS]);
        for (g, want) in got.iter().zip(mssm.b) {
            assert!((g - want).abs() < 1e-12, "{got:?}");
        }
        // Above every heavy threshold SU(5) has a single coupling.
        for (low, groups, want) in [(mssm.b, HEAVY_SUSY, -3.0), (sm.b, HEAVY_PLAIN, -40.0 / 3.0)] {
            for x in total_beta(low, groups) {
                assert!((x - want).abs() < 1e-12, "{x} vs {want}");
            }
        }
    }

    #[test]
    fn complete_multiplets_do_not_move_the_relation() {
        let model = ThresholdModel::new(true);
        // Five squark/slepton multiplets fill three 5bar + 10.
        let mut s = model.degenerate(z_mass_gev().value(), 0.0);
        for l in &mut s.light[4..] {
            *l = Bound::point(3.0);
        }
        let light = model.shift(&s).light;
        assert!(
            light.lo.abs() < 1e-12 && light.hi.abs() < 1e-12,
            "{light:?}"
        );
        // The same holds when all heavy states move together.
        let mut s = model.degenerate(1000.0, 0.0);
        s.heavy = vec![Bound::point(2.0); 3];
        let heavy = model.shift(&s).heavy;
        assert!(
            heavy.lo.abs() < 1e-12 && heavy.hi.abs() < 1e-12,
            "{heavy:?}"
        );
        // A broken-phase top quark shifts all three lines by 2/3 (charge
        // and weak-isospin traces), so its log drops out as well.
        let w = model.running().unification_weights();
        assert_eq!(dot(w, [Ratio::new(2, 3); 3]), Ratio::int(0));
    }

    #[test]
    fn common_superpartner_log_is_nineteen_over_28_pi() {
        let model = ThresholdModel::new(true);
        let c: f64 = SUPERPARTNERS
            .iter()
            .map(|f| model.light_coefficient(f).lo)
            .sum();
        assert!((c - 19.0 / (28.0 * PI)).abs() < 1e-12, "{c}");
        let triplet = model.heavy_coefficient(HEAVY_SUSY[2]);
        assert!((triplet.lo + 9.0 / (14.0 * PI)).abs() < 1e-12);
    }

    #[test]
    fn enclosure_contains_the_rk4_two_loop_gap() {
        // Independent route: integrate the two-loop RGE with RK4 and read S
        // off the crossing. Weights sum to zero, so S there is the gap in
        // α_3⁻¹ between the measured start and the meeting point.
        for susy in [true, false] {
            let model = ThresholdModel::new(susy);
            let run = model.running();
            let w = run.unification_weights().map(|r| r.to_f64());
            let mut y = run.inv_alpha_mz;
            let start: f64 = (0..3).map(|i| w[i] * y[i]).sum();
            let deriv = |y: [f64; 3]| -> [f64; 3] {
                std::array::from_fn(|i| {
                    let two: f64 = (0..3).map(|j| run.b2[i][j] / y[j]).sum();
                    -run.b[i] / (2.0 * PI) - two / (8.0 * PI * PI)
                })
            };
            let h = 0.005;
            while y[0] > y[1] {
                let k1 = deriv(y);
                let k2 = deriv(std::array::from_fn(|i| y[i] + h / 2.0 * k1[i]));
                y = std::array::from_fn(|i| y[i] + h * k2[i]);
            }
            let end: f64 = (0..3).map(|i| w[i] * y[i]).sum();
            let s = start - end;
            let g = model
                .shift(&model.degenerate(z_mass_gev().value(), 0.0))
                .gauge2;
            assert!(g.lo < s && s < g.hi, "susy={susy}: {s} not in {g:?}");
            assert!(g.width() < 0.2, "{g:?}");
        }
    }

    #[test]
    fn two_loop_running_outweighs_the_one_loop_miss() {
        let model = ThresholdModel::new(true);
        let need = model.needed_shift();
        // One-loop MSSM touches the PDG hull once S ≤ −0.02053.
        assert!(need.hi < Ratio::new(-205, 10_000) && need.hi > Ratio::new(-206, 10_000));
        let s = model.shift(&model.degenerate(z_mass_gev().value(), 0.5));
        assert!(s.gauge2.hi / need.hi.to_f64() > 40.0);
        // Scheme matching is −1/(28π) with no mass in it: over half the miss.
        assert!((s.scheme.lo + 1.0 / (28.0 * PI)).abs() < 1e-12);
        assert!(s.scheme.hi / need.hi.to_f64() > 0.55);
    }

    #[test]
    fn declared_box_holds_both_agreement_and_exclusion() {
        let model = ThresholdModel::new(true);
        let data = pdg_2022_alpha_s_mz().statistical;
        let predict = |s: &Spectrum| {
            model
                .running()
                .predicted_alpha3_mz_shifted_interval(model.shift(s).total().to_interval())
        };
        assert!(data.contains(predict(&model.degenerate(2000.0, 0.5))));
        let light = predict(&model.degenerate(z_mass_gev().value(), 0.5));
        let heavy = predict(&model.degenerate(10_000.0, 0.5));
        assert!(data.strictly_left_of(light), "{light}");
        assert!(heavy.strictly_left_of(data), "{heavy}");
        let whole = declared_shift(true).1;
        for m in [z_mass_gev().value(), 2000.0, 10_000.0] {
            let s = model.shift(&model.degenerate(m, 0.5)).total().to_interval();
            assert!(whole.contains(s), "{s} at {m} GeV");
        }
    }

    #[test]
    fn minimal_su5_stays_excluded_under_extreme_splitting() {
        let model = ThresholdModel::new(false);
        let data = pdg_2022_alpha_s_mz().statistical;
        for split in [1.0, HEAVY_SPLIT, 1e4] {
            let s = model.shift(&model.mass_box((1.0, 1.0), split));
            let a = model
                .running()
                .predicted_alpha3_mz_shifted_interval(s.total().to_interval());
            assert!(a.strictly_left_of(data), "split {split}: {a}");
        }
    }
}
