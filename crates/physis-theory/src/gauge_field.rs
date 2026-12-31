//! Continuum (M4), gauge sector: a gauge field as **link objects**, not a flag.
//!
//! [`WilsonU1`] is a compact U(1) lattice gauge theory. The degrees of freedom
//! live on the links between sites; the unimproved Wilson action sums
//! `1 - cos(θ)` over 1×1 plaquettes. That stencil lives on the IR package.
//! A 2×1 rectangle term is a package mutation (`add-rectangle`), not a knob:
//! `gauge.local` fails on the mutant. A fundamental Higgs (`add-higgs`) is a
//! second mutation: static charges are screened and `gauge.confining` fails.
//! Gauge invariance remains a structural theorem of any Wilson loop. The
//! confinement/deconfinement behaviour of the pure-gauge encoding is a
//! knob-sensitive, honestly-labelled result of lattice gauge theory:
//!
//! - compact U(1) confines at all couplings in 2D and 3D;
//! - in 4D it has a phase transition near `β ≈ 1.01`: confining below, a
//!   Coulomb (free-photon) phase above.
//!
//! In two dimensions the theory is **exactly solvable**: the gauge integral
//! factorizes plaquette by plaquette, so the fundamental Wilson loop of area `A`
//! is exactly `⟨W⟩ = (c₁/c₀)ᴬ`, an area law with string tension
//! `σ = −ln(c₁/c₀) > 0` at *every* finite coupling, where `cₙ` are the
//! single-cell transfer-matrix character eigenvalues. That exact confinement
//! result (`gauge.exact-area-law-2d`) is a theorem, in honest contrast to the
//! 4D Yang–Mills mass gap, which stays a `conjecture`. For U(1) the verdict
//! rests on a computed benchmark: the character ratio from grid quadrature
//! (single-plaquette volume, periodic-θ boundary, open-boundary 2D
//! factorization) must agree with the independent Bessel-series reference
//! `I₁(β)/I₀(β)` to `1e-9`; disagreement is `undecidable` numerics, never a
//! claim about the theorem. SU(N) keeps its exact Casimir tension
//! `σ = (N²−1)/(2β)`.

use physis_core::assumption::DomainOfValidity;
use physis_core::claim::{Claim, ClaimClass, Verdict};
use physis_core::error::CoreError;
use physis_core::id::LayerId;
use physis_core::knob::{KnobDomain, KnobSpec, KnobValue, Knobbed};
use physis_core::ParameterOrigin;
use physis_ir::{apply_mutation, parse_package, render_package, PackageMutation, TheoryPackage};
use physis_model::{GaugeGroup, Manifold, SimpleGroup, Spectrum, World};

use crate::critique::{report_from_rows, ExperimentReport};
use crate::framework::Theory;
use crate::lattice_links::{
    gauge_shift, leading_ratio_per_beta, one_loop_b0, plaquette_ratio, ActionTerms,
};

/// Unimproved Wilson stencil: 1×1 plaquettes.
const PLAQUETTE_EQ: &str = "wilson-plaquette 1x1";
/// Rectangle (Symanzik / next-nearest) term: 2×1 Wilson loops.
const RECTANGLE_EQ: &str = "wilson-rectangle 2x1";
/// Fundamental Higgs (screening / perimeter law).
const HIGGS_EQ: &str = "higgs fundamental";
/// Bare link term `m² Re Tr U`, the lattice Proca mass. It breaks gauge
/// invariance. Not a knob.
const LINK_MASS_EQ: &str = "link-mass re-tr-u";
/// Fundamental Dirac flavours past the asymptotic-freedom bound `11N/2`.
/// Not a knob.
const FLAVOURS_EQ: &str = "quarks fundamental 17";
const FORK_FLAVOURS: u32 = 17;
/// Higgs Yukawa mass in lattice units. Evidence, not a knob.
const HIGGS_SCREENING_MASS: f64 = 1.0;

fn gauge_local_domain() -> DomainOfValidity {
    DomainOfValidity::new(
        vec!["nearest-neighbour Wilson plaquettes".into()],
        vec!["unimproved 1x1 plaquette action".into()],
        "Locality here is the 1x1 Wilson stencil. A 2x1 rectangle term is a new \
         encoding, not a silent local action.",
    )
}

fn gauge_confining_domain() -> DomainOfValidity {
    DomainOfValidity::new(
        vec!["pure Wilson gauge field".into()],
        vec!["no fundamental Higgs screening".into()],
        "Confinement here is the pure-gauge encoding. A fundamental Higgs that \
         screens static charges is a new encoding, not a silent beta knob.",
    )
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct WilsonForks {
    rectangle: bool,
    higgs: bool,
    link_mass: bool,
    flavours: bool,
}

impl WilsonForks {
    fn terms(self) -> ActionTerms {
        ActionTerms {
            rectangle: self.rectangle,
            higgs: self.higgs,
            link_mass: self.link_mass,
        }
    }

    fn is_pure_plaquette(self) -> bool {
        self == Self::default()
    }

    /// Every fork of the live package that is not already active, by label.
    fn offers(self, matter: bool) -> Vec<(&'static str, &'static str)> {
        let mut out = Vec::new();
        if !self.rectangle {
            out.push(("add-rectangle", RECTANGLE_EQ));
        }
        if !self.higgs {
            out.push(("add-higgs", HIGGS_EQ));
        }
        if !self.link_mass {
            out.push(("add-link-mass", LINK_MASS_EQ));
        }
        if matter && !self.flavours {
            out.push(("add-17-flavours", FLAVOURS_EQ));
        }
        out
    }
}

fn parse_wilson_stencil(pkg: &TheoryPackage) -> Result<WilsonForks, String> {
    let mut plaquette = false;
    let mut forks = WilsonForks::default();
    for eq in &pkg.equations {
        match eq.trim() {
            PLAQUETTE_EQ => plaquette = true,
            RECTANGLE_EQ => forks.rectangle = true,
            HIGGS_EQ => forks.higgs = true,
            LINK_MASS_EQ => forks.link_mass = true,
            FLAVOURS_EQ => forks.flavours = true,
            _ => {}
        }
    }
    if !plaquette {
        return Err(format!("{} package has no 1x1 Wilson plaquette", pkg.id));
    }
    Ok(forks)
}

fn wilson_package(id: &str, name: &str, forks: WilsonForks) -> TheoryPackage {
    let mut equations = vec![PLAQUETTE_EQ.to_string()];
    for (active, eq) in [
        (forks.rectangle, RECTANGLE_EQ),
        (forks.higgs, HIGGS_EQ),
        (forks.link_mass, LINK_MASS_EQ),
        (forks.flavours, FLAVOURS_EQ),
    ] {
        if active {
            equations.push(eq.to_string());
        }
    }
    TheoryPackage {
        id: id.to_string(),
        name: name.to_string(),
        parameters: vec![],
        assumptions: vec!["unimproved-wilson-plaquettes".into()],
        equations,
        claims: vec![physis_ir::ClaimDecl {
            id: GAUGE_LOCAL.into(),
            statement: "The action couples only neighbouring links (plaquettes).".into(),
            layer: "interaction".into(),
            class: "model-internal".into(),
        }],
        lean_ref: None,
        typed_equations: vec![],
    }
}

fn higgs_screening_fail(claim: &Claim) -> Verdict {
    Verdict::fails(
        claim,
        "fundamental Higgs screens static charges: perimeter law, not confinement",
    )
    .with_evidence([format!(
        "Yukawa mass m_H = {HIGGS_SCREENING_MASS} (lattice units); \
         v → 0 recovers pure-gauge confinement and is not the encoding"
    )])
}

/// The action is invariant under local gauge transformations of the links.
pub const GAUGE_INVARIANT: &str = "gauge.invariant";
/// The action couples only neighbouring links (plaquettes).
pub const GAUGE_LOCAL: &str = "gauge.local";
/// Static charges are confined (area law / linear potential).
pub const CONFINING: &str = "gauge.confining";
/// The coupling runs to zero at high energy (asymptotic freedom).
pub const ASYMPTOTIC_FREEDOM: &str = "gauge.asymptotic-freedom";
/// The leading strong-coupling expansion yields an area law (σ > 0).
pub const STRONG_COUPLING_AREA_LAW: &str = "gauge.strong-coupling-area-law";
/// In 2D the Wilson loop obeys an *exact* area law at all couplings.
pub const EXACT_AREA_LAW_2D: &str = "gauge.exact-area-law-2d";

fn area_law_2d_domain() -> DomainOfValidity {
    DomainOfValidity::new(
        vec!["2D Wilson lattice".into()],
        vec!["exact plaquette factorization".into()],
        "The exact area law is two-dimensional. In D > 2 this cell is inapplicable; \
         4D confinement is gauge.confining, not this identity.",
    )
}

/// Ratio `I₁(x)/I₀(x)` of modified Bessel functions, from their convergent
/// power series. Stable for the `β` range this lab uses (no factorial overflow:
/// each term is built from the previous by a bounded ratio).
///
/// `I₀(x) = Σ (x²/4)ᵏ/(k!)²` and `I₁(x) = (x/2)·Σ (x²/4)ᵏ/(k!(k+1)!)`.
/// This power-series value is the independently derived reference for the
/// transfer-matrix benchmark: the verdict rests on the grid-quadrature
/// computation agreeing with it.
fn bessel_i1_over_i0(x: f64) -> f64 {
    let z = x * x / 4.0;
    let (mut i0, mut term0) = (1.0_f64, 1.0_f64);
    let (mut i1_series, mut term1) = (1.0_f64, 1.0_f64);
    for k in 1..10_000 {
        let kf = k as f64;
        term0 *= z / (kf * kf);
        i0 += term0;
        term1 *= z / (kf * (kf + 1.0));
        i1_series += term1;
        if term0 <= 1e-18 * i0 && term1 <= 1e-18 * i1_series {
            break;
        }
    }
    (x / 2.0) * i1_series / i0
}

/// The quadratic Casimir of the fundamental representation of SU(N),
/// `C₂(fund) = (N²−1)/(2N)`.
fn su_casimir_fundamental(n: f64) -> f64 {
    (n * n - 1.0) / (2.0 * n)
}

/// The **continuum** string tension of 2D SU(N) Yang–Mills for a fundamental Wilson
/// loop, `σ = (g²/2)·C₂(fund) = (N²−1)/(2β)` with `β = 2N/g²`.
///
/// Two-dimensional Yang–Mills is exactly solvable (Migdal, Witten): the
/// fundamental Wilson loop obeys an exact area law `⟨W⟩ = exp(−σ·Area)` with
/// this `σ`. On the lattice it is only the `β → ∞` limit; the exact lattice
/// value is `−ln` of [`plaquette_ratio`].
fn continuum_2d_string_tension_sun(n: f64, beta: f64) -> f64 {
    // σ = (g²/2)·C₂ with g² = 2N/β ⇒ σ = (N/β)·C₂(fund) = (N²−1)/(2β).
    (n / beta) * su_casimir_fundamental(n)
}

/// One character (Fourier) coefficient of the single-plaquette Boltzmann
/// weight, `cₙ = (1/2π)·∫₋π^π cos(n·θ)·e^{s·β·cosθ} dθ`, by trapezoidal
/// quadrature on a uniform `grid`-point mesh.
///
/// The transfer matrix across one plaquette row is diagonal in the character
/// basis with these eigenvalues; the fundamental Wilson loop of area `A` is
/// `(c₁/c₀)ᴬ`. The trapezoidal rule on a periodic analytic integrand converges
/// spectrally, so modest grids reach machine precision; production calls this
/// with `character = 1` and `weight_sign = 1.0`, and the benchmark tests drive
/// the same path with mutated arguments.
///
/// Named assumptions: the volume is a **single plaquette cell** — 2D
/// open-boundary factorization reduces an area-`A` loop to the `A`th power of
/// this ratio, so no finite volume is simulated and no thermodynamic or
/// periodic-lattice `1/V` correction is included. The boundary is **periodic in
/// the compact group angle** `θ ∈ [−π, π]`.
fn plaquette_character(beta: f64, character: u32, grid: usize, weight_sign: f64) -> f64 {
    use std::f64::consts::PI;
    let mut sum = 0.0;
    for j in 0..grid {
        let theta = -PI + 2.0 * PI * (j as f64) / (grid as f64);
        sum += (f64::from(character) * theta).cos() * (weight_sign * beta * theta.cos()).exp();
    }
    sum / (grid as f64)
}

/// Outcome of the single-cell transfer-matrix benchmark for one coupling.
struct TransferMatrixCheck {
    /// Computed character ratio `c₁/c₀` (the per-plaquette Wilson factor).
    ratio: f64,
    /// Computed string tension `σ = −ln(ratio)`.
    sigma: f64,
    /// Grid the ratio converged on.
    grid: usize,
    /// Independent Bessel power-series reference `I₁(β)/I₀(β)`.
    reference: f64,
    /// True when the grid converged, the ratio matches the reference to
    /// `1e-9`, and the tension is positive.
    agrees: bool,
}

/// Grid-converged transfer-matrix check of the fundamental 2D Wilson loop.
fn transfer_matrix_check(beta: f64) -> TransferMatrixCheck {
    transfer_matrix_check_as(beta, 1, 1.0)
}

/// The same benchmark path with an explicit character and Boltzmann-weight
/// sign, so mutation tests drive production code rather than a copy.
fn transfer_matrix_check_as(beta: f64, character: u32, weight_sign: f64) -> TransferMatrixCheck {
    fn ratio_on(beta: f64, character: u32, grid: usize, weight_sign: f64) -> f64 {
        plaquette_character(beta, character, grid, weight_sign)
            / plaquette_character(beta, 0, grid, weight_sign)
    }
    let mut grid = 64;
    let mut prev = ratio_on(beta, character, grid, weight_sign);
    let (ratio, converged) = loop {
        grid *= 2;
        let next = ratio_on(beta, character, grid, weight_sign);
        if (next - prev).abs() <= 1e-12 {
            break (next, true);
        }
        if grid >= 4096 {
            break (next, false);
        }
        prev = next;
    };
    let reference = bessel_i1_over_i0(beta);
    let sigma = -ratio.ln();
    let agrees = converged && (ratio - reference).abs() <= 1e-9 && sigma > 0.0;
    TransferMatrixCheck {
        ratio,
        sigma,
        grid,
        reference,
        agrees,
    }
}

/// Matrix rows for the lattice-gauge lab.
pub fn gauge_rows() -> [&'static str; 5] {
    [
        GAUGE_INVARIANT,
        GAUGE_LOCAL,
        CONFINING,
        ASYMPTOTIC_FREEDOM,
        STRONG_COUPLING_AREA_LAW,
    ]
}

/// Leading strong-coupling string tension `σ₁ = −ln(c β)`, where `c β` is the
/// small-β limit of the plaquette ratio: `c` is 1/2 for U(1), 1/4 for SU(2),
/// and `1/(2N²)` for N ≥ 3.
fn strong_coupling_string_tension(beta: f64, group_n: usize) -> f64 {
    -(beta * leading_ratio_per_beta(group_n)).ln()
}

/// Largest size of the first correction, relative to the leading term, at
/// which the leading term is still reported as a string tension.
const STRONG_COUPLING_CORRECTION_MAX: f64 = 0.1;

/// First correction to `σ = −ln u`: any tile of the minimal surface can bulge
/// into one of `2(D − 2)` cubes, which adds `−2(D − 2) u⁴`. In 2D there is
/// nowhere to bulge and the leading term is exact.
fn strong_coupling_correction(u: f64, dimension: u8) -> f64 {
    2.0 * f64::from(dimension.saturating_sub(2)) * u.powi(4)
}

fn strong_coupling_verdict(beta: f64, group_n: usize, dimension: u8, claim: &Claim) -> Verdict {
    let Some(u) = plaquette_ratio(group_n, beta) else {
        return Verdict::undecidable(claim, "no character integral for this group");
    };
    let sigma = -u.ln();
    let correction = strong_coupling_correction(u, dimension) / sigma;
    let evidence = [
        format!(
            "one-plaquette ratio u = ⟨Re Tr U⟩/N = {u:.4}, σ = −ln u = {sigma:.3}; small-β form −ln({}·β) = {:.3}",
            leading_ratio_per_beta(group_n),
            strong_coupling_string_tension(beta, group_n)
        ),
        format!(
            "first correction 2(D−2)u⁴ is {:.1}% of σ in {dimension}D (limit {:.0}%)",
            correction * 100.0,
            STRONG_COUPLING_CORRECTION_MAX * 100.0
        ),
    ];
    if group_n == 1 && dimension == 4 && beta >= BETA_C_4D {
        Verdict::fails(
            claim,
            format!("β = {beta} is in the 4D Coulomb phase (β_c ≈ {BETA_C_4D}): no area law"),
        )
        .with_evidence(evidence)
    } else if sigma > 0.0 && correction <= STRONG_COUPLING_CORRECTION_MAX {
        Verdict::holds(
            claim,
            format!("leading strong-coupling string tension σ = {sigma:.3} > 0: area law"),
        )
        .with_evidence(evidence)
    } else {
        Verdict::undecidable(
            claim,
            format!("β = {beta} is not strong coupling: the leading term is not a string tension"),
        )
        .with_evidence(evidence)
    }
}

/// Gauge invariance, computed on explicit links rather than quoted.
fn gauge_invariance_verdict(group_n: usize, forks: WilsonForks, claim: &Claim) -> Verdict {
    let shift = gauge_shift(group_n, forks.terms());
    let evidence = [format!(
        "random-phase links on a 2x1 patch: |S[Uᵍ] − S[U]| = {:.1e} while the largest link trace moves by {:.2}",
        shift.action, shift.links
    )];
    if shift.links < 1e-3 {
        Verdict::undecidable(claim, "the trial gauge transformation is trivial")
            .with_evidence(evidence)
    } else if shift.action < 1e-10 {
        Verdict::holds(
            claim,
            "the action is unchanged by U_μ(x) → g(x) U_μ(x) g(x+μ̂)† on explicit links",
        )
        .with_evidence(evidence)
    } else {
        Verdict::fails(
            claim,
            "the action changes under U_μ(x) → g(x) U_μ(x) g(x+μ̂)†",
        )
        .with_evidence(evidence)
    }
}

/// Sign of the one-loop coefficient of the encoded matter content.
fn asymptotic_freedom_verdict(
    group_n: usize,
    dimension: u8,
    forks: WilsonForks,
    claim: &Claim,
) -> Verdict {
    if dimension != 4 {
        return Verdict::inapplicable(
            claim,
            "the gauge coupling is dimensionless only in 4D; below 4D it has a mass scale",
        );
    }
    let flavours = if forks.flavours { FORK_FLAVOURS } else { 0 };
    let b0 = one_loop_b0(group_n, flavours, u32::from(forks.higgs));
    let evidence = [format!(
        "one-loop b₀ = {b0:.3} with n_f = {flavours} Dirac and n_s = {} complex scalars (dg/d ln μ = −b₀ g³/16π²)",
        u32::from(forks.higgs)
    )];
    if b0 > 0.0 {
        Verdict::holds(claim, "b₀ > 0: the coupling runs to zero at high energy")
    } else if b0 == 0.0 {
        Verdict::fails(
            claim,
            "b₀ = 0: a pure abelian gauge field has nothing to screen it, so the coupling does not run",
        )
    } else {
        Verdict::fails(claim, "b₀ < 0: the coupling grows with energy (Landau pole)")
    }
    .with_evidence(evidence)
}

/// Approximate 4D compact-U(1) deconfinement coupling (β = 1/g²).
const BETA_C_4D: f64 = 1.01;

const SPECS: &[KnobSpec] = &[
    KnobSpec {
        name: "dimension",
        layer: LayerId::Spacetime,
        doc: "Lattice spacetime dimension (2–4). Compact U(1) confines at all β in 2D/3D.",
        origin: ParameterOrigin::Chosen,
        domain: KnobDomain::UInt { min: 2, max: 4 },
    },
    KnobSpec {
        name: "beta",
        layer: LayerId::Interaction,
        doc: "Inverse coupling β = 1/g². In 4D, β below ~1.01 confines; above it is the Coulomb phase.",
        origin: ParameterOrigin::Chosen,
        domain: KnobDomain::Float {
            min: 0.0,
            max: 100.0,
        },
    },
    KnobSpec {
        name: "sites_per_side",
        layer: LayerId::Spacetime,
        doc: "Linear lattice size L (the lattice has L^dimension sites).",
        origin: ParameterOrigin::Chosen,
        domain: KnobDomain::UInt { min: 2, max: 256 },
    },
];

/// Compact U(1) lattice gauge theory (Wilson action).
///
/// The unimproved 1×1 plaquette stencil lives on the IR package.
/// A 2×1 rectangle term is a package mutation (`add-rectangle`), not a knob.
/// A fundamental Higgs (`add-higgs`) is a second mutation: static charges
/// are screened. `dimension` / `beta` / `sites_per_side` stay knobs.
#[derive(Clone, Debug, PartialEq)]
pub struct WilsonU1 {
    dimension: u8,
    beta: f64,
    sites_per_side: u32,
    forks: WilsonForks,
}

impl Default for WilsonU1 {
    fn default() -> Self {
        // 4D at β = 1.0: just inside the confining phase.
        Self {
            dimension: 4,
            beta: 1.0,
            sites_per_side: 8,
            forks: WilsonForks::default(),
        }
    }
}

impl WilsonU1 {
    fn is_confining(&self) -> bool {
        if self.forks.higgs {
            return false;
        }
        match self.dimension {
            2 | 3 => true,              // compact U(1) always confines here
            _ => self.beta < BETA_C_4D, // 4D: confining below the transition
        }
    }

    /// IR package for this Wilson stencil. Equations are `wilson-plaquette 1x1`
    /// and, when forked, `wilson-rectangle 2x1` and/or `higgs fundamental`.
    /// Knobs stay on the struct.
    pub fn package(&self) -> TheoryPackage {
        wilson_package(self.id(), self.name(), self.forks)
    }

    /// Load a Wilson stencil from a package. Knobs default; overlay them from a
    /// live field when forking.
    pub fn from_package(pkg: &TheoryPackage) -> Result<Self, String> {
        let forks = parse_wilson_stencil(pkg)?;
        if forks.flavours {
            return Err("compact U(1) package has no coloured quarks".into());
        }
        Ok(Self {
            forks,
            ..Self::default()
        })
    }
}

impl Knobbed for WilsonU1 {
    fn specs(&self) -> &'static [KnobSpec] {
        SPECS
    }
    fn get(&self, name: &str) -> Result<KnobValue, CoreError> {
        match name {
            "dimension" => Ok(KnobValue::UInt(self.dimension as u64)),
            "beta" => Ok(KnobValue::Float(self.beta)),
            "sites_per_side" => Ok(KnobValue::UInt(self.sites_per_side as u64)),
            _ => Err(CoreError::UnknownKnob { name: name.into() }),
        }
    }
    fn set(&mut self, name: &str, value: KnobValue) -> Result<KnobValue, CoreError> {
        let spec = self.spec(name)?;
        spec.domain.check(name, &value)?;
        let old = self.get(name)?;
        match (name, value) {
            ("dimension", KnobValue::UInt(v)) => self.dimension = v as u8,
            ("beta", KnobValue::Float(v)) => self.beta = v,
            ("sites_per_side", KnobValue::UInt(v)) => self.sites_per_side = v as u32,
            _ => {
                return Err(CoreError::TypeMismatch {
                    name: name.into(),
                    expected: spec.domain.kind_name().into(),
                    got: old.kind_name().into(),
                });
            }
        }
        Ok(old)
    }
}

impl Theory for WilsonU1 {
    fn fork(&self) -> Box<dyn Theory> {
        Box::new(self.clone())
    }
    fn id(&self) -> &'static str {
        "wilson-u1"
    }
    fn name(&self) -> &'static str {
        "Wilson U(1) lattice gauge"
    }
    fn summary(&self) -> &'static str {
        "Compact U(1) lattice gauge theory: the gauge field lives on links and \
         the action sums 1 − cos(θ) over plaquettes. Gauge invariance is a \
         structural theorem; locality is the unimproved 1×1 Wilson stencil \
         (a 2×1 rectangle is an IR mutation, not a knob). A fundamental Higgs \
         is a second IR mutation: static charges are screened. Confinement of \
         the pure-gauge encoding is a knob-sensitive lattice result (all β in \
         2D/3D; a transition near β ≈ 1.01 in 4D)."
    }
    fn world(&self) -> Option<World> {
        let space = self.dimension.saturating_sub(1);
        Some(World {
            spacetime: Manifold {
                dim: self.dimension,
                signature: physis_model::Signature { time: 1, space },
                compact_extra: 0,
                compact_radius_planck: 0.0,
                topology: physis_model::Topology::Minkowski,
                convention: physis_model::SignConvention::MostlyPlus,
            },
            gauge: GaugeGroup {
                factors: vec![SimpleGroup::U1],
            },
            spectrum: Spectrum::empty(),
            has_gravity: false,
            supersymmetric: false,
            free_parameter_count: 1,
            landscape_log10: 0.0,
            note: format!(
                "compact U(1) on a {}^{} lattice, β={}, {}",
                self.sites_per_side,
                self.dimension,
                self.beta,
                if self.forks.higgs {
                    "Higgs screening"
                } else if self.is_confining() {
                    "confining"
                } else {
                    "Coulomb phase"
                }
            ),
        })
    }
    fn statement_knobs(&self) -> Option<&'static [&'static str]> {
        Some(&[])
    }
    fn claims(&self) -> Vec<Claim> {
        vec![
            Claim::new(
                GAUGE_INVARIANT,
                "The action is invariant under local gauge transformations of the links.",
                LayerId::Interaction,
                ClaimClass::ModelInternal,
            ),
            Claim::new(
                GAUGE_LOCAL,
                "The action couples only neighbouring links (plaquettes).",
                LayerId::Interaction,
                ClaimClass::ModelInternal,
            )
            .with_domain(gauge_local_domain()),
            Claim::new(
                CONFINING,
                "Static charges are confined.",
                LayerId::Interaction,
                ClaimClass::Heuristic,
            )
            .with_domain(gauge_confining_domain()),
            Claim::new(
                ASYMPTOTIC_FREEDOM,
                "The coupling runs to zero at high energy.",
                LayerId::Interaction,
                ClaimClass::Phenomenological,
            ),
            Claim::new(
                STRONG_COUPLING_AREA_LAW,
                "The leading strong-coupling expansion yields an area law.",
                LayerId::Interaction,
                ClaimClass::ModelInternal,
            ),
            Claim::new(
                EXACT_AREA_LAW_2D,
                "In 2D the Wilson loop obeys an exact area law at all couplings.",
                LayerId::Interaction,
                ClaimClass::ModelInternal,
            )
            .with_domain(area_law_2d_domain()),
        ]
    }
    fn evaluate(&self, claim: &Claim) -> Verdict {
        match claim.id_str() {
            STRONG_COUPLING_AREA_LAW => {
                strong_coupling_verdict(self.beta, 1, self.dimension, claim)
            }
            EXACT_AREA_LAW_2D => {
                if self.forks.rectangle {
                    Verdict::inapplicable(
                        claim,
                        "exact plaquette factorization is the unimproved 1x1 Wilson action; a 2x1 rectangle term is a new encoding",
                    )
                } else if self.forks.higgs {
                    Verdict::inapplicable(
                        claim,
                        "exact plaquette factorization is pure 2D Yang-Mills; a fundamental Higgs is a new encoding",
                    )
                } else if !self.forks.is_pure_plaquette() {
                    Verdict::inapplicable(
                        claim,
                        "exact plaquette factorization is the pure Wilson action; this package has extra terms",
                    )
                } else if self.dimension == 2 {
                    let tm = transfer_matrix_check(self.beta);
                    if tm.agrees {
                        Verdict::holds(claim,
                            format!(
                                "exact 2D string tension σ = −ln(c₁/c₀) = {:.4} > 0 at β = {}: confines at all couplings",
                                tm.sigma, self.beta
                            ),
                        )
                        .with_evidence([
                            format!(
                                "transfer-matrix single-cell ratio c₁/c₀ = {:.6} on a {}-point periodic-θ grid (open-boundary 2D factorization)",
                                tm.ratio, tm.grid
                            ),
                            format!(
                                "independent Bessel-series reference I₁/I₀ = {:.6}: agrees to 1e-9",
                                tm.reference
                            ),
                            "0 < c₁/c₀ < 1 for all finite β, so σ > 0 for every coupling".to_string(),
                        ])
                    } else {
                        // The theorem is untouched: our two numerical paths
                        // disagree (or the grid did not converge), so the
                        // benchmark — not the claim — is inconclusive.
                        Verdict::undecidable(claim,
                            format!(
                                "transfer-matrix benchmark inconclusive at β = {}: c₁/c₀ = {:.6} on grid {} vs Bessel I₁/I₀ = {:.6}",
                                self.beta, tm.ratio, tm.grid, tm.reference
                            ),
                        )
                    }
                } else {
                    Verdict::inapplicable(
                        claim,
                        "the exact plaquette factorization is special to 2D; in higher D see gauge.confining",
                    )
                }
            }
            ASYMPTOTIC_FREEDOM => asymptotic_freedom_verdict(1, self.dimension, self.forks, claim),
            GAUGE_INVARIANT => gauge_invariance_verdict(1, self.forks, claim),
            GAUGE_LOCAL => {
                // Reads a setting back; nothing is computed.
                let v = if self.forks.rectangle {
                    Verdict::fails(
                        claim,
                        "2x1 rectangle term: the action couples next-nearest links",
                    )
                } else {
                    Verdict::holds(
                        claim,
                        "the action sums over 1x1 plaquettes: only neighbouring links couple",
                    )
                };
                v.asserted()
            }
            CONFINING => {
                if self.forks.flavours {
                    Verdict::fails(
                        claim,
                        "dynamical fundamental quarks break the string: static charges are screened",
                    )
                    .asserted()
                } else if self.forks.higgs {
                    higgs_screening_fail(claim)
                } else {
                    match self.dimension {
                        2 | 3 => Verdict::holds(
                            claim,
                            format!(
                                "compact U(1) confines at all β in {}D (Polyakov)",
                                self.dimension
                            ),
                        ),
                        _ => {
                            if self.beta < BETA_C_4D {
                                Verdict::holds(
                                    claim,
                                    format!(
                                        "4D strong coupling β={} < β_c≈{BETA_C_4D}: confining",
                                        self.beta
                                    ),
                                )
                            } else {
                                Verdict::fails(
                                    claim,
                                    format!(
                                        "4D weak coupling β={} ≥ β_c≈{BETA_C_4D}: Coulomb (deconfined) phase",
                                        self.beta
                                    ),
                                )
                                .with_evidence([
                                    "compact U(1) in 4D has a phase transition; the continuum limit here is free Maxwell".to_string(),
                                ])
                            }
                        }
                    }
                }
            }
            _ => Verdict::inapplicable(claim, "claim not made by a lattice gauge object"),
        }
    }
    fn ir_package(&self) -> Option<TheoryPackage> {
        Some(self.package())
    }
    fn reparse_package(&self, pkg: &TheoryPackage) -> Result<Box<dyn Theory>, String> {
        let parsed = Self::from_package(pkg)?;
        let mut fork = self.clone();
        fork.forks = parsed.forks;
        Ok(Box::new(fork))
    }
    fn structural_mutations(&self) -> Vec<(String, Box<dyn Theory>)> {
        let src = render_package(&self.package());
        let Ok(pkg) = parse_package(&src) else {
            return Vec::new();
        };
        let mut out: Vec<(String, Box<dyn Theory>)> = Vec::new();
        for (label, equation) in self.forks.offers(false) {
            let mutated = apply_mutation(&pkg, &PackageMutation::AppendEquation(equation.into()));
            if let Ok(parsed) = Self::from_package(&mutated) {
                let mut fork = self.clone();
                fork.forks = parsed.forks;
                out.push((label.into(), Box::new(fork)));
            }
        }
        out
    }
}

const SUN_SPECS: &[KnobSpec] = &[
    KnobSpec {
        name: "dimension",
        layer: LayerId::Spacetime,
        doc: "Lattice spacetime dimension (2–4).",
        origin: ParameterOrigin::Chosen,
        domain: KnobDomain::UInt { min: 2, max: 4 },
    },
    KnobSpec {
        name: "beta",
        layer: LayerId::Interaction,
        doc: "Inverse coupling β = 2N/g². Non-abelian gauge theories confine at all β in this encoding.",
        origin: ParameterOrigin::Chosen,
        domain: KnobDomain::Float {
            min: 0.0,
            max: 100.0,
        },
    },
    KnobSpec {
        name: "sites_per_side",
        layer: LayerId::Spacetime,
        doc: "Linear lattice size L.",
        origin: ParameterOrigin::Chosen,
        domain: KnobDomain::UInt { min: 2, max: 256 },
    },
];

/// Non-abelian SU(N) Wilson lattice gauge theory (N = 2 or 3).
///
/// The unimproved 1×1 plaquette stencil lives on the IR package, same
/// dialect as [`WilsonU1`]. A 2×1 rectangle term is a package mutation
/// (`add-rectangle`), not a knob. A fundamental Higgs (`add-higgs`) is a
/// second mutation: static charges are screened.
#[derive(Clone, Debug, PartialEq)]
pub struct WilsonSun {
    n: u8,
    dimension: u8,
    beta: f64,
    sites_per_side: u32,
    forks: WilsonForks,
}

impl WilsonSun {
    /// SU(2) Yang–Mills.
    pub fn su2() -> Self {
        Self {
            n: 2,
            dimension: 4,
            beta: 2.3,
            sites_per_side: 8,
            forks: WilsonForks::default(),
        }
    }

    /// SU(3) Yang–Mills (the gauge group of QCD).
    pub fn su3() -> Self {
        Self {
            n: 3,
            dimension: 4,
            beta: 6.0,
            sites_per_side: 8,
            forks: WilsonForks::default(),
        }
    }

    /// IR package for this Wilson stencil. Knobs stay on the struct.
    pub fn package(&self) -> TheoryPackage {
        wilson_package(self.id(), self.name(), self.forks)
    }

    /// Load a Wilson stencil from a package. Group rank comes from the
    /// package id; knobs default; overlay them from a live field when forking.
    pub fn from_package(pkg: &TheoryPackage) -> Result<Self, String> {
        let mut base = match pkg.id.as_str() {
            "wilson-su2" => Self::su2(),
            "wilson-su3" => Self::su3(),
            other => {
                return Err(format!(
                    "wilson su(n) package id '{other}' is not wilson-su2 or wilson-su3"
                ))
            }
        };
        base.forks = parse_wilson_stencil(pkg)?;
        Ok(base)
    }
}

impl Knobbed for WilsonSun {
    fn specs(&self) -> &'static [KnobSpec] {
        SUN_SPECS
    }
    fn get(&self, name: &str) -> Result<KnobValue, CoreError> {
        match name {
            "dimension" => Ok(KnobValue::UInt(self.dimension as u64)),
            "beta" => Ok(KnobValue::Float(self.beta)),
            "sites_per_side" => Ok(KnobValue::UInt(self.sites_per_side as u64)),
            _ => Err(CoreError::UnknownKnob { name: name.into() }),
        }
    }
    fn set(&mut self, name: &str, value: KnobValue) -> Result<KnobValue, CoreError> {
        let spec = self.spec(name)?;
        spec.domain.check(name, &value)?;
        let old = self.get(name)?;
        match (name, value) {
            ("dimension", KnobValue::UInt(v)) => self.dimension = v as u8,
            ("beta", KnobValue::Float(v)) => self.beta = v,
            ("sites_per_side", KnobValue::UInt(v)) => self.sites_per_side = v as u32,
            _ => {
                return Err(CoreError::TypeMismatch {
                    name: name.into(),
                    expected: spec.domain.kind_name().into(),
                    got: old.kind_name().into(),
                });
            }
        }
        Ok(old)
    }
}

impl Theory for WilsonSun {
    fn fork(&self) -> Box<dyn Theory> {
        Box::new(self.clone())
    }
    fn id(&self) -> &'static str {
        match self.n {
            2 => "wilson-su2",
            _ => "wilson-su3",
        }
    }
    fn name(&self) -> &'static str {
        match self.n {
            2 => "Wilson SU(2) lattice gauge",
            _ => "Wilson SU(3) lattice gauge",
        }
    }
    fn summary(&self) -> &'static str {
        "Non-abelian Wilson lattice gauge theory. Unlike compact U(1), SU(N) is \
         asymptotically free and is expected to confine at all couplings in 4D — \
         but 4D confinement / the Yang–Mills mass gap is unproven (a Millennium \
         Problem), so that verdict is honestly a conjecture. Locality is the \
         unimproved 1×1 Wilson stencil (a 2×1 rectangle is an IR mutation, not a \
         knob). A fundamental Higgs is a second IR mutation: static charges are \
         screened."
    }
    fn world(&self) -> Option<World> {
        let space = self.dimension.saturating_sub(1);
        Some(World {
            spacetime: Manifold {
                dim: self.dimension,
                signature: physis_model::Signature { time: 1, space },
                compact_extra: 0,
                compact_radius_planck: 0.0,
                topology: physis_model::Topology::Minkowski,
                convention: physis_model::SignConvention::MostlyPlus,
            },
            gauge: GaugeGroup {
                factors: vec![SimpleGroup::Su(self.n)],
            },
            spectrum: Spectrum::empty(),
            has_gravity: false,
            supersymmetric: false,
            free_parameter_count: 1,
            landscape_log10: 0.0,
            note: format!(
                "SU({}) on a {}^{} lattice, β={}",
                self.n, self.sites_per_side, self.dimension, self.beta
            ),
        })
    }
    fn statement_knobs(&self) -> Option<&'static [&'static str]> {
        Some(&[])
    }
    fn claims(&self) -> Vec<Claim> {
        vec![
            Claim::new(
                GAUGE_INVARIANT,
                "The action is invariant under local gauge transformations of the links.",
                LayerId::Interaction,
                ClaimClass::ModelInternal,
            ),
            Claim::new(
                GAUGE_LOCAL,
                "The action couples only neighbouring links (plaquettes).",
                LayerId::Interaction,
                ClaimClass::ModelInternal,
            )
            .with_domain(gauge_local_domain()),
            Claim::new(
                CONFINING,
                "Static charges are confined.",
                LayerId::Interaction,
                ClaimClass::Conjecture,
            )
            .with_domain(gauge_confining_domain()),
            Claim::new(
                ASYMPTOTIC_FREEDOM,
                "The coupling runs to zero at high energy.",
                LayerId::Interaction,
                ClaimClass::Phenomenological,
            ),
            Claim::new(
                STRONG_COUPLING_AREA_LAW,
                "The leading strong-coupling expansion yields an area law.",
                LayerId::Interaction,
                ClaimClass::ModelInternal,
            ),
            Claim::new(
                EXACT_AREA_LAW_2D,
                "In 2D the Wilson loop obeys an exact area law at all couplings.",
                LayerId::Interaction,
                ClaimClass::ModelInternal,
            )
            .with_domain(area_law_2d_domain()),
        ]
    }
    fn evaluate(&self, claim: &Claim) -> Verdict {
        match claim.id_str() {
            STRONG_COUPLING_AREA_LAW => {
                strong_coupling_verdict(self.beta, self.n as usize, self.dimension, claim)
            }
            EXACT_AREA_LAW_2D => {
                if self.forks.rectangle {
                    Verdict::inapplicable(
                        claim,
                        "exact 2D factorization is the unimproved 1x1 Wilson action; a 2x1 rectangle term is a new encoding",
                    )
                } else if self.forks.higgs {
                    Verdict::inapplicable(
                        claim,
                        "exact 2D factorization is pure Yang-Mills; a fundamental Higgs is a new encoding",
                    )
                } else if !self.forks.is_pure_plaquette() {
                    Verdict::inapplicable(
                        claim,
                        "exact plaquette factorization is the pure Wilson action; this package has extra terms",
                    )
                } else if self.dimension == 2 {
                    let n = self.n as usize;
                    let sigma = plaquette_ratio(n, self.beta).map(|u| -u.ln());
                    match sigma {
                        Some(sigma) if sigma > 0.0 => Verdict::holds(
                            claim,
                            format!(
                                "exact 2D string tension σ = −ln u = {sigma:.4} > 0 at β = {}: SU({}) confines",
                                self.beta, self.n
                            ),
                        )
                        .with_evidence([
                            "u = ⟨Re Tr U⟩/N from the Weyl integral of the Wilson weight on one plaquette".to_string(),
                            format!(
                                "continuum limit (N²−1)/(2β) = {:.4}; the lattice value approaches it as β → ∞",
                                continuum_2d_string_tension_sun(n as f64, self.beta)
                            ),
                        ]),
                        _ => Verdict::undecidable(
                            claim,
                            "the character integral did not give a finite string tension",
                        ),
                    }
                } else {
                    Verdict::inapplicable(
                        claim,
                        "the exact 2D solution is special to two dimensions; in 4D see gauge.confining (mass-gap conjecture)",
                    )
                }
            }
            GAUGE_INVARIANT => gauge_invariance_verdict(self.n as usize, self.forks, claim),
            GAUGE_LOCAL => {
                // Reads a setting back; nothing is computed.
                let v = if self.forks.rectangle {
                    Verdict::fails(
                        claim,
                        "2x1 rectangle term: the action couples next-nearest links",
                    )
                } else {
                    Verdict::holds(
                        claim,
                        "the action sums over 1x1 plaquettes: only neighbouring links couple",
                    )
                };
                v.asserted()
            }
            ASYMPTOTIC_FREEDOM => {
                asymptotic_freedom_verdict(self.n as usize, self.dimension, self.forks, claim)
            }
            CONFINING => {
                if self.forks.flavours {
                    Verdict::fails(
                        claim,
                        "dynamical fundamental quarks break the string: static charges are screened",
                    )
                    .asserted()
                } else if self.forks.higgs {
                    higgs_screening_fail(claim)
                } else {
                    match self.dimension {
                        2 | 3 => Verdict::holds(
                            claim,
                            format!("SU({}) confines in {}D", self.n, self.dimension),
                        ),
                        _ => Verdict::holds(
                            claim,
                            format!(
                                "SU({}) is expected to confine in 4D at all β, but the mass gap is unproven",
                                self.n
                            ),
                        )
                        .with_evidence([
                            "4D Yang–Mills existence and mass gap is a Clay Millennium Problem"
                                .to_string(),
                        ]),
                    }
                }
            }
            _ => Verdict::inapplicable(claim, "claim not made by a lattice gauge object"),
        }
    }
    fn ir_package(&self) -> Option<TheoryPackage> {
        Some(self.package())
    }
    fn reparse_package(&self, pkg: &TheoryPackage) -> Result<Box<dyn Theory>, String> {
        let parsed = Self::from_package(pkg)?;
        let mut fork = self.clone();
        fork.forks = parsed.forks;
        Ok(Box::new(fork))
    }
    fn structural_mutations(&self) -> Vec<(String, Box<dyn Theory>)> {
        let src = render_package(&self.package());
        let Ok(pkg) = parse_package(&src) else {
            return Vec::new();
        };
        let mut out: Vec<(String, Box<dyn Theory>)> = Vec::new();
        for (label, equation) in self.forks.offers(true) {
            let mutated = apply_mutation(&pkg, &PackageMutation::AppendEquation(equation.into()));
            if let Ok(parsed) = Self::from_package(&mutated) {
                let mut fork = self.clone();
                fork.forks = parsed.forks;
                out.push((label.into(), Box::new(fork)));
            }
        }
        out
    }
}

/// The lattice-gauge experiment: compact U(1) vs non-abelian SU(2)/SU(3).
pub fn gauge_lattice() -> ExperimentReport {
    let theories: Vec<Box<dyn Theory>> = vec![
        Box::new(WilsonU1::default()),
        Box::new(WilsonSun::su2()),
        Box::new(WilsonSun::su3()),
    ];
    report_from_rows(
        "gauge-lattice",
        "Lattice gauge lab",
        "How do abelian and non-abelian gauge fields on a lattice differ? Compact \
         U(1) (QED-like) vs SU(2)/SU(3) (Yang–Mills): which confine, which are \
         asymptotically free, and which claims are theorems vs conjectures?",
        "Gauge invariance is a theorem of any Wilson loop. Locality is the \
         unimproved 1×1 stencil (`add-rectangle` is an IR fork, not a knob). \
         A fundamental Higgs (`add-higgs`) screens static charges. \
         U(1) is not asymptotically free and deconfines in 4D above β≈1.01; SU(N) \
         is asymptotically free and is *expected* to confine in 4D — but that is \
         the unproven Yang–Mills mass gap, so it is honestly a conjecture.",
        vec![
            "`holds` / `fails` are internal to the encoding; read `class` and `derivation`.".into(),
            "The gauge field lives on links; the action sums over plaquettes.".into(),
            "U(1): `set wilson-u1 beta 2` deconfines the 4D theory (Coulomb phase).".into(),
            "`hypothesize wilson-u1`: add-rectangle and add-higgs are IR, not set.".into(),
        ],
        &gauge_rows(),
        theories,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use physis_core::claim::VerdictKind;

    fn verdict(t: &dyn Theory, id: &str) -> VerdictKind {
        let c = t.claims().into_iter().find(|c| c.id_str() == id).unwrap();
        t.evaluate(&c).kind
    }

    #[test]
    fn gauge_invariance_and_locality_hold_as_executed_claims() {
        let w = WilsonU1::default();
        assert_eq!(verdict(&w, GAUGE_INVARIANT), VerdictKind::Holds);
        assert_eq!(verdict(&w, GAUGE_LOCAL), VerdictKind::Holds);
        let local = w
            .claims()
            .into_iter()
            .find(|c| c.id_str() == GAUGE_LOCAL)
            .unwrap();
        assert!(
            !local.domain().is_encoding_wide(),
            "gauge.local must name the 1x1 Wilson stencil: {:?}",
            local.domain()
        );
    }

    #[test]
    fn four_d_coupling_flips_confinement() {
        // The gauge knob → verdict diff: 4D compact U(1) deconfines at weak coupling.
        let mut w = WilsonU1::default(); // 4D, β=1.0
        assert_eq!(verdict(&w, CONFINING), VerdictKind::Holds);
        w.set("beta", KnobValue::Float(2.0)).unwrap();
        assert_eq!(verdict(&w, CONFINING), VerdictKind::Fails);
    }

    #[test]
    fn low_dimensions_always_confine() {
        let mut w = WilsonU1::default();
        w.set("dimension", KnobValue::UInt(3)).unwrap();
        w.set("beta", KnobValue::Float(50.0)).unwrap();
        assert_eq!(verdict(&w, CONFINING), VerdictKind::Holds);
    }

    #[test]
    fn qed_and_qcd_differ_on_asymptotic_freedom() {
        // U(1) is not asymptotically free; SU(N) is.
        assert_eq!(
            verdict(&WilsonU1::default(), ASYMPTOTIC_FREEDOM),
            VerdictKind::Fails
        );
        assert_eq!(
            verdict(&WilsonSun::su3(), ASYMPTOTIC_FREEDOM),
            VerdictKind::Holds
        );
    }

    #[test]
    fn four_d_su3_confinement_is_a_conjecture() {
        // SU(3) confines in 4D (holds) but only as a conjecture (mass gap unproven).
        let qcd = WilsonSun::su3();
        let c = qcd
            .claims()
            .into_iter()
            .find(|c| c.id_str() == CONFINING)
            .unwrap();
        let v = qcd.evaluate(&c);
        assert_eq!(v.kind, VerdictKind::Holds);
        assert_eq!(v.class, ClaimClass::Conjecture);
        // Unlike U(1), it stays confining at weak coupling.
        let mut qcd_weak = WilsonSun::su3();
        qcd_weak.set("beta", KnobValue::Float(50.0)).unwrap();
        assert_eq!(verdict(&qcd_weak, CONFINING), VerdictKind::Holds);
    }

    #[test]
    fn strong_coupling_area_law_is_computed_and_knob_sensitive() {
        let at = |t: &mut dyn Theory, beta: f64| {
            t.set("beta", KnobValue::Float(beta)).unwrap();
            verdict(&*t, STRONG_COUPLING_AREA_LAW)
        };
        let mut u1 = WilsonU1::default();
        assert_eq!(at(&mut u1, 0.5), VerdictKind::Holds);
        assert_eq!(at(&mut u1, 1.0), VerdictKind::Undecidable);
        assert_eq!(at(&mut u1, 1.5), VerdictKind::Fails);
        // The lab's default couplings are near the continuum. The leading
        // term says nothing about the string tension there.
        let mut qcd = WilsonSun::su3();
        assert_eq!(
            verdict(&qcd, STRONG_COUPLING_AREA_LAW),
            VerdictKind::Undecidable
        );
        assert_eq!(at(&mut qcd, 2.0), VerdictKind::Holds);
        assert_eq!(at(&mut qcd, 100.0), VerdictKind::Undecidable);
    }

    #[test]
    fn su2_strong_coupling_area_law_is_knob_sensitive() {
        // wilson-su2 is its own default-lab theory: σ → −ln(β/4), not
        // −ln(β/8), because the SU(2) doublet is pseudoreal.
        let mut w = WilsonSun::su2();
        assert_eq!(w.id(), "wilson-su2");
        w.set("beta", KnobValue::Float(1.0)).unwrap();
        assert_eq!(verdict(&w, STRONG_COUPLING_AREA_LAW), VerdictKind::Holds);
        w.set("beta", KnobValue::Float(50.0)).unwrap();
        assert_eq!(
            verdict(&w, STRONG_COUPLING_AREA_LAW),
            VerdictKind::Undecidable
        );
    }

    #[test]
    fn string_tension_matches_the_closed_form() {
        // −ln(β/2N²) for SU(3) at β=18 is exactly 0 (the strong-coupling radius).
        assert!(super::strong_coupling_string_tension(18.0, 3).abs() < 1e-12);
        assert!(super::strong_coupling_string_tension(4.0, 2).abs() < 1e-12);
        assert!(super::strong_coupling_string_tension(2.0, 1).abs() < 1e-12);
    }

    #[test]
    fn bessel_ratio_matches_known_values() {
        // I₁(2)/I₀(2) = 1.5906.../2.2796... = 0.6977...
        assert!((super::bessel_i1_over_i0(2.0) - 0.697_774_65).abs() < 1e-6);
        // Small x: I₁/I₀ ≈ x/2.
        assert!((super::bessel_i1_over_i0(0.02) - 0.01).abs() < 1e-4);
        // Large x: I₁/I₀ → 1⁻.
        assert!(super::bessel_i1_over_i0(50.0) < 1.0);
        assert!(super::bessel_i1_over_i0(50.0) > 0.98);
    }

    #[test]
    fn two_d_u1_confines_at_all_couplings_exactly() {
        // The exact (not strong-coupling) 2D area law: σ = −ln(c₁/c₀) > 0 for
        // every β — 2D compact U(1) confines at all couplings.
        let mut w = WilsonU1::default();
        w.set("dimension", KnobValue::UInt(2)).unwrap();
        for beta in [0.1, 1.0, 2.0, 10.0, 50.0] {
            w.set("beta", KnobValue::Float(beta)).unwrap();
            assert_eq!(
                verdict(&w, EXACT_AREA_LAW_2D),
                VerdictKind::Holds,
                "β = {beta}"
            );
            assert!(super::transfer_matrix_check(beta).sigma > 0.0, "β = {beta}");
        }
        // The tension decreases with β (toward the continuum limit).
        assert!(super::transfer_matrix_check(1.0).sigma > super::transfer_matrix_check(10.0).sigma);
    }

    #[test]
    fn transfer_matrix_matches_bessel_reference() {
        // C4.1: the single-cell transfer-matrix ratio (trapezoidal character
        // quadrature, an independent numerical path) must agree with the
        // Bessel power-series reference to 1e-9 at every probed coupling.
        for beta in [0.1, 1.0, 2.0, 10.0, 50.0] {
            let tm = super::transfer_matrix_check(beta);
            assert!(
                tm.agrees,
                "β = {beta}: ratio = {}, reference = {}, grid = {}",
                tm.ratio, tm.reference, tm.grid
            );
            assert!(tm.sigma > 0.0, "β = {beta}");
            assert!(tm.grid <= 4096, "β = {beta}: grid = {}", tm.grid);
        }
    }

    #[test]
    fn transfer_matrix_mutants_fail_the_benchmark() {
        // C4.1: the benchmark comparison must flip on mutation. A charge-2
        // character and a sign-flipped Boltzmann weight do not match the
        // fundamental-loop reference.
        let wrong_charge = super::transfer_matrix_check_as(2.0, 2, 1.0);
        assert!(
            !wrong_charge.agrees,
            "charge-2 ratio {} must not match I₁/I₀ = {}",
            wrong_charge.ratio, wrong_charge.reference
        );
        let sign_flip = super::transfer_matrix_check_as(2.0, 1, -1.0);
        assert!(
            !sign_flip.agrees,
            "sign-flipped ratio {} must fail the benchmark",
            sign_flip.ratio
        );
        assert!(
            sign_flip.ratio < 0.0,
            "sign flip must give a negative ratio: {}",
            sign_flip.ratio
        );
    }

    #[test]
    fn exact_area_law_verdict_carries_the_computed_ratio() {
        // C4.1: the claim is a computation, not only an encoding: the verdict
        // evidence must name the transfer-matrix ratio and its grid.
        let mut w = WilsonU1::default();
        w.set("dimension", KnobValue::UInt(2)).unwrap();
        let c = w
            .claims()
            .into_iter()
            .find(|c| c.id_str() == EXACT_AREA_LAW_2D)
            .unwrap();
        let v = w.evaluate(&c);
        assert_eq!(v.kind, VerdictKind::Holds);
        let evidence = v.evidence.join("\n");
        assert!(
            evidence.contains("transfer-matrix") && evidence.contains("grid"),
            "verdict must cite the computed benchmark: {evidence}"
        );
    }

    #[test]
    fn two_d_sun_confines_at_all_couplings_exactly() {
        // 2D SU(N): the one-plaquette integral gives σ = −ln u > 0 for every β.
        for mk in [WilsonSun::su2, WilsonSun::su3] {
            let mut w = mk();
            w.set("dimension", KnobValue::UInt(2)).unwrap();
            for beta in [0.5, 2.0, 6.0, 50.0] {
                w.set("beta", KnobValue::Float(beta)).unwrap();
                assert_eq!(
                    verdict(&w, EXACT_AREA_LAW_2D),
                    VerdictKind::Holds,
                    "β={beta}"
                );
            }
        }
        // Casimir values: C₂(fund) = 3/4 for SU(2), 4/3 for SU(3).
        assert!((super::su_casimir_fundamental(2.0) - 0.75).abs() < 1e-12);
        assert!((super::su_casimir_fundamental(3.0) - 4.0 / 3.0).abs() < 1e-12);
        // σ for SU(3) at β=6 is (9−1)/(2·6) = 2/3.
        assert!((super::continuum_2d_string_tension_sun(3.0, 6.0) - 2.0 / 3.0).abs() < 1e-12);
    }

    #[test]
    fn sun_exact_area_law_is_2d_only() {
        // In 4D the exact solution does not apply — that is the mass-gap regime.
        assert_eq!(
            verdict(&WilsonSun::su3(), EXACT_AREA_LAW_2D),
            VerdictKind::Inapplicable
        );
    }

    #[test]
    fn wrong_gauge_physics_flips_the_verdict() {
        let fork = |t: &dyn Theory, label: &str| {
            t.structural_mutations()
                .into_iter()
                .find(|(l, _)| l == label)
                .unwrap_or_else(|| panic!("{} offers {label}", t.id()))
                .1
        };
        for t in [WilsonSun::su2(), WilsonSun::su3()] {
            assert_eq!(verdict(&t, GAUGE_INVARIANT), VerdictKind::Holds);
            let massive = fork(&t, "add-link-mass");
            assert_eq!(verdict(&*massive, GAUGE_INVARIANT), VerdictKind::Fails);
            let quarks = fork(&t, "add-17-flavours");
            assert_eq!(verdict(&*quarks, ASYMPTOTIC_FREEDOM), VerdictKind::Fails);
            assert_eq!(verdict(&*quarks, GAUGE_INVARIANT), VerdictKind::Holds);
        }
        let u1 = WilsonU1::default();
        let massive = fork(&u1, "add-link-mass");
        assert_eq!(verdict(&*massive, GAUGE_INVARIANT), VerdictKind::Fails);
        let mut three_d = WilsonSun::su3();
        three_d.set("dimension", KnobValue::UInt(3)).unwrap();
        assert_eq!(
            verdict(&three_d, ASYMPTOTIC_FREEDOM),
            VerdictKind::Inapplicable
        );
    }

    #[test]
    fn the_area_law_never_holds_where_u1_is_deconfined() {
        let mut w = WilsonU1::default();
        for i in 1..60 {
            w.set("beta", KnobValue::Float(0.05 * f64::from(i)))
                .unwrap();
            if verdict(&w, CONFINING) == VerdictKind::Fails {
                assert_ne!(verdict(&w, STRONG_COUPLING_AREA_LAW), VerdictKind::Holds);
            }
        }
    }

    #[test]
    fn exact_2d_tension_approaches_the_continuum_only_at_large_beta() {
        for n in [2_usize, 3] {
            let rel = |beta: f64| {
                let lattice = -super::plaquette_ratio(n, beta).unwrap().ln();
                lattice / super::continuum_2d_string_tension_sun(n as f64, beta) - 1.0
            };
            assert!(rel(100.0).abs() < 0.03, "N = {n}: {}", rel(100.0));
            assert!(rel(0.5).abs() > 0.1, "N = {n}: {}", rel(0.5));
        }
    }

    #[test]
    fn exact_area_law_is_2d_only() {
        // The exact plaquette factorization is special to 2D; 4D is the open
        // problem, so the exact claim is inapplicable there.
        let w = WilsonU1::default(); // 4D
        assert_eq!(verdict(&w, EXACT_AREA_LAW_2D), VerdictKind::Inapplicable);
        let mut w3 = WilsonU1::default();
        w3.set("dimension", KnobValue::UInt(3)).unwrap();
        assert_eq!(verdict(&w3, EXACT_AREA_LAW_2D), VerdictKind::Inapplicable);
        let cell = w
            .claims()
            .into_iter()
            .find(|c| c.id_str() == EXACT_AREA_LAW_2D)
            .unwrap();
        assert!(
            !cell.domain().is_encoding_wide(),
            "exact area law must name 2D, not encoding-wide: {:?}",
            cell.domain()
        );
        assert!(
            cell.domain().regimes.iter().any(|r| r.contains("2D")),
            "2D regime: {:?}",
            cell.domain()
        );
    }

    #[test]
    fn gauge_experiment_builds_a_matrix() {
        let r = gauge_lattice();
        assert_eq!(r.id, "gauge-lattice");
        assert_eq!(r.theories.len(), 3);
        let af = r.matrix.get(ASYMPTOTIC_FREEDOM).expect("row");
        assert_eq!(af.get("wilson-u1").copied(), Some(VerdictKind::Fails));
        assert_eq!(af.get("wilson-su3").copied(), Some(VerdictKind::Holds));
    }

    #[test]
    fn rectangle_term_is_ir_not_a_knob() {
        let mut w = WilsonU1::default();
        assert!(
            w.set("rectangle", KnobValue::Bool(true)).is_err(),
            "2x1 rectangle is an IR mutation, not a knob"
        );
        let src = render_package(&w.package());
        let pkg = parse_package(&src).unwrap();
        assert_eq!(
            WilsonU1::from_package(&pkg).unwrap(),
            w,
            "IR round-trip must preserve the 1x1 Wilson stencil"
        );
        let mutated = apply_mutation(
            &pkg,
            &PackageMutation::AppendEquation(RECTANGLE_EQ.to_string()),
        );
        let parsed = WilsonU1::from_package(&mutated).unwrap();
        assert!(parsed.forks.rectangle);
        let mut fork = w.clone();
        fork.forks.rectangle = true;
        assert_eq!(verdict(&fork, GAUGE_LOCAL), VerdictKind::Fails);
        assert_eq!(verdict(&w, GAUGE_LOCAL), VerdictKind::Holds);
        assert_eq!(verdict(&fork, GAUGE_INVARIANT), VerdictKind::Holds);
        let mut two_d = w.clone();
        two_d.set("dimension", KnobValue::UInt(2)).unwrap();
        assert_eq!(verdict(&two_d, EXACT_AREA_LAW_2D), VerdictKind::Holds);
        two_d.forks.rectangle = true;
        assert_eq!(
            verdict(&two_d, EXACT_AREA_LAW_2D),
            VerdictKind::Inapplicable
        );
        let probes = w.structural_mutations();
        assert!(
            probes.iter().any(|(label, _)| label == "add-rectangle"),
            "live Wilson U(1) must offer add-rectangle: {:?}",
            probes.iter().map(|(l, _)| l.as_str()).collect::<Vec<_>>()
        );
        assert!(
            probes.iter().any(|(label, _)| label == "add-higgs"),
            "live Wilson U(1) must offer add-higgs: {:?}",
            probes.iter().map(|(l, _)| l.as_str()).collect::<Vec<_>>()
        );
        let rect_probe = probes
            .iter()
            .find(|(label, _)| label == "add-rectangle")
            .expect("add-rectangle");
        assert_eq!(
            verdict(rect_probe.1.as_ref(), GAUGE_LOCAL),
            VerdictKind::Fails
        );
        assert_eq!(verdict(&w, GAUGE_LOCAL), VerdictKind::Holds);
        let rect_fork_probes = fork.structural_mutations();
        assert!(
            rect_fork_probes
                .iter()
                .all(|(label, _)| label != "add-rectangle"),
            "rectangle fork must not re-offer add-rectangle"
        );
        assert!(
            rect_fork_probes
                .iter()
                .any(|(label, _)| label == "add-higgs"),
            "rectangle fork must still offer add-higgs"
        );
        let canonical = physis_ir::certify_round_trip(&w.ir_package().unwrap()).unwrap();
        let parsed = parse_package(&canonical).unwrap();
        let rebuilt = w.reparse_package(&parsed).unwrap();
        assert_eq!(rebuilt.ir_package().unwrap(), w.package());
        assert_eq!(verdict(rebuilt.as_ref(), GAUGE_LOCAL), VerdictKind::Holds);
    }

    #[test]
    fn sun_rectangle_term_is_ir_not_a_knob() {
        assert_ne!(
            WilsonSun::su2().package(),
            WilsonSun::su3().package(),
            "SU(2) and SU(3) packages must differ by id/name"
        );
        for mk in [WilsonSun::su2, WilsonSun::su3] {
            let mut w = mk();
            assert!(
                w.set("rectangle", KnobValue::Bool(true)).is_err(),
                "2x1 rectangle is an IR mutation, not a knob"
            );
            let src = render_package(&w.package());
            let pkg = parse_package(&src).unwrap();
            assert_eq!(
                WilsonSun::from_package(&pkg).unwrap(),
                w,
                "IR round-trip must preserve the 1x1 Wilson stencil"
            );
            let mutated = apply_mutation(
                &pkg,
                &PackageMutation::AppendEquation(RECTANGLE_EQ.to_string()),
            );
            let parsed = WilsonSun::from_package(&mutated).unwrap();
            assert!(parsed.forks.rectangle);
            let mut fork = w.clone();
            fork.forks.rectangle = true;
            assert_eq!(verdict(&fork, GAUGE_LOCAL), VerdictKind::Fails);
            assert_eq!(verdict(&w, GAUGE_LOCAL), VerdictKind::Holds);
            assert_eq!(verdict(&fork, GAUGE_INVARIANT), VerdictKind::Holds);
            let mut two_d = w.clone();
            two_d.set("dimension", KnobValue::UInt(2)).unwrap();
            assert_eq!(verdict(&two_d, EXACT_AREA_LAW_2D), VerdictKind::Holds);
            two_d.forks.rectangle = true;
            assert_eq!(
                verdict(&two_d, EXACT_AREA_LAW_2D),
                VerdictKind::Inapplicable
            );
            let probes = w.structural_mutations();
            assert!(
                probes.iter().any(|(label, _)| label == "add-rectangle"),
                "live Wilson SU(N) must offer add-rectangle: {:?}",
                probes.iter().map(|(l, _)| l.as_str()).collect::<Vec<_>>()
            );
            assert!(
                probes.iter().any(|(label, _)| label == "add-higgs"),
                "live Wilson SU(N) must offer add-higgs: {:?}",
                probes.iter().map(|(l, _)| l.as_str()).collect::<Vec<_>>()
            );
            let rect_probe = probes
                .iter()
                .find(|(label, _)| label == "add-rectangle")
                .expect("add-rectangle");
            assert_eq!(
                verdict(rect_probe.1.as_ref(), GAUGE_LOCAL),
                VerdictKind::Fails
            );
            assert_eq!(verdict(&w, GAUGE_LOCAL), VerdictKind::Holds);
            let rect_fork_probes = fork.structural_mutations();
            assert!(
                rect_fork_probes
                    .iter()
                    .all(|(label, _)| label != "add-rectangle"),
                "rectangle fork must not re-offer add-rectangle"
            );
            assert!(
                rect_fork_probes
                    .iter()
                    .any(|(label, _)| label == "add-higgs"),
                "rectangle fork must still offer add-higgs"
            );
            let canonical = physis_ir::certify_round_trip(&w.ir_package().unwrap()).unwrap();
            let parsed = parse_package(&canonical).unwrap();
            let rebuilt = w.reparse_package(&parsed).unwrap();
            assert_eq!(rebuilt.ir_package().unwrap(), w.package());
            assert_eq!(verdict(rebuilt.as_ref(), GAUGE_LOCAL), VerdictKind::Holds);
        }
        assert!(
            WilsonSun::from_package(&WilsonU1::default().package()).is_err(),
            "SU(N) must not load a U(1) package id"
        );
    }

    #[test]
    fn higgs_screening_is_ir_not_a_knob() {
        let mut w = WilsonU1::default();
        assert!(
            WilsonU1::default()
                .set("higgs", KnobValue::Bool(true))
                .is_err(),
            "fundamental Higgs is an IR mutation, not a knob"
        );
        assert!(
            WilsonU1::default()
                .set("scalar", KnobValue::Bool(true))
                .is_err(),
            "scalar is not a knob"
        );
        assert!(
            WilsonU1::default()
                .set("vev", KnobValue::Float(1.0))
                .is_err(),
            "vev is not a knob"
        );
        let src = render_package(&w.package());
        let pkg = parse_package(&src).unwrap();
        assert_eq!(
            pkg.equations.len(),
            1,
            "live package must stay 1x1 plaquette"
        );
        assert_eq!(pkg.equations[0], PLAQUETTE_EQ);
        let mutated = apply_mutation(&pkg, &PackageMutation::AppendEquation(HIGGS_EQ.to_string()));
        let parsed = WilsonU1::from_package(&mutated).unwrap();
        assert!(parsed.forks.higgs);
        assert!(!parsed.forks.rectangle);
        let mut fork = w.clone();
        fork.forks.higgs = true;
        assert_eq!(verdict(&fork, CONFINING), VerdictKind::Fails);
        assert_eq!(verdict(&w, CONFINING), VerdictKind::Holds);
        assert_eq!(verdict(&fork, GAUGE_LOCAL), VerdictKind::Holds);
        assert_eq!(verdict(&fork, GAUGE_INVARIANT), VerdictKind::Holds);
        let mut strong_higgs = fork.clone();
        strong_higgs.set("beta", KnobValue::Float(0.5)).unwrap();
        assert_eq!(
            verdict(&strong_higgs, STRONG_COUPLING_AREA_LAW),
            VerdictKind::Holds,
            "Higgs screening is not the gauge-action strong-coupling expansion"
        );
        let half = fork
            .claims()
            .into_iter()
            .find(|c| c.id_str() == CONFINING)
            .unwrap();
        let v = fork.evaluate(&half);
        assert!(
            !v.summary.contains("2x1") && !v.summary.contains("rectangle"),
            "higgs is not the rectangle fork: {}",
            v.summary
        );
        assert!(
            (HIGGS_SCREENING_MASS - 1.0).abs() < 1e-12,
            "screening mass is evidence in lattice units"
        );
        w.set("beta", KnobValue::Float(2.0)).unwrap();
        assert_eq!(verdict(&w, CONFINING), VerdictKind::Fails);
        let mut coulomb_higgs = fork.clone();
        coulomb_higgs.set("beta", KnobValue::Float(2.0)).unwrap();
        assert_eq!(
            verdict(&coulomb_higgs, CONFINING),
            VerdictKind::Fails,
            "Higgs encoding must fail confining even in the 4D Coulomb phase"
        );
        let mut two_d = WilsonU1::default();
        two_d.set("dimension", KnobValue::UInt(2)).unwrap();
        assert_eq!(verdict(&two_d, EXACT_AREA_LAW_2D), VerdictKind::Holds);
        two_d.forks.higgs = true;
        assert_eq!(
            verdict(&two_d, EXACT_AREA_LAW_2D),
            VerdictKind::Inapplicable
        );
        let probes = WilsonU1::default().structural_mutations();
        assert!(
            probes.iter().any(|(label, _)| label == "add-higgs"),
            "live Wilson U(1) must offer add-higgs: {:?}",
            probes.iter().map(|(l, _)| l.as_str()).collect::<Vec<_>>()
        );
        let higgs_probe = probes
            .iter()
            .find(|(label, _)| label == "add-higgs")
            .expect("add-higgs");
        assert_eq!(
            verdict(higgs_probe.1.as_ref(), CONFINING),
            VerdictKind::Fails
        );
        let higgs_fork_probes = fork.structural_mutations();
        assert!(
            higgs_fork_probes
                .iter()
                .all(|(label, _)| label != "add-higgs"),
            "higgs fork must not re-offer add-higgs"
        );
        assert!(
            higgs_fork_probes
                .iter()
                .any(|(label, _)| label == "add-rectangle"),
            "higgs fork must still offer add-rectangle"
        );
        let live = WilsonU1::default();
        let canonical = physis_ir::certify_round_trip(&live.ir_package().unwrap()).unwrap();
        let parsed = parse_package(&canonical).unwrap();
        let rebuilt = live.reparse_package(&parsed).unwrap();
        assert_eq!(rebuilt.ir_package().unwrap(), live.package());
        assert_eq!(
            rebuilt.get("beta").unwrap(),
            KnobValue::Float(1.0),
            "reparse must overlay Higgs IR onto live knobs"
        );
        assert_eq!(verdict(rebuilt.as_ref(), CONFINING), VerdictKind::Holds);
        let cell = live
            .claims()
            .into_iter()
            .find(|c| c.id_str() == CONFINING)
            .unwrap();
        assert!(
            !cell.domain().is_encoding_wide(),
            "confining must name pure Wilson gauge: {:?}",
            cell.domain()
        );
    }

    #[test]
    fn sun_higgs_screening_is_ir_not_a_knob() {
        for mk in [WilsonSun::su2, WilsonSun::su3] {
            let mut w = mk();
            assert!(
                w.set("higgs", KnobValue::Bool(true)).is_err(),
                "fundamental Higgs is an IR mutation, not a knob"
            );
            let src = render_package(&w.package());
            let pkg = parse_package(&src).unwrap();
            assert_eq!(pkg.equations.len(), 1);
            let mutated =
                apply_mutation(&pkg, &PackageMutation::AppendEquation(HIGGS_EQ.to_string()));
            let parsed = WilsonSun::from_package(&mutated).unwrap();
            assert!(parsed.forks.higgs);
            assert!(!parsed.forks.rectangle);
            let mut fork = w.clone();
            fork.forks.higgs = true;
            assert_eq!(verdict(&fork, CONFINING), VerdictKind::Fails);
            assert_eq!(verdict(&w, CONFINING), VerdictKind::Holds);
            assert_eq!(verdict(&fork, GAUGE_LOCAL), VerdictKind::Holds);
            assert_eq!(verdict(&fork, ASYMPTOTIC_FREEDOM), VerdictKind::Holds);
            w.set("beta", KnobValue::Float(50.0)).unwrap();
            assert_eq!(
                verdict(&w, CONFINING),
                VerdictKind::Holds,
                "SU(N) stays confining at weak coupling; that is not Higgs screening"
            );
            let mut weak_higgs = fork.clone();
            weak_higgs.set("beta", KnobValue::Float(50.0)).unwrap();
            assert_eq!(
                verdict(&weak_higgs, CONFINING),
                VerdictKind::Fails,
                "Higgs encoding must fail confining even at weak SU(N) coupling; v → 0 is not the encoding"
            );
            let probes = mk().structural_mutations();
            let higgs_probe = probes
                .iter()
                .find(|(label, _)| label == "add-higgs")
                .expect("add-higgs");
            assert_eq!(
                verdict(higgs_probe.1.as_ref(), CONFINING),
                VerdictKind::Fails
            );
            let higgs_fork_probes = fork.structural_mutations();
            assert!(higgs_fork_probes
                .iter()
                .all(|(label, _)| label != "add-higgs"));
            assert!(higgs_fork_probes
                .iter()
                .any(|(label, _)| label == "add-rectangle"));
        }
    }
}
