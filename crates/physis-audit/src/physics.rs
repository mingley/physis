//! Physics corpus: claims must notice when their physics is broken.
//!
//! Two attacks run over live theories:
//!
//! - **falsifiers**: a named broken fork must take the claim it breaks out of
//!   `holds`.
//! - **inert claims**: a verdict that says `executed` or stronger must change
//!   (outcome, summary, or evidence) somewhere across the theory's knobs and
//!   forks. One that never moves computed nothing from the theory. It must be
//!   tagged `asserted` or be listed in [`PURE_IDENTITIES`] with a reason.
//!
//! The inert test is necessary, not sufficient: a claim whose evidence moves
//! can still have an outcome that never does.

use std::collections::{BTreeMap, BTreeSet};

use physis_core::knob::{KnobDomain, KnobValue};
use physis_core::{DerivationAssurance, VerdictKind};
use physis_theory::Theory;

/// A broken fork and the claim that must stop holding on it.
pub struct Falsifier {
    /// Theory slug.
    pub theory: &'static str,
    /// Fork label from `structural_mutations`.
    pub fork: &'static str,
    /// Claim that must hold live and not hold on the fork.
    pub claim: &'static str,
}

const fn f(theory: &'static str, fork: &'static str, claim: &'static str) -> Falsifier {
    Falsifier {
        theory,
        fork,
        claim,
    }
}

/// Broken encodings the standing claims must catch.
pub const FALSIFIERS: &[Falsifier] = &[
    f("klein-gordon", "add-next-nearest", "field.causal"),
    f("wilson-u1", "add-link-mass", "gauge.invariant"),
    f("wilson-su2", "add-link-mass", "gauge.invariant"),
    f("wilson-su3", "add-link-mass", "gauge.invariant"),
    f("wilson-su2", "add-17-flavours", "gauge.asymptotic-freedom"),
    f("wilson-su3", "add-17-flavours", "gauge.asymptotic-freedom"),
    f("maxwell-vacuum", "drop-displacement-current", "em.ampere"),
    f(
        "maxwell-vacuum",
        "drop-displacement-current",
        "em.charge-conservation",
    ),
    f("maxwell-vacuum", "add-proca", "em.charge-conservation"),
    f(
        "standard-model",
        "add-missing-eR",
        "consistency.anomaly-cancellation",
    ),
    f(
        "standard-model",
        "add-missing-eR",
        "sm.hypercharge-derivation",
    ),
    f(
        "standard-model",
        "add-missing-eR",
        "empirical.charge-quantization",
    ),
    f("bell-test", "add-pr-box", "quantum.tsirelson-bound"),
];

/// `(theory, claim, reason)` for verdicts that are computed but have no
/// parameter to vary.
pub const PURE_IDENTITIES: &[(&str, &str, &str)] = &[
    (
        "special-relativity",
        "sr.cross-product-jacobi",
        "exact polynomial identity",
    ),
    (
        "special-relativity",
        "sr.lagrange-identity",
        "exact polynomial identity",
    ),
    (
        "special-relativity",
        "sr.matrix-det-product",
        "exact polynomial identity",
    ),
    (
        "de-rham",
        "dec.d-squared-one",
        "exact identity on one simplex",
    ),
    (
        "bell-test",
        "quantum.local-realism-bound",
        "enumeration of all 16 strategies",
    ),
    (
        "bell-test",
        "quantum.born-normalization",
        "norm of a normalized ket; true by construction",
    ),
    (
        "maxwell-vacuum",
        "em.wave-speed-c",
        "compares measured constants, which are not knobs",
    ),
    (
        "maxwell-vacuum",
        "em.constitutive-linear",
        "vacuum has no material knob; moves on linear-medium",
    ),
    (
        "maxwell-vacuum",
        "em.lorentz-invariance",
        "vacuum has no material knob; moves on linear-medium",
    ),
    (
        "linear-medium",
        "em.charge-conservation",
        "independent of the medium; falsified on maxwell-vacuum",
    ),
    (
        "su5-gut",
        "gut.charge-quantization",
        "exact trace over the fixed field table",
    ),
    (
        "su5-gut",
        "gut.weinberg-angle",
        "exact trace over the fixed field table",
    ),
];

/// A verdict that claims a computation but never moves.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct InertClaim {
    /// Theory slug.
    pub theory: String,
    /// Claim id.
    pub claim: String,
    /// The one summary the claim ever gives.
    pub summary: String,
}

/// Values to try for one knob, given its current value.
fn probe_values(domain: &KnobDomain, current: &KnobValue) -> Vec<KnobValue> {
    match (domain, current) {
        (KnobDomain::Bool, _) => vec![KnobValue::Bool(false), KnobValue::Bool(true)],
        (KnobDomain::Int { min, max }, KnobValue::Int(v)) => {
            [*min, v.saturating_sub(1), v.saturating_add(1), *max]
                .map(KnobValue::Int)
                .to_vec()
        }
        (KnobDomain::UInt { min, max }, KnobValue::UInt(v)) => {
            let mut out = vec![*min, v.saturating_sub(1), v.saturating_add(1)];
            // Large sizes only cost time.
            out.push((*max).min(v.saturating_mul(2)));
            out.into_iter().map(KnobValue::UInt).collect()
        }
        (KnobDomain::Float { min, max }, KnobValue::Float(v)) => [*min, v * 0.5, v * 1.5, *max]
            .map(KnobValue::Float)
            .to_vec(),
        (KnobDomain::Choice(options), _) => options
            .iter()
            .map(|o| KnobValue::Choice((*o).to_string()))
            .collect(),
        _ => Vec::new(),
    }
}

/// The theory itself, every one-knob change, and every structural fork.
fn neighbours(theory: &dyn Theory) -> Vec<Box<dyn Theory>> {
    let mut out = vec![theory.fork()];
    for spec in theory.specs() {
        let Ok(current) = theory.get(spec.name) else {
            continue;
        };
        for value in probe_values(&spec.domain, &current) {
            let mut fork = theory.fork();
            if fork.set(spec.name, value).is_ok() {
                out.push(fork);
            }
        }
    }
    out.extend(theory.structural_mutations().into_iter().map(|(_, t)| t));
    out
}

/// Every claim of `theory` that says it was computed and never changes.
pub fn inert_claims(theory: &dyn Theory) -> Vec<InertClaim> {
    let mut seen: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for t in neighbours(theory) {
        for (claim, v) in t.evaluate_all() {
            seen.entry(claim.id_str().to_string())
                .or_default()
                .insert(format!("{:?}|{}|{:?}", v.kind, v.summary, v.evidence));
        }
    }
    theory
        .evaluate_all()
        .into_iter()
        .filter(|(claim, v)| {
            matches!(v.kind, VerdictKind::Holds | VerdictKind::Fails)
                && v.derivation() != DerivationAssurance::Asserted
                && seen.get(claim.id_str()).is_some_and(|s| s.len() == 1)
        })
        .map(|(claim, v)| InertClaim {
            theory: theory.id().to_string(),
            claim: claim.id_str().to_string(),
            summary: v.summary,
        })
        .collect()
}

fn kind_of(theory: &dyn Theory, claim: &str) -> Option<VerdictKind> {
    theory
        .evaluate_all()
        .into_iter()
        .find(|(c, _)| c.id_str() == claim)
        .map(|(_, v)| v.kind)
}

fn check_falsifier(theory: &dyn Theory, case: &Falsifier) -> Result<(), String> {
    let name = format!("{} / {} / {}", case.theory, case.fork, case.claim);
    // A claim that never held cannot be broken.
    if kind_of(theory, case.claim) != Some(VerdictKind::Holds) {
        return Err(format!("{name}: claim does not hold live; corpus broken"));
    }
    let fork = theory
        .structural_mutations()
        .into_iter()
        .find(|(label, _)| label == case.fork)
        .ok_or_else(|| format!("{name}: fork is gone; corpus broken"))?
        .1;
    match kind_of(fork.as_ref(), case.claim) {
        Some(VerdictKind::Holds) | None => Err(format!("{name}: broken physics still holds")),
        Some(_) => Ok(()),
    }
}

/// Run both attacks over `theories`. Falsifiers whose theory is absent are an
/// error, so the corpus cannot be passed by leaving a theory out. The
/// theories must be at their default knobs.
pub fn attack_physics<'a>(
    theories: impl IntoIterator<Item = &'a dyn Theory>,
) -> Result<(), String> {
    let theories: Vec<&dyn Theory> = theories.into_iter().collect();
    for case in FALSIFIERS {
        let theory = theories
            .iter()
            .find(|t| t.id() == case.theory)
            .ok_or_else(|| format!("{}: theory not supplied", case.theory))?;
        check_falsifier(*theory, case)?;
    }
    let inert: Vec<String> = theories
        .iter()
        .flat_map(|t| inert_claims(*t))
        .filter(|i| {
            !PURE_IDENTITIES
                .iter()
                .any(|(t, c, _)| *t == i.theory && *c == i.claim)
        })
        .map(|i| format!("{} {}: {}", i.theory, i.claim, i.summary))
        .collect();
    if inert.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "claims tagged as computed that never change:\n  {}",
            inert.join("\n  ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use physis_core::knob::{KnobSpec, Knobbed};
    use physis_core::{Claim, ClaimClass, CoreError, LayerId, Verdict};
    use physis_theory::{em::MaxwellVacuum, StandardModel};

    /// One claim that always holds, tagged as computed or as asserted.
    #[derive(Clone)]
    struct Rigged {
        asserted: bool,
    }

    impl Knobbed for Rigged {
        fn specs(&self) -> &'static [KnobSpec] {
            &[]
        }
        fn get(&self, name: &str) -> Result<KnobValue, CoreError> {
            Err(CoreError::UnknownKnob { name: name.into() })
        }
        fn set(&mut self, name: &str, _: KnobValue) -> Result<KnobValue, CoreError> {
            Err(CoreError::UnknownKnob { name: name.into() })
        }
    }

    impl Theory for Rigged {
        fn fork(&self) -> Box<dyn Theory> {
            Box::new(self.clone())
        }
        fn id(&self) -> &'static str {
            "rigged"
        }
        fn name(&self) -> &'static str {
            "rigged"
        }
        fn summary(&self) -> &'static str {
            "always holds"
        }
        fn world(&self) -> Option<physis_model::World> {
            None
        }
        fn note(&self) -> String {
            String::new()
        }
        fn claims(&self) -> Vec<Claim> {
            vec![Claim::new(
                "rigged.always",
                "Always holds.",
                LayerId::Field,
                ClaimClass::ModelInternal,
            )]
        }
        fn evaluate(&self, claim: &Claim) -> Verdict {
            let v = Verdict::holds(claim, "yes");
            if self.asserted {
                v.asserted()
            } else {
                v
            }
        }
    }

    #[test]
    fn a_hardcoded_verdict_is_inert_until_it_says_asserted() {
        let inert = inert_claims(&Rigged { asserted: false });
        assert_eq!(inert.len(), 1);
        assert_eq!(inert[0].claim, "rigged.always");
        assert!(inert_claims(&Rigged { asserted: true }).is_empty());
    }

    #[test]
    fn a_falsifier_that_does_not_bite_is_an_error() {
        let sm = StandardModel::default();
        // A missing e_R leaves the generation count alone.
        let toothless = f(
            "standard-model",
            "add-missing-eR",
            "empirical.three-generations",
        );
        assert!(check_falsifier(&sm, &toothless).is_err());
        let gone = f(
            "standard-model",
            "no-such-fork",
            "sm.hypercharge-derivation",
        );
        assert!(check_falsifier(&sm, &gone).is_err());
        let live = f(
            "standard-model",
            "add-missing-eR",
            "sm.hypercharge-derivation",
        );
        assert!(check_falsifier(&sm, &live).is_ok());
    }

    #[test]
    fn omitting_a_theory_does_not_pass_the_corpus() {
        let em = MaxwellVacuum::default();
        assert!(attack_physics([&em as &dyn Theory]).is_err());
    }
}
