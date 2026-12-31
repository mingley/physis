//! Falsification checks on located claims in physics papers.
//!
//! A [`Check`] quotes one claim, says where it is, and carries a function
//! that recomputes it. The function returns a [`Trial`], never an
//! [`Outcome`]: [`judge`] derives the outcome. Two guards stand between a
//! disagreement and the word "refuted":
//!
//! - **Fidelity.** Where the paper prints something that does not depend on
//!   the claim, the encoding must reproduce it first. If it cannot, the
//!   outcome is [`Outcome::EncodingDiffers`], whatever the claim check said.
//! - **Control.** The same test runs on a deliberately altered input, and
//!   its answer must flip. A test that cannot tell the two apart decides
//!   nothing, so the outcome is [`Outcome::Undecided`].
//!
//! `Refuted` is about the quoted sentence under the paper's own stated
//! equations. It is not a verdict on the paper or its authors, and nothing
//! here mints a receipt or raises an assurance axis.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod papers;
pub mod tools;

/// A paper, at the version that was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Paper {
    /// arXiv identifier with the version read, such as `1110.2999v5`.
    pub arxiv: &'static str,
    /// Title.
    pub title: &'static str,
    /// Journal or DOI when known, otherwise `preprint`.
    pub published: &'static str,
    /// Why it was selected.
    pub why: &'static str,
}

/// How the decisive comparison was made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Basis {
    /// Exact rational arithmetic.
    Exact,
    /// `f64` with a stated tolerance. Not a certified enclosure.
    Numeric,
}

/// What one run of a check observed.
#[derive(Clone, Debug)]
pub struct Trial {
    /// Whether the encoding reproduces something the paper prints that does
    /// not depend on the claim. `None` when the paper offers nothing.
    pub fidelity: Option<bool>,
    /// Whether the claim held. `None` when the computation could not tell.
    pub holds: Option<bool>,
    /// The same test applied to the altered input.
    pub control: Option<bool>,
    /// The numbers.
    pub detail: String,
}

/// Outcome of a check, derived by [`judge`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The claim held and the control failed.
    Survived,
    /// The claim failed under the paper's own equations and the control held.
    Refuted,
    /// The encoding does not reproduce the paper, so it cannot judge it.
    EncodingDiffers,
    /// The computation or its control did not discriminate.
    Undecided,
}

impl Outcome {
    /// Stable lower-case name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Outcome::Survived => "survived",
            Outcome::Refuted => "refuted",
            Outcome::EncodingDiffers => "encoding-differs",
            Outcome::Undecided => "undecided",
        }
    }
}

/// Derive the outcome of a trial.
pub fn judge(trial: &Trial) -> Outcome {
    if trial.fidelity == Some(false) {
        return Outcome::EncodingDiffers;
    }
    match (trial.holds, trial.control) {
        (Some(true), Some(false)) => Outcome::Survived,
        (Some(false), Some(true)) => Outcome::Refuted,
        _ => Outcome::Undecided,
    }
}

/// One located claim and the test of it.
#[derive(Clone, Copy)]
pub struct Check {
    /// Stable identifier.
    pub id: &'static str,
    /// Paper.
    pub paper: Paper,
    /// Section, equation or table.
    pub locator: &'static str,
    /// The claim in the paper's words. Mathematics is transliterated.
    pub quote: &'static str,
    /// What is recomputed, and what the control changes.
    pub method: &'static str,
    /// Exact or numeric.
    pub basis: Basis,
    /// What the outcome does not say.
    pub scope: &'static str,
    /// The test.
    pub run: fn() -> Trial,
}

/// Render every check as Markdown.
pub fn report(checks: &[Check]) -> String {
    let rows: Vec<(Check, Trial)> = checks.iter().map(|c| (*c, (c.run)())).collect();
    let mut out = String::from("| Check | Paper | Outcome | Basis |\n|---|---|---|---|\n");
    for (c, t) in &rows {
        out += &format!(
            "| `{}` | [{}](https://arxiv.org/abs/{}) | {} | {:?} |\n",
            c.id,
            c.paper.arxiv,
            c.paper.arxiv,
            judge(t).as_str(),
            c.basis
        );
    }
    for (c, t) in &rows {
        out += &format!(
            "\n## {}\n\n*{}*, {} ({}).\n\n> {}\n\n- Outcome: **{}** ({:?})\n- Method: {}\n- Result: {}\n- Scope: {}\n",
            c.id,
            c.paper.title,
            c.locator,
            c.paper.published,
            c.quote,
            judge(t).as_str(),
            c.basis,
            c.method,
            t.detail,
            c.scope
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trial(fidelity: Option<bool>, holds: Option<bool>, control: Option<bool>) -> Outcome {
        judge(&Trial {
            fidelity,
            holds,
            control,
            detail: String::new(),
        })
    }

    #[test]
    fn a_failed_reproduction_never_refutes() {
        assert_eq!(
            trial(Some(false), Some(false), Some(true)),
            Outcome::EncodingDiffers
        );
    }

    #[test]
    fn a_control_that_does_not_flip_decides_nothing() {
        assert_eq!(
            trial(Some(true), Some(false), Some(false)),
            Outcome::Undecided
        );
        assert_eq!(trial(None, Some(true), Some(true)), Outcome::Undecided);
        assert_eq!(trial(None, None, Some(true)), Outcome::Undecided);
    }
}
