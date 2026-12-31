//! Pairwise equilibrium fits and joint dissipation detection on a four-state ring.

use super::equilibrium::{equilibrium_fit, EquilibriumFit};
use super::{checked, ONE, ZERO};
use crate::Theory;
use physis_core::assumption::DomainOfValidity;
use physis_core::claim::{Claim, ClaimClass, Verdict};
use physis_core::error::CoreError;
use physis_core::id::LayerId;
use physis_core::knob::{KnobDomain, KnobSpec, KnobValue, Knobbed};
use physis_core::ParameterOrigin;
use physis_model::World;
use physis_numeric::Ratio;

const CLAIM: &str = "excursion.only-joint-detects";
const BEYOND: &str = "excursion.beyond-joint-bound";
const WEIGHTS: [KnobSpec; 3] = [
    weight("clockwise", "Weight of a clockwise jump from each site."),
    weight(
        "anticlockwise",
        "Weight of an anticlockwise jump from each site.",
    ),
    weight("opposite", "Weight of a jump to the opposite site."),
];

const fn weight(name: &'static str, doc: &'static str) -> KnobSpec {
    KnobSpec {
        name,
        doc,
        layer: LayerId::Statistical,
        origin: ParameterOrigin::Chosen,
        domain: KnobDomain::UInt { min: 1, max: 8 },
    }
}

/// Rate-one ring with one visible site and three hidden sites. Uniform
/// stationarity fixes the mean number of internal jumps per excursion at two.
#[derive(Clone)]
pub struct ExcursionRing {
    weights: [u64; 3],
}

impl Default for ExcursionRing {
    fn default() -> Self {
        Self { weights: [1; 3] }
    }
}

impl ExcursionRing {
    fn index(name: &str) -> Result<usize, CoreError> {
        WEIGHTS
            .iter()
            .position(|w| w.name == name)
            .ok_or_else(|| CoreError::UnknownKnob { name: name.into() })
    }

    /// Entropy production per excursion of this ring. Each of the four sites
    /// is visited once per excursion on average; opposite jumps balance.
    fn entropy(&self) -> f64 {
        let [a, b, c] = self.weights.map(|w| w as f64);
        4.0 * (a - b) / (a + b + c) * (a / b).ln()
    }

    fn observation(&self, claim: &str) -> (bool, String) {
        let [a, b, c] = self.weights.map(|w| Ratio::int(w.into()));
        let total = a + b + c;
        // Enumerate closed walks of length two and three from site zero.
        // With no self-jumps these are first returns and account for N=0,1.
        let q = (Ratio::int(2) * a * b + c.pow(2)) / total.pow(2);
        let m = ONE - q;
        let r = m - Ratio::int(3) * c * (a.pow(2) + b.pow(2)) / total.pow(3);
        let gap = (ONE + m).pow(2) - Ratio::int(5) * (ONE - r);
        let pairs_admit_equilibrium =
            m.pow(2) <= r && Ratio::int(3) * q >= ONE && Ratio::int(2) * r <= ONE;
        let summary = format!("P(N>=1)={m} P(N>=2)={r} E[N]=2 joint_gap={gap} each_pair_admits_equilibrium={pairs_admit_equilibrium}");
        if claim == BEYOND {
            let fit = equilibrium_fit(m, r, Ratio::int(2));
            let holds =
                pairs_admit_equilibrium && gap <= ZERO && fit == EquilibriumFit::PositiveFloor;
            (holds, format!("{summary} exact_triple={}", fit.as_str()))
        } else {
            (pairs_admit_equilibrium && gap > ZERO, summary)
        }
    }
}

impl Knobbed for ExcursionRing {
    fn specs(&self) -> &'static [KnobSpec] {
        &WEIGHTS
    }

    fn get(&self, name: &str) -> Result<KnobValue, CoreError> {
        Ok(KnobValue::UInt(self.weights[Self::index(name)?]))
    }

    fn set(&mut self, name: &str, value: KnobValue) -> Result<KnobValue, CoreError> {
        let index = Self::index(name)?;
        WEIGHTS[index].domain.check(name, &value)?;
        let KnobValue::UInt(w) = value else {
            unreachable!("validated against the weight domain")
        };
        Ok(KnobValue::UInt(std::mem::replace(
            &mut self.weights[index],
            w,
        )))
    }
}

impl Theory for ExcursionRing {
    fn id(&self) -> &'static str {
        "excursion-ring"
    }
    fn name(&self) -> &'static str {
        "Hidden-jump counter on a four-state ring"
    }
    fn summary(&self) -> &'static str {
        "Three count statistics and the conditions for pairwise reversible fits."
    }
    fn world(&self) -> Option<World> {
        None
    }
    fn note(&self) -> String {
        self.observation(CLAIM).1
    }
    fn fork(&self) -> Box<dyn Theory> {
        Box::new(self.clone())
    }

    fn statement_knobs(&self) -> Option<&'static [&'static str]> {
        Some(&[])
    }
    fn claims(&self) -> Vec<Claim> {
        let domain = DomainOfValidity::new(
            vec!["stationary reciprocal CTMC, one visible state, every physical jump counted".into()],
            vec!["four-state circulant generator with unit exit rates; competing fits may have any finite hidden order".into()],
            "Complete excursions. The joint test is (1+m)^2 > (1+2n)(1-r), with m=P(N>=1), r=P(N>=2), n=E[N].",
        );
        let old = Claim::new(CLAIM, "Every pair of count statistics admits equilibrium and the joint inequality forces positive entropy production.", LayerId::Statistical, ClaimClass::ModelInternal).with_domain(domain.clone());
        let new = Claim::new(BEYOND,
            "Every pair admits equilibrium and the joint inequality passes, yet the exact three-statistic test forces a positive entropy floor.",
            LayerId::Statistical, ClaimClass::ModelInternal).with_domain(domain);
        vec![old, new]
    }

    fn evaluate(&self, claim: &Claim) -> Verdict {
        if !matches!(claim.id_str(), CLAIM | BEYOND) {
            return Verdict::inapplicable(claim, "claim outside the excursion ring");
        }
        let (holds, summary) = self.observation(claim.id_str());
        // Both claims say the counts force dissipation, so a ring in detailed
        // balance can never satisfy them.
        let entropy = self.entropy();
        checked(
            claim,
            holds,
            !holds || entropy > 0.0,
            format!("{summary} entropy/excursion~{entropy:.8}"),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entropy_matches_the_sum_over_directed_edges() {
        for weights in [[1, 1, 1], [1, 3, 1], [5, 2, 4], [8, 1, 3]] {
            let total: u64 = weights.iter().sum();
            // Jump by 1, 3 or 2 sites; visits to each site are one per excursion.
            let p = [0, weights[0], weights[2], weights[1]].map(|w| w as f64 / total as f64);
            let mut sum = 0.0;
            for i in 0..4_usize {
                for j in 0..4_usize {
                    if i != j {
                        let (out, back) = (p[(j + 4 - i) % 4], p[(i + 4 - j) % 4]);
                        sum += out * (out / back).ln();
                    }
                }
            }
            assert!((sum - ExcursionRing { weights }.entropy()).abs() < 1e-12);
        }
    }
}
