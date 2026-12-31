//! Grand unification: the Georgi–Glashow SU(5) GUT as a first-class theory.
//!
//! This is the empirical-contact counterpart to the string-critique's
//! "accommodate vs derive" theme, one layer above the Standard Model. Embedding
//! one SM generation into a complete SU(5) multiplet (`5̄ + 10`) *derives* two
//! numbers that the SM merely accommodates:
//!
//! - **charge quantization**: `Q` is a traceless SU(5) generator, so
//!   `Tr Q = 0` over the multiplet (`gut.charge-quantization`). That sum is
//!   `ΣY`, the gravitational anomaly already certified as P3N on the SM;
//!   the GUT cell stays `executed`, not a second certificate, and
//! - **the weak mixing angle**: `sin²θ_W = Tr(T₃²)/Tr(Q²) = 3/8` at the
//!   unification scale (`gut.weinberg-angle`, exact `Ratio` / P3N). Georgi–Quinn–
//!   Weinberg running of that boundary condition down to `M_Z` is a separate
//!   claim (`gut.weinberg-angle-mz`): minimal SU(5) predicts ≈0.21 and **fails**;
//!   the MSSM predicts ≈0.231 and holds as a heuristic. Three interval
//!   cells ask the same one-loop relation against PDG data, each solving
//!   for a different coupling: `gut.weinberg-angle-mz-interval`,
//!   `gut.coupling-unification-interval` (`α_s`) and
//!   `gut.inverse-alpha-em-mz-interval`. Each encloses the PDG input
//!   uncertainty, then widens by the two-loop and threshold envelope of
//!   [`crate::gut_threshold`]. Minimal SU(5) is excluded by all three.
//!   The MSSM is undecidable: its unknown masses move the prediction by
//!   far more than the one-loop miss. Not P3N.
//!   `gut.proton-lifetime-sk` is the empirical proton-lifetime cell: the
//!   dimension-6 `M_GUT^4` scaling compared to Super-Kamiokande
//!   `p → e⁺π⁰` (Takenaka et al., Phys. Rev. D 102, 112011). Minimal
//!   SU(5) is excluded; MSSM dim-6 is compatible. Not P3N, not dim-5.
//!
//! It is also where the lab is honest about *failure*: minimal (non-SUSY)
//! SU(5) does not unify the gauge couplings and predicts proton decay at a rate
//! already excluded by Super-Kamiokande. Those claims `fail`. A `supersymmetric`
//! knob revives unification as a `heuristic`, at the price of unobserved
//! superpartners.
//!
//! Complete `5̄ + 10` lives on the IR package of `su5-gut`. A missing 10
//! (`add-missing-10`) is a package mutation, not a `supersymmetric` knob:
//! the SM fermions no longer fill a complete generation, so
//! `gut.sm-embedding` fails, while `Tr Q = 0` and GUT-scale `3/8` still
//! hold as SU(5) generator identities. That is not MSSM matter.

use physis_core::assumption::DomainOfValidity;
use physis_core::claim::{Claim, ClaimClass, Verdict};
use physis_core::error::CoreError;
use physis_core::id::LayerId;
use physis_core::knob::{KnobDomain, KnobSpec, KnobValue, Knobbed};
use physis_core::{ClaimCommitments, ParameterOrigin};
use physis_data::{
    pdg_2022_alpha_s_mz, pdg_2022_inv_alpha_em_mz, pdg_2024_sin2theta,
    super_kamiokande_proton_lifetime, Dataset, EmpiricalReceipt, PDG_2022_ALPHA_S_MZ,
    PDG_2022_INV_ALPHA_EM_MZ, SK_2020_P_E_PI0,
};
use physis_ir::{apply_mutation, parse_package, render_package, PackageMutation, TheoryPackage};
use physis_model::{GaugeGroup, Manifold, Spectrum, World};
use physis_numeric::{Interval, Ratio};

use crate::framework::Theory;
use crate::gut_threshold::{declared_shift, Bound};
use crate::rge::GaugeRunning;
use crate::standard_model::{gut_trace_charge_exact, gut_weinberg_traces_exact, SM_WEYL_FIELDS};
use crate::su5;

/// Relative mismatch the heuristic GQW cell treats as a hit. The empirical
/// enclosure is sourced PDG input σ, not this 3% folklore band.
const GQW_HEURISTIC_BAND: f64 = 0.03;

/// SM fermions fill complete SU(5) multiplets (`5̄ + 10` per generation).
pub const GUT_SM_EMBEDDING: &str = "gut.sm-embedding";
/// Electric charge is quantized because `Q` is a traceless SU(5) generator.
pub const GUT_CHARGE_QUANTIZATION: &str = "gut.charge-quantization";
/// The GUT-scale weak mixing angle is `sin²θ_W = 3/8`.
pub const GUT_WEINBERG_ANGLE: &str = "gut.weinberg-angle";
/// The GQW-evolved `sin²θ_W(M_Z)` matches the measured electroweak value.
pub const GUT_WEINBERG_ANGLE_MZ: &str = "gut.weinberg-angle-mz";
/// One-loop GQW `sin²θ_W(M_Z)` enclosed by sourced PDG input σ, vs PDG.
pub const GUT_WEINBERG_ANGLE_MZ_INTERVAL: &str = "gut.weinberg-angle-mz-interval";
/// The three SM gauge couplings meet at a single unification scale.
pub const GUT_COUPLING_UNIFICATION: &str = "gut.coupling-unification";
/// One-loop `α_3(M_Z)` enclosed by sourced PDG input σ, vs PDG `α_s`.
pub const GUT_COUPLING_UNIFICATION_INTERVAL: &str = "gut.coupling-unification-interval";
/// One-loop `α_em⁻¹(M_Z)` enclosed by sourced PDG input σ, vs PDG `α_em⁻¹`.
pub const GUT_INVERSE_ALPHA_EM_MZ_INTERVAL: &str = "gut.inverse-alpha-em-mz-interval";
/// The predicted proton lifetime is consistent with experiment.
pub const GUT_PROTON_DECAY_VIABLE: &str = "gut.proton-decay-viable";
/// Dimension-6 `τ/B(p → e⁺π⁰)` compared to Super-Kamiokande as a dataset.
pub const GUT_PROTON_LIFETIME_SK: &str = "gut.proton-lifetime-sk";

/// Decade half-width on the dim-6 lifetime scaling. This stands in for
/// missing operator coefficients and hadronic matrix elements; it is
/// not a remainder certificate.
const DIM6_LIFETIME_DECADE: f64 = 10.0;

/// Dimension-6 lifetime in `10³¹ yr`, a decade either way.
fn dim6_envelope(run: &GaugeRunning) -> Interval {
    let tau = run.dim6_proton_lifetime_units();
    Interval::from_f64_approx(tau / DIM6_LIFETIME_DECADE)
        .hull(Interval::from_f64_approx(tau * DIM6_LIFETIME_DECADE))
}

/// What the interval cells assume beyond one loop.
const THRESHOLD_ASSUMPTION: &str =
    "two-loop and threshold envelope: superpartners independently in \
     [M_Z, 10 TeV], heavy SU(5) multiplets within a factor 10 of a common scale, h_t² in [0, 1.2]";

/// Compare a widened prediction with a dataset. The verdict follows the
/// widened interval; the one-loop enclosure and the NLL of its centre are
/// evidence, because a one-loop miss smaller than the envelope decides
/// nothing.
fn threshold_verdict(
    claim: &Claim,
    susy: bool,
    observable: &str,
    [one_loop, widened]: [Interval; 2],
    dataset: &Dataset,
    nll_x: Ratio,
    mut evidence: Vec<String>,
) -> Verdict {
    let first = EmpiricalReceipt::compare_gaussian(one_loop, dataset, Some(nll_x));
    let rec = EmpiricalReceipt::compare_gaussian(widened, dataset, Some(nll_x));
    let (shift, total) = declared_shift(susy);
    let show = |b: Bound| format!("[{:+.4}, {:+.4}]", b.lo, b.hi);
    evidence.push(format!(
        "one loop alone: {one_loop} vs {} hull {}; excluded={} compatible={} inconclusive={}",
        dataset.id, dataset.statistical, first.excluded, first.compatible, first.inconclusive
    ));
    evidence.push(format!(
        "shift S of the unification relation = [{:+.4}, {:+.4}]: scheme {}, superpartners {}, heavy SU(5) states {}, two-loop gauge {}, top Yukawa {}",
        total.lo.to_f64(),
        total.hi.to_f64(),
        show(shift.scheme),
        show(shift.light),
        show(shift.heavy),
        show(shift.gauge2),
        show(shift.top),
    ));
    evidence.push(format!(
        "{THRESHOLD_ASSUMPTION}; interval-subset after widening: excluded={} compatible={} inconclusive={}",
        rec.excluded, rec.compatible, rec.inconclusive
    ));
    if let Some(nll) = first.nll {
        evidence.push(format!(
            "gaussian NLL of the one-loop centre rounded to {nll_x} vs {} = {nll} (one-dimensional approximation, one loop only, not P3N)",
            dataset.id
        ));
    }
    let (lo, hi) = (widened.lo.to_f64(), widened.hi.to_f64());
    let v = if !one_loop.contains(Interval::point(nll_x)) {
        // The centre and the interval are coded separately.
        Verdict::undecidable(
            claim,
            format!("the exact centre {nll_x} is outside its own enclosure {one_loop}; the two evaluations disagree"),
        )
    } else if rec.excluded {
        Verdict::fails(
            claim,
            format!("every spectrum in the declared box misses: {observable} in [{lo:.5}, {hi:.5}] is disjoint from the PDG hull"),
        )
    } else if rec.compatible {
        Verdict::holds(
            claim,
            format!("every spectrum in the declared box agrees: {observable} in [{lo:.5}, {hi:.5}] is contained in the PDG hull"),
        )
    } else {
        Verdict::undecidable(
            claim,
            format!("unknown masses move {observable} over [{lo:.5}, {hi:.5}], which overlaps the PDG hull but is not contained in it"),
        )
    };
    let v = v
        .with_empirical(rec.status())
        .with_evidence(evidence)
        .with_interval_enclosure(widened.lo.to_string(), widened.hi.to_string());
    match first.nll {
        Some(nll) => v.with_statistical_nll(nll),
        None => v,
    }
}

const SPECS: &[KnobSpec] = &[KnobSpec {
    name: "supersymmetric",
    layer: LayerId::Field,
    doc: "Whether the GUT is supersymmetric (MSSM matter). SUSY revives gauge-coupling unification and raises the proton-decay scale, at the price of unobserved superpartners. A missing 10 is not this knob: add-missing-10 is an IR mutation.",
    origin: ParameterOrigin::Chosen,
    domain: KnobDomain::Bool,
}];

/// Live complete-generation law on the `su5-gut` package.
const EMBEDDING_EQ: &str = "5bar + 10";
/// Incomplete encoding: the 10 is absent, covering of SM fermions fails.
const MISSING_EQ: &str = "missing 10";

fn parse_gut_embedding(pkg: &TheoryPackage) -> Result<bool, String> {
    let mut complete = false;
    let mut missing = false;
    for eq in &pkg.equations {
        match eq.trim() {
            EMBEDDING_EQ => complete = true,
            MISSING_EQ => missing = true,
            _ => {}
        }
    }
    if !complete {
        return Err(format!(
            "{} package has no complete 5bar + 10 generation",
            pkg.id
        ));
    }
    Ok(missing)
}

fn sm_embedding_domain() -> DomainOfValidity {
    DomainOfValidity::new(
        vec!["complete 5bar + 10 generation".into()],
        vec!["SU(5) contains SM; fermions fill 5bar + 10".into()],
        "Embedding here is a complete 5bar + 10. A missing 10 is a new \
         encoding, not a silent supersymmetric knob.",
    )
}

/// The Georgi–Glashow SU(5) grand unified theory.
///
/// Complete `5̄ + 10` lives on the IR package. A missing 10
/// (`add-missing-10`) is a package mutation, not a knob.
/// `supersymmetric` stays a knob.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Su5Gut {
    /// Whether the theory is supersymmetric (SUSY SU(5) / MSSM).
    supersymmetric: bool,
    /// Whether the encoding is missing the 10 (`5bar` only).
    missing_10: bool,
}

impl Knobbed for Su5Gut {
    fn specs(&self) -> &'static [KnobSpec] {
        SPECS
    }
    fn get(&self, name: &str) -> Result<KnobValue, CoreError> {
        match name {
            "supersymmetric" => Ok(KnobValue::Bool(self.supersymmetric)),
            _ => Err(CoreError::UnknownKnob { name: name.into() }),
        }
    }
    fn set(&mut self, name: &str, value: KnobValue) -> Result<KnobValue, CoreError> {
        let spec = self.spec(name)?;
        spec.domain.check(name, &value)?;
        let old = self.get(name)?;
        match (name, value) {
            ("supersymmetric", KnobValue::Bool(v)) => self.supersymmetric = v,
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

impl Su5Gut {
    /// IR package for this embedding. Equations are `5bar + 10` and, when
    /// forked, `missing 10`. `supersymmetric` stays on the struct.
    pub fn package(&self) -> TheoryPackage {
        let mut equations = vec![EMBEDDING_EQ.to_string()];
        if self.missing_10 {
            equations.push(MISSING_EQ.to_string());
        }
        TheoryPackage {
            id: self.id().to_string(),
            name: self.name().to_string(),
            parameters: vec![],
            assumptions: vec!["complete-5bar-plus-10".into()],
            equations,
            claims: vec![physis_ir::ClaimDecl {
                id: GUT_SM_EMBEDDING.into(),
                statement: "The Standard Model fermions fill complete SU(5) multiplets (5̄ + 10)."
                    .into(),
                layer: "interaction".into(),
                class: "phenomenological".into(),
            }],
            lean_ref: None,
            typed_equations: vec![],
        }
    }

    /// Load an embedding from a package. Knobs default; overlay them from
    /// a live su5-gut object when forking.
    pub fn from_package(pkg: &TheoryPackage) -> Result<Self, String> {
        if pkg.id != "su5-gut" {
            return Err(format!("su5-gut package id '{}' is not su5-gut", pkg.id));
        }
        let missing_10 = parse_gut_embedding(pkg)?;
        Ok(Self {
            missing_10,
            ..Self::default()
        })
    }

    /// Fermion multiplets of this encoding, built from SU(5) weights.
    fn fields(&self) -> Vec<crate::standard_model::WeylField> {
        su5::generation(!self.missing_10)
    }

    fn missing_equation() -> String {
        MISSING_EQ.to_string()
    }
}

impl Theory for Su5Gut {
    fn fork(&self) -> Box<dyn Theory> {
        Box::new(self.clone())
    }
    fn id(&self) -> &'static str {
        "su5-gut"
    }
    fn name(&self) -> &'static str {
        "SU(5) grand unified theory"
    }
    fn summary(&self) -> &'static str {
        "Georgi–Glashow SU(5): one gauge group containing SU(3)×SU(2)×U(1). It \
         derives charge quantization and sin²θ_W = 3/8 at unification. Running \
         that 3/8 down to M_Z with Georgi–Quinn–Weinberg, minimal SU(5) misses \
         the measured 0.231; a supersymmetric knob revives the heuristic match. \
         The PDG interval comparison is a separate empirical cell. A missing 10 \
         is an IR mutation on su5-gut, not that knob."
    }
    fn world(&self) -> Option<World> {
        Some(World {
            spacetime: Manifold::observed_4d(),
            gauge: GaugeGroup::su5(),
            spectrum: Spectrum::standard_model(),
            has_gravity: false,
            supersymmetric: self.supersymmetric,
            // One unified gauge coupling instead of three, plus a GUT scale and
            // symmetry-breaking sector: a heuristic count, fewer than the SM's 19.
            free_parameter_count: if self.supersymmetric { 18 } else { 15 },
            landscape_log10: 0.0,
            note: format!(
                "SU(5) GUT, supersymmetric={} (SM ⊂ SU(5))",
                self.supersymmetric
            ),
        })
    }
    fn statement_knobs(&self) -> Option<&'static [&'static str]> {
        Some(&[])
    }
    fn claims(&self) -> Vec<Claim> {
        vec![
            Claim::new(
                GUT_SM_EMBEDDING,
                "The Standard Model fermions fill complete SU(5) multiplets (5̄ + 10).",
                LayerId::Interaction,
                ClaimClass::Phenomenological,
            )
            .with_domain(sm_embedding_domain()),
            Claim::new(
                GUT_CHARGE_QUANTIZATION,
                "Electric charge is quantized (Q is a traceless SU(5) generator).",
                LayerId::Particle,
                ClaimClass::ModelInternal,
            ),
            Claim::new(
                GUT_WEINBERG_ANGLE,
                "The unification-scale weak mixing angle is sin²θ_W = 3/8.",
                LayerId::Interaction,
                ClaimClass::ModelInternal,
            )
            .with_commitments(ClaimCommitments {
                units: vec!["1".into()],
                boundary: vec!["unification-scale".into()],
                definitions: vec!["sin^2 theta_W = Tr(T3^2)/Tr(Q^2)".into()],
                ..ClaimCommitments::unspecified()
            })
            .with_domain(DomainOfValidity::new(
                vec!["unification-scale".into()],
                vec!["SU(5) embedding; exact Tr(T3^2)/Tr(Q^2)".into()],
                "This is the GUT-scale exact 3/8, not sin²θ_W(M_Z). Using it \
                 at the Z pole is a new claim, not a silent extrapolation.",
            )),
            Claim::new(
                GUT_WEINBERG_ANGLE_MZ,
                "Georgi–Quinn–Weinberg running of 3/8 down to M_Z matches the measured sin²θ_W.",
                LayerId::Effective,
                ClaimClass::Heuristic,
            )
            .with_commitments(ClaimCommitments {
                boundary: vec!["M_Z".into()],
                ..ClaimCommitments::unspecified()
            })
            .with_domain(DomainOfValidity::new(
                vec!["M_Z".into()],
                vec!["one-loop Georgi–Quinn–Weinberg running".into()],
                "Heuristic running of the unification-scale 3/8. Not P3N, not \
                 the exact GUT-scale identity, not a kernel proof.",
            )),
            Claim::new(
                GUT_WEINBERG_ANGLE_MZ_INTERVAL,
                "The GQW prediction of sin²θ_W(M_Z), from the PDG 2022 one-sigma hulls of α_s(M_Z) \
                 and α_em^{-1}(M_Z) and widened by the declared two-loop and threshold envelope, \
                 lies inside the PDG measurement.",
                LayerId::Effective,
                ClaimClass::EmpiricalPrediction,
            )
            .with_commitments(ClaimCommitments {
                units: vec!["1".into()],
                boundary: vec!["M_Z".into()],
                datasets: vec![
                    "pdg-2024-sin2theta".into(),
                    PDG_2022_ALPHA_S_MZ.into(),
                    PDG_2022_INV_ALPHA_EM_MZ.into(),
                ],
                ..ClaimCommitments::unspecified()
            })
            .with_domain(DomainOfValidity::new(
                vec!["M_Z".into()],
                vec![
                    "one-loop GQW with sourced PDG input intervals".into(),
                    THRESHOLD_ASSUMPTION.into(),
                ],
                "Input enclosure is the PDG 2022 one-sigma hulls of α_s(M_Z) \
                 and α_em^{-1}(M_Z). The envelope is a mass and Yukawa box, not a \
                 likelihood and not a bound on three-loop terms. Compatible is \
                 prediction ⊆ data. Overlap without containment is \
                 insufficient-precision, not agreement. Using the GUT-scale \
                 3/8 here is a new claim.",
            )),
            Claim::new(
                GUT_COUPLING_UNIFICATION,
                "The three SM gauge couplings meet at a single scale.",
                LayerId::Interaction,
                ClaimClass::Heuristic,
            ),
            Claim::new(
                GUT_COUPLING_UNIFICATION_INTERVAL,
                "The unification prediction of α_s(M_Z), from the PDG 2024 one-sigma hull of \
                 sin²θ_W(M_Z) and the PDG 2022 hull of α_em^{-1}(M_Z) and widened by the declared \
                 two-loop and threshold envelope, lies inside the PDG α_s measurement.",
                LayerId::Effective,
                ClaimClass::EmpiricalPrediction,
            )
            .with_commitments(ClaimCommitments {
                units: vec!["1".into()],
                boundary: vec!["M_Z".into()],
                datasets: vec![
                    PDG_2022_ALPHA_S_MZ.into(),
                    "pdg-2024-sin2theta".into(),
                    PDG_2022_INV_ALPHA_EM_MZ.into(),
                ],
                ..ClaimCommitments::unspecified()
            })
            .with_domain(DomainOfValidity::new(
                vec!["M_Z".into()],
                vec![
                    "one-loop unification with sourced PDG input intervals".into(),
                    THRESHOLD_ASSUMPTION.into(),
                ],
                "Input enclosure is the PDG 2024 one-sigma hull of sin²θ_W(M_Z) \
                 and the PDG 2022 hull of α_em^{-1}(M_Z). The envelope is a mass and Yukawa box, \
                 not a likelihood and not a bound on three-loop terms. \
                 Compatible is prediction ⊆ PDG α_s. Overlap without containment \
                 is insufficient-precision, not agreement. Using the GUT-scale \
                 3/8 or GQW mixing-angle here is a new claim.",
            )),
            Claim::new(
                GUT_INVERSE_ALPHA_EM_MZ_INTERVAL,
                "The unification prediction of α_em^{-1}(M_Z), from the PDG 2024 one-sigma hull of \
                 sin²θ_W(M_Z) and the PDG 2022 hull of α_s(M_Z) and widened by the declared \
                 two-loop and threshold envelope, lies inside the PDG α_em^{-1} measurement.",
                LayerId::Effective,
                ClaimClass::EmpiricalPrediction,
            )
            .with_commitments(ClaimCommitments {
                units: vec!["1".into()],
                boundary: vec!["M_Z".into()],
                datasets: vec![
                    PDG_2022_INV_ALPHA_EM_MZ.into(),
                    "pdg-2024-sin2theta".into(),
                    PDG_2022_ALPHA_S_MZ.into(),
                ],
                ..ClaimCommitments::unspecified()
            })
            .with_domain(DomainOfValidity::new(
                vec!["M_Z".into()],
                vec![
                    "one-loop unification with sourced PDG input intervals".into(),
                    THRESHOLD_ASSUMPTION.into(),
                ],
                "Input enclosure is the PDG 2024 one-sigma hull of sin²θ_W(M_Z) \
                 and the PDG 2022 hull of α_s(M_Z). The envelope is a mass and Yukawa box, \
                 not a likelihood and not a bound on three-loop terms. \
                 Compatible is prediction ⊆ PDG α_em^{-1}. Overlap without \
                 containment is insufficient-precision, not agreement. Using \
                 the GUT-scale 3/8, GQW mixing-angle, or α_3 prediction here \
                 is a new claim.",
            )),
            Claim::new(
                GUT_PROTON_DECAY_VIABLE,
                "The predicted proton lifetime is consistent with experiment.",
                LayerId::Effective,
                ClaimClass::Heuristic,
            ),
            Claim::new(
                GUT_PROTON_LIFETIME_SK,
                "The dimension-6 partial lifetime τ/B(p→e+π0), from the M_GUT^4 scaling, \
                 lies in the Super-Kamiokande 90% CL allowed region.",
                LayerId::Effective,
                ClaimClass::EmpiricalPrediction,
            )
            .with_commitments(ClaimCommitments {
                units: vec!["10^31 yr".into()],
                boundary: vec!["dimension-6 p→e+π0".into()],
                datasets: vec![SK_2020_P_E_PI0.into()],
                definitions: vec!["τ/10^31 yr = (M_GUT / 10^14 GeV)^4".into()],
                ..ClaimCommitments::unspecified()
            })
            .with_domain(DomainOfValidity::new(
                vec![
                    "p→e+π0".into(),
                    "dimension-6 operator".into(),
                    "Super-K 90% CL lower limit".into(),
                ],
                vec![
                    "order-of-magnitude M_GUT^4 scaling".into(),
                    "decade envelope for missing matrix elements".into(),
                    "Super-K hull hi is an open-end placeholder, not a measurement".into(),
                ],
                "Takenaka et al. Phys. Rev. D 102, 112011 (2020), 450 kton·year. \
                 Compatible is prediction ⊆ Super-K allowed region. Not dimension-5 \
                 SUSY operators, not p→μ+π0, not P3N, not a kernel proof. Using \
                 GUT-scale 3/8 or GQW here is a new claim.",
            )),
        ]
    }
    fn evaluate(&self, claim: &Claim) -> Verdict {
        match claim.id_str() {
            GUT_SM_EMBEDDING => match GaugeGroup::su5().verified_contains_sm() {
                Some(chain) => {
                    let (missing, extra) = su5::unmatched(&self.fields(), SM_WEYL_FIELDS);
                    let evidence = [
                        format!("verified chain: {}", chain.join(" ⊃ ")),
                        format!(
                            "representation content from the weights of the 5: SM fields not supplied = {missing:?}, unmatched components = {extra}"
                        ),
                    ];
                    if missing.is_empty() && extra == 0 {
                        Verdict::holds(claim, "SU(5) ⊃ SU(3)×SU(2)×U(1); one generation = 5̄ ⊕ 10")
                    } else if self.missing_10 {
                        Verdict::fails(
                            claim,
                            "missing 10: SM fermions do not fill a complete 5bar + 10",
                        )
                    } else {
                        Verdict::fails(claim, "5bar + 10 does not reproduce one SM generation")
                    }
                    .with_evidence(evidence)
                }
                None => Verdict::fails(claim, "no verified SM embedding"),
            },
            GUT_CHARGE_QUANTIZATION => {
                let fields = self.fields();
                let tr_q = gut_trace_charge_exact(&fields);
                let charges = su5::electric_charges(&fields);
                let thirds = charges.iter().all(|q| (*q * Ratio::int(3)).den == 1);
                let shown: Vec<String> = charges.iter().map(|q| q.to_string()).collect();
                if tr_q.is_zero() && thirds {
                    Verdict::holds(
                        claim,
                        "every charge is a multiple of 1/3, fixed by tracelessness on the 5",
                    )
                } else {
                    Verdict::fails(claim, "charges are not multiples of 1/3")
                }
                .with_evidence([
                    format!("Q = T₃ + Y over the fermion multiplets: {}", shown.join(", ")),
                    format!(
                        "Tr Q = {tr_q}; the trace alone is the [grav]²U(1) anomaly sum and holds without SU(5)"
                    ),
                    "3a + 2b = 0 on the 5 forces the quark hypercharge from the lepton one".to_string(),
                ])
            }
            GUT_WEINBERG_ANGLE => match gut_weinberg_traces_exact(&self.fields()) {
                Some((t3, q2)) => {
                    let s2 = t3 / q2;
                    if s2 == Ratio::new(3, 8) {
                        Verdict::holds(
                            claim,
                            "sin²θ_W = 3/8 at the unification scale (exact Tr(T₃²)/Tr(Q²))",
                        )
                        .with_evidence([
                            format!("Σ T₃² = {t3}, Σ Q² = {q2}, sin²θ_W = {s2} at M_GUT"),
                            "the low-energy value is gut.weinberg-angle-mz (GQW running), not this cell"
                                .to_string(),
                        ])
                        .with_certified_numeric(format!("{s2}"), format!("{s2}"))
                    } else {
                        Verdict::fails(claim, format!("computed sin²θ_W = {s2} ≠ 3/8"))
                    }
                }
                None => Verdict::fails(claim, "Tr(Q²) vanished; sin²θ_W is undefined"),
            },
            GUT_WEINBERG_ANGLE_MZ => {
                // Georgi–Quinn–Weinberg: α_em and α_s predict sin²θ_W(M_Z)
                // assuming one-loop unification. This does not use the
                // measured mixing angle, so it is not tautological with 3/8.
                let run = if self.supersymmetric {
                    GaugeRunning::mssm()
                } else {
                    GaugeRunning::standard_model()
                };
                let pred = run.predicted_sin2_mz();
                let meas = run.measured_sin2_mz();
                let mismatch = run.sin2_mismatch();
                let evidence = [format!(
                    "GQW one-loop: predicted sin²θ_W(M_Z) = {pred:.4} vs measured {meas:.4} \
                     (mismatch {:.1}%), M_U ≈ {:.2e} GeV",
                    100.0 * mismatch,
                    run.gqw_unification_scale_gev()
                )];
                if mismatch < GQW_HEURISTIC_BAND {
                    Verdict::holds(
                        claim,
                        "GQW running of unification lands on the measured sin²θ_W(M_Z)",
                    )
                    .with_evidence(evidence)
                } else {
                    Verdict::fails(
                        claim,
                        "GQW running of unification misses the measured sin²θ_W(M_Z)",
                    )
                    .with_evidence(evidence)
                }
            }
            GUT_WEINBERG_ANGLE_MZ_INTERVAL => {
                // The heuristic cell's one-loop centre, enclosed by the PDG
                // 2022 hulls of α_s and α_em^{-1} and widened by S. 3/8 at
                // M_GUT is a different claim.
                let run = if self.supersymmetric {
                    GaugeRunning::mssm()
                } else {
                    GaugeRunning::standard_model()
                };
                let shift = declared_shift(self.supersymmetric).1;
                let centre = run.predicted_sin2_mz_exact();
                threshold_verdict(
                    claim,
                    self.supersymmetric,
                    "sin²θ_W(M_Z)",
                    [run.predicted_sin2_mz_interval(), run.predicted_sin2_mz_shifted_interval(shift)],
                    &pdg_2024_sin2theta(),
                    centre.round_to(100_000),
                    vec![
                        format!("one-loop GQW algebraic centre {centre}; inputs {PDG_2022_ALPHA_S_MZ} and {PDG_2022_INV_ALPHA_EM_MZ}"),
                        "not the GUT-scale 3/8; that is gut.weinberg-angle".to_string(),
                    ],
                )
            }
            GUT_COUPLING_UNIFICATION => {
                // Computed at one loop: run α_1, α_2, α_3 from M_Z, fix the
                // unification point from the electroweak lines, and predict
                // α_3(M_Z). Small mismatch ⇒ the three couplings meet.
                let run = if self.supersymmetric {
                    GaugeRunning::mssm()
                } else {
                    GaugeRunning::standard_model()
                };
                let mismatch = run.unification_mismatch();
                let evidence = [
                    format!(
                        "one-loop: predicted α_3(M_Z) = {:.4} vs measured {:.4} (mismatch {:.1}%), M_GUT ≈ {:.2e} GeV",
                        run.predicted_alpha3_mz(),
                        run.measured_alpha3_mz(),
                        100.0 * mismatch,
                        run.unification_scale_gev()
                    ),
                    format!(
                        "two-loop (RK4): α_3⁻¹ gap {:.1}% at M_GUT ≈ {:.2e} GeV",
                        100.0 * run.two_loop_unification_mismatch(),
                        run.two_loop_unification_scale_gev()
                    ),
                ];
                let two_loop = run.two_loop_unification_mismatch();
                if mismatch < 0.03 {
                    Verdict::holds(claim,
                        format!(
                            "the three couplings meet (1-loop {:.0}%, 2-loop {:.0}% gap) — a celebrated near-success",
                            100.0 * mismatch,
                            100.0 * two_loop
                        ),
                    )
                    .with_evidence(evidence)
                } else {
                    Verdict::fails(claim,
                        format!(
                            "the couplings miss unification (1-loop {:.0}%, 2-loop {:.0}% off in α_3)",
                            100.0 * mismatch,
                            100.0 * two_loop
                        ),
                    )
                    .with_evidence(evidence)
                }
            }
            GUT_COUPLING_UNIFICATION_INTERVAL => {
                // Complementary to GQW: α_em^{-1} and sin²θ_W predict α_3(M_Z).
                let run = if self.supersymmetric {
                    GaugeRunning::mssm()
                } else {
                    GaugeRunning::standard_model()
                };
                let shift = declared_shift(self.supersymmetric).1;
                let centre = run.predicted_alpha3_mz_exact();
                threshold_verdict(
                    claim,
                    self.supersymmetric,
                    "α_s(M_Z)",
                    [run.predicted_alpha3_mz_interval(), run.predicted_alpha3_mz_shifted_interval(shift)],
                    &pdg_2022_alpha_s_mz(),
                    centre.round_to(10_000),
                    vec![
                        format!("one-loop α_3 algebraic centre {centre}; inputs pdg-2024-sin2theta and {PDG_2022_INV_ALPHA_EM_MZ}"),
                        "not the GUT-scale 3/8; that is gut.weinberg-angle".to_string(),
                        "not the GQW mixing-angle cell; that is gut.weinberg-angle-mz-interval".to_string(),
                    ],
                )
            }
            GUT_INVERSE_ALPHA_EM_MZ_INTERVAL => {
                // Third vertex: α_s and sin²θ_W predict α_em^{-1}(M_Z).
                let run = if self.supersymmetric {
                    GaugeRunning::mssm()
                } else {
                    GaugeRunning::standard_model()
                };
                let shift = declared_shift(self.supersymmetric).1;
                let centre = run.predicted_inv_alpha_em_mz_exact();
                threshold_verdict(
                    claim,
                    self.supersymmetric,
                    "α_em⁻¹(M_Z)",
                    [run.predicted_inv_alpha_em_mz_interval(), run.predicted_inv_alpha_em_mz_shifted_interval(shift)],
                    &pdg_2022_inv_alpha_em_mz(),
                    centre.round_to(1_000),
                    vec![
                        format!("one-loop α_em^{{-1}} algebraic centre {centre}; inputs pdg-2024-sin2theta and {PDG_2022_ALPHA_S_MZ}"),
                        "not the GUT-scale 3/8; that is gut.weinberg-angle".to_string(),
                        "not the GQW mixing-angle cell; that is gut.weinberg-angle-mz-interval".to_string(),
                        "not the α_3 unification cell; that is gut.coupling-unification-interval".to_string(),
                    ],
                )
            }
            GUT_PROTON_DECAY_VIABLE => {
                // Tie the verdict to the computed unification scale: the
                // dimension-6 rate scales as M_GUT⁻⁴, so a low M_GUT (minimal
                // SU(5)) means a short, already-excluded lifetime.
                let run = if self.supersymmetric {
                    GaugeRunning::mssm()
                } else {
                    GaugeRunning::standard_model()
                };
                let m_gut = run.unification_scale_gev();
                let rec = EmpiricalReceipt::compare(
                    dim6_envelope(&run),
                    &super_kamiokande_proton_lifetime(),
                );
                let evidence = [format!(
                    "computed one-loop M_GUT ≈ {m_gut:.2e} GeV; dimension-6 rate ∝ M_GUT⁻⁴; p → e⁺π⁰ envelope vs Super-K: excluded={} compatible={}",
                    rec.excluded, rec.compatible
                )];
                if rec.excluded {
                    Verdict::fails(
                        claim,
                        "the dimension-6 lifetime is excluded by Super-Kamiokande (τ/B > 2.4×10³⁴ yr)",
                    )
                } else if self.supersymmetric {
                    // The whole-lifetime claim needs the channel SUSY adds.
                    Verdict::undecidable(
                        claim,
                        "SUSY raises M_GUT past the p → e⁺π⁰ limit, but the dimension-5 decay p → K⁺ν̄ it adds is not computed",
                    )
                } else if rec.compatible {
                    Verdict::holds(claim, "the dimension-6 lifetime is above the Super-Kamiokande limit")
                } else {
                    Verdict::undecidable(
                        claim,
                        "the dimension-6 envelope straddles the Super-Kamiokande limit",
                    )
                }
                .with_evidence(evidence)
            }
            GUT_PROTON_LIFETIME_SK => {
                let run = if self.supersymmetric {
                    GaugeRunning::mssm()
                } else {
                    GaugeRunning::standard_model()
                };
                let m_gut = run.unification_scale_gev();
                let tau_units = run.dim6_proton_lifetime_units();
                let envelope = dim6_envelope(&run);
                let dataset = super_kamiokande_proton_lifetime();
                let rec = EmpiricalReceipt::compare(envelope, &dataset);
                let evidence = [
                    format!(
                        "dim-6 scaling τ/10^31 yr = (M_GUT / 10^14 GeV)^4: M_GUT ≈ {m_gut:.2e} GeV \
                         → {tau_units:.3e} (decade envelope) vs {} hull",
                        dataset.id
                    ),
                    format!(
                        "receipt excluded={} compatible={} inconclusive={} \
                         (interval-subset; decade is missing matrix elements, not a remainder certificate)",
                        rec.excluded, rec.compatible, rec.inconclusive
                    ),
                    "not dimension-5 SUSY operators; not a numeric certificate; Takenaka et al. PRD 102, 112011 90% CL p→e+π0"
                        .to_string(),
                ];
                let v = if rec.excluded {
                    Verdict::fails(
                        claim,
                        "dim-6 lifetime envelope is disjoint from the Super-K allowed region",
                    )
                } else if rec.compatible {
                    Verdict::holds(
                        claim,
                        "dim-6 lifetime envelope lies inside the Super-K allowed region",
                    )
                } else {
                    Verdict::undecidable(
                        claim,
                        "dim-6 lifetime envelope overlaps the Super-K hull but is not contained in it",
                    )
                };
                v.with_empirical(rec.status()).with_evidence(evidence)
            }
            _ => Verdict::inapplicable(claim, "claim not made by the SU(5) GUT object"),
        }
    }
    fn ir_package(&self) -> Option<TheoryPackage> {
        Some(self.package())
    }
    fn reparse_package(&self, pkg: &TheoryPackage) -> Result<Box<dyn Theory>, String> {
        let parsed = Self::from_package(pkg)?;
        let mut fork = self.clone();
        fork.missing_10 = parsed.missing_10;
        Ok(Box::new(fork))
    }
    fn structural_mutations(&self) -> Vec<(String, Box<dyn Theory>)> {
        if self.missing_10 {
            return Vec::new();
        }
        let src = render_package(&self.package());
        let Ok(pkg) = parse_package(&src) else {
            return Vec::new();
        };
        let mutated = apply_mutation(
            &pkg,
            &PackageMutation::AppendEquation(Self::missing_equation()),
        );
        if let Ok(parsed) = Self::from_package(&mutated) {
            if parsed.missing_10 {
                let mut fork = self.clone();
                fork.missing_10 = true;
                return vec![("add-missing-10".into(), Box::new(fork))];
            }
        }
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use physis_core::claim::VerdictKind;
    use physis_core::DerivationAssurance;

    fn verdict(t: &dyn Theory, id: &str) -> Verdict {
        let c = t.claims().into_iter().find(|c| c.id_str() == id).unwrap();
        t.evaluate(&c)
    }

    #[test]
    fn weinberg_angle_is_exactly_three_eighths() {
        let (t3, q2) = gut_weinberg_traces_exact(SM_WEYL_FIELDS).expect("Tr(Q²) is nonzero");
        assert_eq!((t3, q2), (Ratio::int(2), Ratio::new(16, 3)));
        assert_eq!(t3 / q2, Ratio::new(3, 8));
        let g = Su5Gut::default();
        let v = verdict(&g, GUT_WEINBERG_ANGLE);
        assert_eq!(v.kind, VerdictKind::Holds);
        assert_eq!(v.class, ClaimClass::ModelInternal);
        assert_eq!(v.derivation(), DerivationAssurance::CertifiedNumeric);
        assert_eq!(v.numeric_lo(), Some("3/8"));
        assert_eq!(v.numeric_hi(), Some("3/8"));
        assert!(
            v.evidence
                .iter()
                .any(|e| e.contains("Σ T₃² = 2") && e.contains("Σ Q² = 16/3")),
            "evidence must quote the exact traces, not a float: {:?}",
            v.evidence
        );
        // The GUT-scale cell must not pretend 3/8 is the M_Z value.
        assert!(
            !v.evidence
                .iter()
                .any(|e| e.contains("0.231") && e.contains("3/8")),
            "do not mix the M_Z measurement into the 3/8 hold evidence: {:?}",
            v.evidence
        );
    }

    #[test]
    fn weinberg_cells_name_a_domain() {
        let g = Su5Gut::default();
        let claim = |id: &str| g.claims().into_iter().find(|c| c.id_str() == id).unwrap();
        for id in [
            GUT_WEINBERG_ANGLE,
            GUT_WEINBERG_ANGLE_MZ,
            GUT_WEINBERG_ANGLE_MZ_INTERVAL,
            GUT_COUPLING_UNIFICATION_INTERVAL,
            GUT_INVERSE_ALPHA_EM_MZ_INTERVAL,
        ] {
            let c = claim(id);
            assert!(
                !c.domain().is_encoding_wide(),
                "{id} must name a regime, not encoding-wide: {:?}",
                c.domain()
            );
        }
        let scale = claim(GUT_WEINBERG_ANGLE);
        assert!(
            scale
                .domain()
                .regimes
                .iter()
                .any(|r| r.contains("unification-scale")),
            "GUT-scale 3/8 regime: {:?}",
            scale.domain()
        );
        let mz = claim(GUT_WEINBERG_ANGLE_MZ);
        assert!(
            mz.domain().regimes.iter().any(|r| r == "M_Z"),
            "GQW regime: {:?}",
            mz.domain()
        );
        let interval = claim(GUT_WEINBERG_ANGLE_MZ_INTERVAL);
        assert!(
            interval.domain().regimes.iter().any(|r| r == "M_Z"),
            "PDG interval regime: {:?}",
            interval.domain()
        );
        let alpha3 = claim(GUT_COUPLING_UNIFICATION_INTERVAL);
        assert!(
            alpha3.domain().regimes.iter().any(|r| r == "M_Z"),
            "α_3 interval regime: {:?}",
            alpha3.domain()
        );
        assert!(
            alpha3
                .commitments()
                .datasets
                .iter()
                .any(|d| d == PDG_2022_ALPHA_S_MZ),
            "α_3 cell must commit to the PDG α_s Dataset id: {:?}",
            alpha3.commitments()
        );
        let invem = claim(GUT_INVERSE_ALPHA_EM_MZ_INTERVAL);
        assert!(
            invem.domain().regimes.iter().any(|r| r == "M_Z"),
            "inv-alpha-em interval regime: {:?}",
            invem.domain()
        );
        assert!(
            invem
                .commitments()
                .datasets
                .iter()
                .any(|d| d == PDG_2022_INV_ALPHA_EM_MZ),
            "inv-alpha-em cell must commit to the PDG α_em Dataset id: {:?}",
            invem.commitments()
        );
        // Super-K is a Dataset; the empirical cell names the dim-6 / p→e+π0 regime.
        let sk = claim(GUT_PROTON_LIFETIME_SK);
        assert!(
            !sk.domain().is_encoding_wide(),
            "Super-K p→e+π0 must name a regime: {:?}",
            sk.domain()
        );
        assert!(
            sk.domain().regimes.iter().any(|r| r.contains("p→e+π0")),
            "Super-K regime: {:?}",
            sk.domain()
        );
        assert!(
            sk.commitments()
                .datasets
                .iter()
                .any(|d| d == SK_2020_P_E_PI0),
            "Super-K cell must commit to the Dataset id: {:?}",
            sk.commitments()
        );
        let trq = claim(GUT_CHARGE_QUANTIZATION);
        assert!(
            trq.domain().is_encoding_wide(),
            "Tr Q is executed ΣY, not a named mixing-angle regime: {:?}",
            trq.domain()
        );
    }

    #[test]
    fn gqw_running_fails_minimal_su5_and_holds_for_susy() {
        let mut g = Su5Gut::default();
        let v = verdict(&g, GUT_WEINBERG_ANGLE_MZ);
        assert_eq!(v.kind, VerdictKind::Fails);
        assert_eq!(v.class, ClaimClass::Heuristic);
        assert!(
            v.evidence
                .iter()
                .any(|e| e.contains("predicted sin²θ_W(M_Z)")),
            "evidence: {:?}",
            v.evidence
        );
        // The fail evidence quotes the low-energy prediction, not 3/8 as if it
        // were the M_Z value.
        assert!(
            v.evidence
                .iter()
                .any(|e| e.contains("0.20") || e.contains("0.21")),
            "SM GQW should quote ~0.21, got {:?}",
            v.evidence
        );
        g.set("supersymmetric", KnobValue::Bool(true)).unwrap();
        let u = verdict(&g, GUT_WEINBERG_ANGLE_MZ);
        assert_eq!(u.kind, VerdictKind::Holds);
        assert_eq!(u.class, ClaimClass::Heuristic);
        // A hold must not claim 3/8 at M_Z.
        assert!(
            !u.evidence.iter().any(|e| e.contains("3/8")),
            "MSSM hold must not quote 3/8 as the M_Z value: {:?}",
            u.evidence
        );
    }

    #[test]
    fn gqw_interval_excludes_minimal_su5_and_is_too_coarse_for_mssm() {
        use physis_core::EmpiricalStatus;
        let mut g = Su5Gut::default();
        let v = verdict(&g, GUT_WEINBERG_ANGLE_MZ_INTERVAL);
        assert_eq!(v.kind, VerdictKind::Fails);
        assert_eq!(v.class, ClaimClass::EmpiricalPrediction);
        assert_eq!(v.empirical(), EmpiricalStatus::Excluded);
        assert_eq!(v.derivation(), DerivationAssurance::Executed);
        assert_ne!(v.derivation(), DerivationAssurance::CertifiedNumeric);
        let lo = v.numeric_lo().expect("GQW interval overlay");
        let hi = v.numeric_hi().expect("GQW interval overlay");
        assert_ne!(lo, hi, "input-interval hull is not a point Ratio");
        assert_eq!(
            physis_numeric::Interval::parse_display(&format!("[{lo}, {hi}]"))
                .map(|i| i.to_string()),
            Some(format!("[{lo}, {hi}]")),
            "overlay must be a canonical Interval dump"
        );
        let min_nll = v.statistical_nll().expect("PDG Gaussian NLL");
        assert!(
            v.evidence
                .iter()
                .any(|e| e.contains("algebraic centre") && e.contains("12588941801/60643400058")),
            "evidence: {:?}",
            v.evidence
        );
        assert!(
            v.evidence.iter().any(|e| e.contains("pdg-2024-sin2theta")),
            "evidence: {:?}",
            v.evidence
        );
        assert!(
            v.evidence
                .iter()
                .any(|e| e.contains(PDG_2022_ALPHA_S_MZ) && e.contains(PDG_2022_INV_ALPHA_EM_MZ)),
            "evidence must name sourced input listings: {:?}",
            v.evidence
        );
        assert!(
            v.evidence.iter().any(|e| e.contains("gaussian NLL")),
            "evidence: {:?}",
            v.evidence
        );
        assert!(
            !v.evidence
                .iter()
                .any(|e| e.contains("3/8") && e.contains("0.231")),
            "do not mix GUT-scale 3/8 into the M_Z interval evidence: {:?}",
            v.evidence
        );
        g.set("supersymmetric", KnobValue::Bool(true)).unwrap();
        let u = verdict(&g, GUT_WEINBERG_ANGLE_MZ_INTERVAL);
        assert_eq!(u.kind, VerdictKind::Undecidable);
        assert_eq!(u.empirical(), EmpiricalStatus::Inconclusive);
        assert!(
            u.evidence
                .iter()
                .any(|e| e.contains("algebraic centre") && e.contains("522562687/2262813435")),
            "evidence: {:?}",
            u.evidence
        );
        let susy_nll = u.statistical_nll().expect("PDG Gaussian NLL under MSSM");
        assert_eq!(min_nll, "1404225/8");
        assert_eq!(susy_nll, "81/2");
        assert_ne!(u.derivation(), DerivationAssurance::CertifiedNumeric);
        // Heuristic folklore can still hold while the input-interval receipt is too coarse.
        assert_eq!(verdict(&g, GUT_WEINBERG_ANGLE_MZ).kind, VerdictKind::Holds);
    }

    #[test]
    fn coupling_unification_interval_excludes_minimal_su5_and_cannot_decide_mssm() {
        use physis_core::EmpiricalStatus;
        let mut g = Su5Gut::default();
        let v = verdict(&g, GUT_COUPLING_UNIFICATION_INTERVAL);
        assert_eq!(v.kind, VerdictKind::Fails);
        assert_eq!(v.class, ClaimClass::EmpiricalPrediction);
        assert_eq!(v.empirical(), EmpiricalStatus::Excluded);
        assert_eq!(v.derivation(), DerivationAssurance::Executed);
        assert_ne!(v.derivation(), DerivationAssurance::CertifiedNumeric);
        let lo = v.numeric_lo().expect("α_3 interval overlay");
        let hi = v.numeric_hi().expect("α_3 interval overlay");
        assert_ne!(lo, hi, "input-interval hull is not a point Ratio");
        assert_eq!(
            physis_numeric::Interval::parse_display(&format!("[{lo}, {hi}]"))
                .map(|i| i.to_string()),
            Some(format!("[{lo}, {hi}]")),
            "overlay must be a canonical Interval dump"
        );
        assert_eq!(
            g.claims()
                .into_iter()
                .find(|c| c.id_str() == GUT_COUPLING_UNIFICATION_INTERVAL)
                .unwrap()
                .statement_hash()
                .to_hex(),
            "841e67ef4982da0320a7a95900b9f03644a3b7f9afd8a7cf146f4261cc558b0c"
        );
        let min_nll = v.statistical_nll().expect("PDG Gaussian NLL");
        assert!(
            v.evidence
                .iter()
                .any(|e| e.contains("algebraic centre") && e.contains("10900000000/153404164479")),
            "evidence: {:?}",
            v.evidence
        );
        assert!(
            v.evidence.iter().any(|e| e.contains(PDG_2022_ALPHA_S_MZ)),
            "evidence: {:?}",
            v.evidence
        );
        assert!(
            v.evidence
                .iter()
                .any(|e| e.contains("pdg-2024-sin2theta") && e.contains(PDG_2022_INV_ALPHA_EM_MZ)),
            "evidence must name sourced input listings: {:?}",
            v.evidence
        );
        assert!(
            v.evidence.iter().any(|e| e.contains("gaussian NLL")),
            "evidence: {:?}",
            v.evidence
        );
        assert!(
            !v.evidence
                .iter()
                .any(|e| e.contains("3/8") && e.contains("0.231")),
            "do not mix GUT-scale 3/8 into the α_3 interval evidence: {:?}",
            v.evidence
        );
        g.set("supersymmetric", KnobValue::Bool(true)).unwrap();
        let u = verdict(&g, GUT_COUPLING_UNIFICATION_INTERVAL);
        assert_eq!(u.kind, VerdictKind::Undecidable);
        assert_eq!(u.empirical(), EmpiricalStatus::Inconclusive);
        assert!(
            u.evidence
                .iter()
                .any(|e| e.contains("algebraic centre") && e.contains("20000000/171582291")),
            "evidence: {:?}",
            u.evidence
        );
        let susy_nll = u.statistical_nll().expect("PDG Gaussian NLL under MSSM");
        assert_eq!(min_nll, "1352");
        assert_eq!(susy_nll, "169/162");
        assert_ne!(u.derivation(), DerivationAssurance::CertifiedNumeric);
        assert_eq!(
            verdict(&g, GUT_COUPLING_UNIFICATION).kind,
            VerdictKind::Holds
        );
    }

    #[test]
    fn inverse_alpha_em_interval_excludes_minimal_su5_and_cannot_decide_mssm() {
        use physis_core::EmpiricalStatus;
        let mut g = Su5Gut::default();
        let v = verdict(&g, GUT_INVERSE_ALPHA_EM_MZ_INTERVAL);
        assert_eq!(v.kind, VerdictKind::Fails);
        assert_eq!(v.class, ClaimClass::EmpiricalPrediction);
        assert_eq!(v.empirical(), EmpiricalStatus::Excluded);
        assert_eq!(v.derivation(), DerivationAssurance::Executed);
        assert_ne!(v.derivation(), DerivationAssurance::CertifiedNumeric);
        let lo = v.numeric_lo().expect("inv-alpha-em interval overlay");
        let hi = v.numeric_hi().expect("inv-alpha-em interval overlay");
        assert_ne!(lo, hi, "input-interval hull is not a point Ratio");
        assert_eq!(
            physis_numeric::Interval::parse_display(&format!("[{lo}, {hi}]"))
                .map(|i| i.to_string()),
            Some(format!("[{lo}, {hi}]")),
            "overlay must be a canonical Interval dump"
        );
        assert_eq!(
            g.claims()
                .into_iter()
                .find(|c| c.id_str() == GUT_INVERSE_ALPHA_EM_MZ_INTERVAL)
                .unwrap()
                .statement_hash()
                .to_hex(),
            "bb0f6a71ec4896d8fe3156edf1f5d370324c29be5543eb47aee4c7c74a16eb47"
        );
        let min_nll = v.statistical_nll().expect("PDG Gaussian NLL");
        assert!(
            v.evidence
                .iter()
                .any(|e| e.contains("algebraic centre") && e.contains("109000000000/1413537291")),
            "evidence: {:?}",
            v.evidence
        );
        assert!(
            v.evidence
                .iter()
                .any(|e| e.contains(PDG_2022_INV_ALPHA_EM_MZ)),
            "evidence: {:?}",
            v.evidence
        );
        assert!(
            v.evidence
                .iter()
                .any(|e| e.contains("pdg-2024-sin2theta") && e.contains(PDG_2022_ALPHA_S_MZ)),
            "evidence must name sourced input listings: {:?}",
            v.evidence
        );
        assert!(
            v.evidence.iter().any(|e| e.contains("gaussian NLL")),
            "evidence: {:?}",
            v.evidence
        );
        g.set("supersymmetric", KnobValue::Bool(true)).unwrap();
        let u = verdict(&g, GUT_INVERSE_ALPHA_EM_MZ_INTERVAL);
        assert_eq!(u.kind, VerdictKind::Undecidable);
        assert_eq!(u.empirical(), EmpiricalStatus::Inconclusive);
        assert!(
            u.evidence
                .iter()
                .any(|e| e.contains("algebraic centre") && e.contains("200000000/1581039")),
            "evidence: {:?}",
            u.evidence
        );
        let susy_nll = u.statistical_nll().expect("PDG Gaussian NLL under MSSM");
        fn parse_ratio(s: &str) -> physis_numeric::Ratio {
            if let Some((n, d)) = s.split_once('/') {
                physis_numeric::Ratio::new(n.parse().unwrap(), d.parse().unwrap())
            } else {
                physis_numeric::Ratio::int(s.parse().unwrap())
            }
        }
        assert!(
            parse_ratio(susy_nll) < parse_ratio(min_nll),
            "MSSM centre should be closer to PDG inv-alpha-em than minimal SU(5): {susy_nll} vs {min_nll}"
        );
        assert_ne!(u.derivation(), DerivationAssurance::CertifiedNumeric);
        // Heuristic α_3 folklore can still hold while this vertex stays excluded.
        assert_eq!(
            verdict(&g, GUT_COUPLING_UNIFICATION).kind,
            VerdictKind::Holds
        );
    }

    #[test]
    fn proton_lifetime_sk_excludes_minimal_su5_and_allows_mssm_dim6() {
        use physis_core::EmpiricalStatus;
        let mut g = Su5Gut::default();
        let v = verdict(&g, GUT_PROTON_LIFETIME_SK);
        assert_eq!(v.kind, VerdictKind::Fails);
        assert_eq!(v.class, ClaimClass::EmpiricalPrediction);
        assert_eq!(v.empirical(), EmpiricalStatus::Excluded);
        assert_eq!(v.derivation(), DerivationAssurance::Executed);
        assert_ne!(v.derivation(), DerivationAssurance::CertifiedNumeric);
        assert!(
            v.statistical_nll().is_none(),
            "Super-K is a one-sided limit, not a Gaussian: {:?}",
            v.statistical_nll()
        );
        assert!(
            v.evidence.iter().any(|e| e.contains(SK_2020_P_E_PI0)),
            "evidence: {:?}",
            v.evidence
        );
        assert!(
            v.evidence
                .iter()
                .any(|e| e.contains("Takenaka") && e.contains("not a numeric certificate")),
            "evidence must cite Super-K and refuse P3N: {:?}",
            v.evidence
        );
        g.set("supersymmetric", KnobValue::Bool(true)).unwrap();
        let u = verdict(&g, GUT_PROTON_LIFETIME_SK);
        assert_eq!(u.kind, VerdictKind::Holds);
        assert_eq!(u.empirical(), EmpiricalStatus::Compatible);
        assert_eq!(u.derivation(), DerivationAssurance::Executed);
        assert_ne!(u.derivation(), DerivationAssurance::CertifiedNumeric);
        assert!(u.statistical_nll().is_none());
        assert_eq!(
            verdict(&g, GUT_PROTON_DECAY_VIABLE).kind,
            VerdictKind::Undecidable
        );
    }

    #[test]
    fn charge_is_quantized_by_traceless_generator() {
        let g = Su5Gut::default();
        let v = verdict(&g, GUT_CHARGE_QUANTIZATION);
        assert_eq!(v.kind, VerdictKind::Holds);
        assert_eq!(v.class, ClaimClass::ModelInternal);
        assert_eq!(v.derivation(), DerivationAssurance::Executed);
        assert_ne!(v.derivation(), DerivationAssurance::CertifiedNumeric);
        assert!(gut_trace_charge_exact(SM_WEYL_FIELDS).is_zero());
        assert!(
            v.evidence
                .iter()
                .any(|e| e.contains("anomaly sum and holds without SU(5)")),
            "Tr Q must admit it is the grav anomaly, not a second P3N: {:?}",
            v.evidence
        );
    }

    #[test]
    fn minimal_su5_is_falsified_but_susy_revives_it() {
        // Minimal SU(5): couplings miss and proton decay is excluded.
        let mut g = Su5Gut::default();
        assert_eq!(
            verdict(&g, GUT_COUPLING_UNIFICATION).kind,
            VerdictKind::Fails
        );
        assert_eq!(
            verdict(&g, GUT_PROTON_DECAY_VIABLE).kind,
            VerdictKind::Fails
        );
        assert_eq!(verdict(&g, GUT_WEINBERG_ANGLE_MZ).kind, VerdictKind::Fails);

        // SUSY lifts the coupling miss. The proton lifetime becomes open, not
        // safe: dimension-5 decay is not computed.
        g.set("supersymmetric", KnobValue::Bool(true)).unwrap();
        let u = verdict(&g, GUT_COUPLING_UNIFICATION);
        assert_eq!(u.kind, VerdictKind::Holds);
        assert_eq!(u.class, ClaimClass::Heuristic);
        assert_eq!(
            verdict(&g, GUT_PROTON_DECAY_VIABLE).kind,
            VerdictKind::Undecidable
        );
        assert_eq!(verdict(&g, GUT_WEINBERG_ANGLE_MZ).kind, VerdictKind::Holds);
    }

    #[test]
    fn sm_embeds_in_su5() {
        let g = Su5Gut::default();
        assert_eq!(verdict(&g, GUT_SM_EMBEDDING).kind, VerdictKind::Holds);
        let cell = g
            .claims()
            .into_iter()
            .find(|c| c.id_str() == GUT_SM_EMBEDDING)
            .unwrap();
        assert!(
            !cell.domain().is_encoding_wide(),
            "embedding must name complete 5bar + 10: {:?}",
            cell.domain()
        );
        assert!(
            cell.domain()
                .regimes
                .iter()
                .any(|r| r.contains("complete 5bar + 10")),
            "embedding regime: {:?}",
            cell.domain()
        );
    }

    #[test]
    fn missing_10_is_ir_not_a_knob() {
        assert!(
            Su5Gut::default()
                .set("missing_10", KnobValue::Bool(true))
                .is_err(),
            "missing 10 is an IR mutation, not a knob"
        );
        assert!(
            Su5Gut::default()
                .set("missing-10", KnobValue::Bool(true))
                .is_err(),
            "missing-10 is not a knob"
        );
        assert!(
            Su5Gut::default()
                .set("add-missing-10", KnobValue::Bool(true))
                .is_err(),
            "add-missing-10 is not a knob"
        );
        let g = Su5Gut::default();
        assert!(!g.missing_10);
        let src = render_package(&g.package());
        let pkg = parse_package(&src).unwrap();
        assert_eq!(pkg.equations.len(), 1, "live package must stay 5bar + 10");
        assert_eq!(pkg.equations[0], EMBEDDING_EQ);
        assert_eq!(
            Su5Gut::from_package(&pkg).unwrap(),
            g,
            "IR round-trip must preserve complete 5bar + 10"
        );
        let mutated = apply_mutation(
            &pkg,
            &PackageMutation::AppendEquation(Su5Gut::missing_equation()),
        );
        let parsed = Su5Gut::from_package(&mutated).unwrap();
        assert!(parsed.missing_10);
        let mut fork = g.clone();
        fork.missing_10 = true;
        assert_eq!(fork.id(), "su5-gut");
        assert_eq!(verdict(&fork, GUT_SM_EMBEDDING).kind, VerdictKind::Fails);
        assert_eq!(
            verdict(&fork, GUT_CHARGE_QUANTIZATION).kind,
            VerdictKind::Holds
        );
        assert_eq!(verdict(&fork, GUT_WEINBERG_ANGLE).kind, VerdictKind::Holds);
        assert_eq!(verdict(&g, GUT_SM_EMBEDDING).kind, VerdictKind::Holds);
        let cell = fork
            .claims()
            .into_iter()
            .find(|c| c.id_str() == GUT_SM_EMBEDDING)
            .unwrap();
        let v = fork.evaluate(&cell);
        assert!(
            !v.summary.contains("supersymmetric") && !v.summary.contains("MSSM"),
            "missing 10 is not a knob: {}",
            v.summary
        );
        assert!(
            v.evidence
                .iter()
                .any(|e| e.contains("Q_L") && e.contains("e_R^c")),
            "got {:?}",
            v.evidence
        );

        let mut susy = fork.clone();
        susy.set("supersymmetric", KnobValue::Bool(true)).unwrap();
        assert_eq!(verdict(&susy, GUT_SM_EMBEDDING).kind, VerdictKind::Fails);
        assert_eq!(
            verdict(&susy, GUT_WEINBERG_ANGLE_MZ).kind,
            VerdictKind::Holds
        );

        let probes = Su5Gut::default().structural_mutations();
        assert!(
            probes.iter().any(|(label, _)| label == "add-missing-10"),
            "live su5-gut must offer add-missing-10: {:?}",
            probes.iter().map(|(l, _)| l.as_str()).collect::<Vec<_>>()
        );
        let probe = probes
            .iter()
            .find(|(label, _)| label == "add-missing-10")
            .expect("add-missing-10");
        assert_eq!(
            verdict(probe.1.as_ref(), GUT_SM_EMBEDDING).kind,
            VerdictKind::Fails
        );
        assert_eq!(
            verdict(probe.1.as_ref(), GUT_WEINBERG_ANGLE).kind,
            VerdictKind::Holds
        );
        let fork_probes = fork.structural_mutations();
        assert!(
            fork_probes
                .iter()
                .all(|(label, _)| label != "add-missing-10"),
            "missing-10 fork must not re-offer add-missing-10"
        );
        let live = Su5Gut::default();
        let canonical = physis_ir::certify_round_trip(&live.ir_package().unwrap()).unwrap();
        let parsed = parse_package(&canonical).unwrap();
        let mut susy_live = Su5Gut::default();
        susy_live
            .set("supersymmetric", KnobValue::Bool(true))
            .unwrap();
        let rebuilt = susy_live.reparse_package(&parsed).unwrap();
        assert_eq!(
            rebuilt.get("supersymmetric").unwrap(),
            KnobValue::Bool(true),
            "reparse must overlay missing-10 IR onto live knobs"
        );
        assert_eq!(
            verdict(rebuilt.as_ref(), GUT_SM_EMBEDDING).kind,
            VerdictKind::Holds,
            "live complete 5bar + 10 still Holds embedding"
        );
        assert_eq!(
            verdict(rebuilt.as_ref(), GUT_WEINBERG_ANGLE_MZ).kind,
            VerdictKind::Holds
        );
        let live_rebuilt = live.reparse_package(&parsed).unwrap();
        assert_eq!(
            verdict(live_rebuilt.as_ref(), GUT_SM_EMBEDDING).kind,
            VerdictKind::Holds
        );
        assert!(
            crate::olbers::OlbersSky::static_euclidean()
                .structural_mutations()
                .iter()
                .all(|(label, _)| label != "add-missing-10"),
            "olbers-static must not grow add-missing-10"
        );
        assert!(
            crate::computation::TuringMachine::default()
                .structural_mutations()
                .iter()
                .all(|(label, _)| label != "add-missing-10"),
            "turing-machine must not grow add-missing-10"
        );
        assert!(
            crate::blackbody::Blackbody::planck()
                .structural_mutations()
                .iter()
                .all(|(label, _)| label != "add-missing-10"),
            "planck must not grow add-missing-10"
        );
        assert!(
            Su5Gut::default()
                .set("supersymmetric", KnobValue::Bool(true))
                .is_ok(),
            "su5-gut keeps the supersymmetric knob"
        );
    }

    #[test]
    fn coupling_unification_verdict_carries_computed_numbers() {
        // The verdict is backed by an actual one-loop RGE prediction, not a
        // stored sentence: the evidence must quote a predicted α_3 and M_GUT.
        let g = Su5Gut::default();
        let v = verdict(&g, GUT_COUPLING_UNIFICATION);
        assert_eq!(v.kind, VerdictKind::Fails);
        assert!(
            v.evidence.iter().any(|e| e.contains("predicted α_3")),
            "evidence: {:?}",
            v.evidence
        );
        assert!(v.evidence.iter().any(|e| e.contains("M_GUT")));
    }
}
