//! One module per group of papers. Add a [`Check`](crate::Check) to a
//! module's `CHECKS` and list the module in [`all`].

pub mod gup;
pub mod oscillator;
pub mod regular;
pub mod spectrum;
pub mod thermo;

use crate::Check;

/// Every encoded check.
pub fn all() -> Vec<Check> {
    [
        gup::CHECKS,
        oscillator::CHECKS,
        thermo::CHECKS,
        regular::CHECKS,
        spectrum::CHECKS,
    ]
    .concat()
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
