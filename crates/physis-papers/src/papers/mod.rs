//! One module per group of papers. Add a [`Check`](crate::Check) to a
//! module's `CHECKS` and list the module in [`all`].

pub mod factorised;
pub mod gup;
pub mod horizons;
pub mod momentum;
pub mod oscillator;
pub mod regular;
pub mod spectrum;
pub mod tables;
pub mod thermo;

use crate::Check;

/// The first batch.
pub fn batch_1() -> Vec<Check> {
    [
        gup::CHECKS,
        oscillator::CHECKS,
        thermo::CHECKS,
        regular::CHECKS,
        spectrum::CHECKS,
    ]
    .concat()
}

/// The second batch: papers that build on, or sit next to, the refuted
/// oscillator bound of the first.
pub fn batch_2() -> Vec<Check> {
    [
        momentum::CHECKS,
        horizons::CHECKS,
        factorised::CHECKS,
        tables::CHECKS,
    ]
    .concat()
}

/// Every encoded check.
pub fn all() -> Vec<Check> {
    [batch_1(), batch_2()].concat()
}

#[cfg(test)]
mod tests {
    use super::all;
    use crate::{judge, Outcome};

    /// The recorded outcomes. A change here is a change of finding.
    #[test]
    fn outcomes_are_as_recorded() {
        use Outcome::*;
        let expected = [
            ("gup.oscillator-energy-bounded", Refuted),
            ("gup.black-hole-mass-bounded", Refuted),
            ("gup.black-hole-action-integral", Refuted),
            ("pdm.level-formula", Refuted),
            ("pdm.partition-function", Refuted),
            ("pdm.entropy-and-heat-fall-with-alpha", Survived),
            ("gup-shadow.heat-capacity", Refuted),
            ("gup-shadow.hawking-limit", Refuted),
            ("gup-shadow.lifetime-table", Survived),
            ("gup-shadow.eht-bounds-alpha", Refuted),
            ("egb.correction-vanishes-without-gauss-bonnet", Refuted),
            ("gevag.zero-temperature-at-minimum-mass", Survived),
            ("simpson-visser.first-law-entropy", Survived),
            ("dark-matter-hole.shadow-table", Survived),
            ("dark-matter-hole.emission-suppressed", Refuted),
            ("phantom-dbi.null-and-timelike-orbits", Survived),
            ("quasi-topological.disk-tables", Survived),
            ("recognition.alpha-and-muon", Survived),
            ("recognition.tau-row", Undecided),
            ("deformed.power-law-energy-bounded", Refuted),
            ("deformed.square-root-energy-bounded", Refuted),
            ("deformed.linear-algebra-terminates", Survived),
            ("maxmom.oscillator-spectrum-finite", Refuted),
            ("maxmom.heat-capacity-peak", Refuted),
            ("maxmom.evaporation-never-ends", Survived),
            ("maxmom.entropy", Survived),
            ("curved.momentum-bounded", Refuted),
            ("curved.position-states-finite-energy", Refuted),
            ("dsr.minimal-length", Refuted),
            ("dsr.oscillator-levels", Refuted),
            ("hydrogen.table-1", Survived),
            ("ideal-gas.entropy-correction", Refuted),
            ("ideal-gas.hydrogen-bound", Refuted),
            ("rn-quantum.stress-tensor", Survived),
            ("rn-quantum.photon-sphere-shift", Refuted),
            ("rn-quantum.heat-capacity-finite", Refuted),
            ("sds-quantum.log-coefficient", Refuted),
            ("higher-order.heat-capacity", Refuted),
            ("higher-order.entropy", Survived),
            ("egup.critical-radius", Refuted),
            ("remnant.radius-allowed", Refuted),
            ("extended-momentum.linear-spectrum", Refuted),
            ("extended-momentum.quadratic-spectrum", Refuted),
            ("dunkl.square-hermitian", Survived),
            ("dunkl.oscillator-spectrum", Survived),
            ("loop.orbit-tables", Survived),
            ("loop.critical-curves", Survived),
            ("loop.weakest-bound", Refuted),
            ("loop.correction-grows-with-s", Refuted),
            ("dyonic.orbit-tables", Survived),
            ("dyonic.nled-shrinks-isco", Refuted),
            ("king.horizon-and-photon-sphere", Survived),
        ];
        let checks = all();
        assert_eq!(checks.len(), expected.len());
        for (check, (id, outcome)) in checks.iter().zip(expected) {
            let trial = (check.run)();
            assert_eq!(check.id, id);
            assert_eq!(judge(&trial), outcome, "{id}: {trial:?}");
        }
    }
}
