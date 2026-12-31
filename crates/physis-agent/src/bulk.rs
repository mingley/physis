//! Sweep a large knob grid in one process and keep only what moved.
//!
//! [`crate::conditions`] retains every row of a small grid. This engine
//! streams grids of up to [`MAX_POINTS`] points across the machine's cores.
//! For each claim it retains a count per observed state and the first grid
//! point at which that state differs from the live baseline.
//!
//! Three things keep the fast path honest:
//!
//! - Every point runs on a fresh fork whose knobs are all read back.
//! - A verdict counts only where the claim is the baseline's exact
//!   statement. Claims are rebuilt at every point unless the theory lists
//!   the knobs its statements depend on ([`Theory::statement_knobs`]). That
//!   list is checked against a rebuild at the start of every worker chunk.
//! - Every retained counterexample is evaluated again through
//!   [`Theory::evaluate_all`] and [`diff_verdicts`]. A disagreement fails
//!   the whole sweep.
//!
//! The report is a pure function of the lab state and the request: it does
//! not depend on the number of threads. Nothing here writes the journal,
//! turns a live knob, or moves a trust tier. A grid with no counterexample
//! is a finite set of evaluator runs, not a proof over the domain.

use std::collections::btree_map::Entry;
use std::collections::BTreeMap;
use std::ops::Range;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use physis_core::assurance::{ClaimClass, DerivationAssurance, EmpiricalStatus};
use physis_core::claim::{Claim, Verdict, VerdictKind};
use physis_core::judgment::Judgment;
use physis_core::knob::{KnobDomain, KnobSpec, KnobValue};
use physis_theory::critique::diff_verdicts;
use physis_theory::{Theory, VerdictDiff};
use serde::{Deserialize, Serialize};

/// Largest grid, counted once per encoding.
pub const MAX_POINTS: u64 = 100_000_000;
/// Most values on one axis.
pub const MAX_AXIS_VALUES: u64 = 1_000_000;
/// Most points a worker takes at a time.
const MAX_CHUNK: u64 = 1024;

/// One knob and the values to try.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BulkAxis {
    /// A knob of the selected theory.
    pub knob: String,
    /// `v1,v2,...`, `lo..hi` (integers), `lo..hi/n` (n evenly spaced
    /// floats, endpoints included), `log:lo..hi/n` (evenly spaced in the
    /// logarithm) or `all` (bool, choice, integer range).
    pub values: String,
}

/// An axis as it was run.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AxisReport {
    /// Knob name.
    pub knob: String,
    /// Parameter origin. Moving a measured or derived input is a
    /// counterfactual, not a fit.
    pub origin: &'static str,
    /// Values tried.
    pub values: u64,
}

/// How often one claim landed in one state.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StateCount {
    /// Verdict kind.
    pub kind: VerdictKind,
    /// Claim class the evaluator assigned to the verdict.
    pub class: ClaimClass,
    /// Derivation assurance.
    pub derivation: DerivationAssurance,
    /// Empirical status.
    pub empirical: EmpiricalStatus,
    /// Judgment projected from the evaluator, without any receipt.
    pub judgment: String,
    /// True when these verdicts carry an exact Gaussian NLL.
    pub has_nll: bool,
    /// Grid points in this state.
    pub points: u64,
    /// Points here that differ from the live baseline on a scientific axis.
    pub changed: u64,
    /// The changed point with the lowest grid index, re-evaluated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counterexample: Option<Counterexample>,
}

/// A grid point that reproduced its change through the ordinary evaluator.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Counterexample {
    /// Every swept knob, including those at their baseline value.
    pub knobs: BTreeMap<String, KnobValue>,
    /// The same diff `set` would report for these knobs together.
    pub diff: VerdictDiff,
    /// The evaluator's reason.
    pub summary: String,
}

/// Tally for one claim on one encoding.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ClaimTally {
    /// Claim slug.
    pub claim: String,
    /// Identity shared by every counted point.
    pub statement_hash: String,
    /// Points where this slug names another statement, so not compared.
    pub different_statement: u64,
    /// States in order of first appearance on the grid.
    pub states: Vec<StateCount>,
}

/// The grid evaluated on one encoding.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EncodingReport {
    /// `baseline`, or a structural-mutation label.
    pub encoding: String,
    /// Points evaluated.
    pub evaluated: u64,
    /// Points refused by a setter or by knob drift.
    pub rejected: u64,
    /// Reason for the refused point with the lowest grid index.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_rejection: Option<String>,
    /// Per-claim tallies.
    pub claims: Vec<ClaimTally>,
}

/// Result of a bulk sweep.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BulkReport {
    /// Theory id.
    pub theory: String,
    /// Axes; the first varies fastest.
    pub axes: Vec<AxisReport>,
    /// Points per encoding.
    pub points: u64,
    /// The live encoding, then any requested structural mutations.
    pub encodings: Vec<EncodingReport>,
}

impl BulkReport {
    pub(crate) fn render(&self) -> String {
        let axes: Vec<_> = self
            .axes
            .iter()
            .map(|a| format!("{}[{}, {}]", a.knob, a.values, a.origin))
            .collect();
        let mut text = format!(
            "bulk {}  points={}  axes: {}\n",
            self.theory,
            self.points,
            axes.join(" ")
        );
        for e in &self.encodings {
            text.push_str(&format!(
                "encoding {}  evaluated={} rejected={}\n",
                e.encoding, e.evaluated, e.rejected
            ));
            if let Some(reason) = &e.first_rejection {
                text.push_str(&format!("  first rejection: {reason}\n"));
            }
            for c in e.claims.iter().filter(|c| c.different_statement > 0) {
                text.push_str(&format!(
                    "  {}  not compared at {} points: different statement\n",
                    c.claim, c.different_statement
                ));
            }
            let (moved, still): (Vec<_>, Vec<_>) = e
                .claims
                .iter()
                .partition(|c| c.states.iter().any(|s| s.changed > 0));
            for c in moved {
                text.push_str(&format!("  {}\n", c.claim));
                for s in &c.states {
                    text.push_str(&format!(
                        "    {} / {} / {} / {}  points={} changed={}\n",
                        s.kind.as_str(),
                        s.derivation.as_str(),
                        s.empirical.as_str(),
                        s.judgment,
                        s.points,
                        s.changed
                    ));
                    if let Some(x) = &s.counterexample {
                        let knobs: Vec<_> = x
                            .knobs
                            .iter()
                            .map(|(k, v)| format!("{k}={}", v.display()))
                            .collect();
                        text.push_str(&format!("      at {}: {}\n", knobs.join(" "), x.summary));
                    }
                }
            }
            if !still.is_empty() {
                text.push_str(&format!("  unchanged on this grid: {}\n", still.len()));
            }
        }
        text
    }
}

/// Everything about a verdict that [`diff_verdicts`] compares, except the
/// NLL digits. These fields determine the projected judgment label.
#[derive(Clone, Copy, PartialEq, Eq)]
struct StateKey {
    kind: VerdictKind,
    class: ClaimClass,
    derivation: DerivationAssurance,
    empirical: EmpiricalStatus,
    has_nll: bool,
}

impl StateKey {
    fn of(v: &Verdict) -> Self {
        Self {
            kind: v.kind,
            class: v.class,
            derivation: v.derivation(),
            empirical: v.empirical(),
            has_nll: v.statistical_nll().is_some(),
        }
    }

    fn judgment(&self) -> String {
        Judgment::from_lab(
            self.class,
            self.kind,
            self.empirical,
            self.derivation,
            false,
            None,
            None,
            self.has_nll.then_some(""),
        )
        .label()
    }

    /// The comparison of `diff_verdicts`, which sees the class only through
    /// the judgment.
    fn moved_from(&self, base: &Self) -> bool {
        self != base
            && (self.kind != base.kind
                || self.derivation != base.derivation
                || self.empirical != base.empirical
                || self.has_nll != base.has_nll
                || self.judgment() != base.judgment())
    }
}

struct Tally {
    key: StateKey,
    moved: bool,
    points: u64,
    changed: u64,
    first: u64,
    first_changed: Option<u64>,
}

fn min_index(a: Option<u64>, b: Option<u64>) -> Option<u64> {
    a.into_iter().chain(b).min()
}

/// Counts are sums and indices are minima, so merge order is irrelevant.
#[derive(Default)]
struct Partial {
    evaluated: u64,
    rejected: u64,
    first_rejection: Option<(u64, String)>,
    claims: Vec<Vec<Tally>>,
    different: Vec<u64>,
}

impl Partial {
    fn new(claims: usize) -> Self {
        Self {
            claims: (0..claims).map(|_| Vec::new()).collect(),
            different: vec![0; claims],
            ..Self::default()
        }
    }

    fn reject(&mut self, index: u64, reason: String) {
        self.rejected += 1;
        if self.first_rejection.as_ref().is_none_or(|r| index < r.0) {
            self.first_rejection = Some((index, reason));
        }
    }

    fn count(&mut self, claim: usize, index: u64, verdict: &Verdict, base: &Reference) {
        let key = StateKey::of(verdict);
        let tallies = &mut self.claims[claim];
        let slot = match tallies.iter().position(|t| t.key == key) {
            Some(slot) => slot,
            None => {
                tallies.push(Tally {
                    key,
                    moved: key.moved_from(&base.key),
                    points: 0,
                    changed: 0,
                    first: index,
                    first_changed: None,
                });
                tallies.len() - 1
            }
        };
        let t = &mut tallies[slot];
        t.points += 1;
        t.first = t.first.min(index);
        if t.moved || verdict.statistical_nll() != base.verdict.statistical_nll() {
            t.changed += 1;
            t.first_changed = min_index(t.first_changed, Some(index));
        }
    }

    fn merge(&mut self, other: Self) {
        self.evaluated += other.evaluated;
        self.rejected += other.rejected;
        if let Some((index, reason)) = other.first_rejection {
            if self.first_rejection.as_ref().is_none_or(|r| index < r.0) {
                self.first_rejection = Some((index, reason));
            }
        }
        for (mine, theirs) in self.different.iter_mut().zip(other.different) {
            *mine += theirs;
        }
        for (mine, theirs) in self.claims.iter_mut().zip(other.claims) {
            for t in theirs {
                match mine.iter_mut().find(|m| m.key == t.key) {
                    Some(m) => {
                        m.points += t.points;
                        m.changed += t.changed;
                        m.first = m.first.min(t.first);
                        m.first_changed = min_index(m.first_changed, t.first_changed);
                    }
                    None => mine.push(t),
                }
            }
        }
    }
}

/// A claim with its live baseline verdict.
struct Reference {
    claim: Claim,
    verdict: Verdict,
    key: StateKey,
}

struct Axis {
    spec: &'static KnobSpec,
    values: Vec<KnobValue>,
}

struct Grid {
    axes: Vec<Axis>,
    /// Live value of every knob, with the axis that replaces it if any.
    knobs: Vec<(&'static str, KnobValue, Option<usize>)>,
    points: u64,
}

impl Grid {
    fn digits(&self, mut index: u64, digits: &mut Vec<usize>) {
        digits.clear();
        for axis in &self.axes {
            let n = axis.values.len() as u64;
            digits.push((index % n) as usize);
            index /= n;
        }
    }

    fn assignment(&self, index: u64) -> BTreeMap<String, KnobValue> {
        let mut digits = Vec::new();
        self.digits(index, &mut digits);
        self.axes
            .iter()
            .zip(digits)
            .map(|(a, d)| (a.spec.name.to_string(), a.values[d].clone()))
            .collect()
    }

    fn describe(&self, index: u64) -> String {
        self.assignment(index)
            .iter()
            .map(|(k, v)| format!("{k}={}", v.display()))
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// A fresh fork at one point, or why the point is not reachable.
    fn fork(&self, theory: &dyn Theory, digits: &[usize]) -> Result<Box<dyn Theory>, String> {
        let mut fork = theory.fork();
        for (axis, &d) in self.axes.iter().zip(digits) {
            fork.set(axis.spec.name, axis.values[d].clone())
                .map_err(|e| e.to_string())?;
        }
        for (name, live, axis) in &self.knobs {
            let want = axis.map_or(live, |a| &self.axes[a].values[digits[a]]);
            if &fork.get(name).map_err(|e| e.to_string())? != want {
                return Err(format!("knob '{name}' drifted on the fork"));
            }
        }
        Ok(fork)
    }
}

/// Expand one axis. Malformed or out-of-domain input is an error, never a
/// silently shorter axis.
fn axis_values(spec: &KnobSpec, raw: &str) -> Result<Vec<KnobValue>, String> {
    let name = spec.name;
    let too_long = || format!("'{name}' exceeds {MAX_AXIS_VALUES} values");
    let parse = |token: &str| -> Result<KnobValue, String> {
        let v = KnobValue::parse_in_domain(token.trim(), &spec.domain)
            .map_err(|e| format!("{name}: {e}"))?;
        spec.domain.check(name, &v).map_err(|e| e.to_string())?;
        Ok(v)
    };
    let (raw, log) = match raw.trim().strip_prefix("log:") {
        Some(rest) => (rest, true),
        None => (raw, false),
    };
    let (lo, hi, count) = match (raw.trim(), &spec.domain) {
        ("all", KnobDomain::Bool) => {
            return Ok(vec![KnobValue::Bool(false), KnobValue::Bool(true)]);
        }
        ("all", KnobDomain::Choice(options)) => {
            return Ok(options
                .iter()
                .map(|o| KnobValue::Choice((*o).into()))
                .collect());
        }
        ("all", KnobDomain::Int { min, max }) => (KnobValue::Int(*min), KnobValue::Int(*max), None),
        ("all", KnobDomain::UInt { min, max }) => {
            (KnobValue::UInt(*min), KnobValue::UInt(*max), None)
        }
        ("all", KnobDomain::Float { .. }) => {
            return Err(format!("{name}: 'all' needs a discrete knob; use lo..hi/n"));
        }
        (raw, _) => match raw.split_once("..") {
            Some((lo, rest)) => match rest.split_once('/') {
                Some((hi, n)) => {
                    let n: u64 = n
                        .trim()
                        .parse()
                        .map_err(|_| format!("{name}: '{n}' is not a count"))?;
                    (parse(lo)?, parse(hi)?, Some(n))
                }
                None => (parse(lo)?, parse(rest)?, None),
            },
            None if log => return Err(format!("{name}: 'log:' needs lo..hi/n")),
            None => {
                let mut values = Vec::new();
                for token in raw.split(',') {
                    let v = parse(token)?;
                    if !values.contains(&v) {
                        values.push(v);
                    }
                }
                return Ok(values);
            }
        },
    };
    let values: Vec<KnobValue> = match (lo, hi, count) {
        (KnobValue::Int(a), KnobValue::Int(b), None) if a <= b && !log => {
            if b.abs_diff(a) >= MAX_AXIS_VALUES {
                return Err(too_long());
            }
            (a..=b).map(KnobValue::Int).collect()
        }
        (KnobValue::UInt(a), KnobValue::UInt(b), None) if a <= b && !log => {
            if b - a >= MAX_AXIS_VALUES {
                return Err(too_long());
            }
            (a..=b).map(KnobValue::UInt).collect()
        }
        (KnobValue::Float(a), KnobValue::Float(b), Some(n))
            if a < b && n >= 2 && (!log || a > 0.0) =>
        {
            if n > MAX_AXIS_VALUES {
                return Err(too_long());
            }
            let last = n - 1;
            (0..n)
                .map(|i| {
                    let t = i as f64 / last as f64;
                    // Weighted ends keep the endpoints exact and cannot overflow.
                    let mix = |a: f64, b: f64| a * (1.0 - t) + b * t;
                    let x = match i {
                        0 => a,
                        _ if i == last => b,
                        _ if log => mix(a.ln(), b.ln()).exp(),
                        _ => mix(a, b),
                    };
                    KnobValue::Float(x.clamp(a, b))
                })
                .collect()
        }
        _ => {
            return Err(format!(
                "{name}: '{raw}' is not a range; use lo..hi for integers, lo..hi/n (n >= 2) for floats, log: only above 0"
            ));
        }
    };
    Ok(values)
}

fn build_grid(theory: &dyn Theory, axes: &[BulkAxis]) -> Result<Grid, String> {
    if axes.is_empty() {
        return Err("provide at least one knob and its values".into());
    }
    let mut built: Vec<Axis> = Vec::new();
    let mut points = 1_u64;
    for axis in axes {
        let spec = theory.spec(&axis.knob).map_err(|e| e.to_string())?;
        if built.iter().any(|a| a.spec.name == spec.name) {
            return Err(format!("duplicate axis '{}'", spec.name));
        }
        let values = axis_values(spec, &axis.values)?;
        points = points
            .checked_mul(values.len() as u64)
            .filter(|p| *p <= MAX_POINTS)
            .ok_or_else(|| format!("grid exceeds {MAX_POINTS} points"))?;
        built.push(Axis { spec, values });
    }
    let mut knobs = Vec::new();
    for spec in theory.specs() {
        let live = theory.get(spec.name).map_err(|e| e.to_string())?;
        let axis = built.iter().position(|a| a.spec.name == spec.name);
        knobs.push((spec.name, live, axis));
    }
    Ok(Grid {
        axes: built,
        knobs,
        points,
    })
}

/// Live claims per setting of the knobs that statements depend on, and
/// which reference claims are among them.
struct Statements {
    /// Axes that can change a statement; `None` when the theory cannot say.
    axes: Option<Vec<usize>>,
    known: BTreeMap<Vec<usize>, (Vec<Claim>, Vec<bool>)>,
}

impl Statements {
    fn new(theory: &dyn Theory, grid: &Grid, refs: &[Reference]) -> Self {
        let axes: Option<Vec<usize>> = theory.statement_knobs().map(|knobs| {
            (0..grid.axes.len())
                .filter(|&a| knobs.contains(&grid.axes[a].spec.name))
                .collect()
        });
        let mut known = BTreeMap::new();
        if axes.as_ref().is_some_and(Vec::is_empty) {
            // No axis should matter, so the live claims are the prediction.
            known.insert(Vec::new(), Self::compare(theory, refs));
        }
        Self { axes, known }
    }

    fn compare(theory: &dyn Theory, refs: &[Reference]) -> (Vec<Claim>, Vec<bool>) {
        let live = theory.claims();
        let same = refs.iter().map(|r| live.contains(&r.claim)).collect();
        (live, same)
    }

    /// `recheck` rebuilds the claims even when the answer is known.
    fn same(
        &mut self,
        fork: &dyn Theory,
        refs: &[Reference],
        digits: &[usize],
        recheck: bool,
    ) -> Result<&[bool], String> {
        let Some(axes) = &self.axes else {
            let slot = self.known.entry(Vec::new()).or_default();
            *slot = Self::compare(fork, refs);
            return Ok(&slot.1);
        };
        let key = axes.iter().map(|&a| digits[a]).collect();
        match self.known.entry(key) {
            Entry::Vacant(slot) => Ok(&slot.insert(Self::compare(fork, refs)).1),
            Entry::Occupied(slot) => {
                if recheck && slot.get().0 != fork.claims() {
                    return Err("a statement moved with a knob missing from statement_knobs".into());
                }
                Ok(&slot.into_mut().1)
            }
        }
    }
}

fn run_chunk(
    theory: &dyn Theory,
    grid: &Grid,
    refs: &[Reference],
    range: Range<u64>,
    statements: &mut Statements,
    out: &mut Partial,
) -> Result<(), String> {
    let mut digits = Vec::with_capacity(grid.axes.len());
    let mut recheck = true;
    for index in range {
        grid.digits(index, &mut digits);
        let fork = match grid.fork(theory, &digits) {
            Ok(fork) => fork,
            Err(reason) => {
                out.reject(index, format!("{}: {reason}", grid.describe(index)));
                continue;
            }
        };
        let same = statements
            .same(fork.as_ref(), refs, &digits, recheck)
            .map_err(|e| format!("{}: {e}", grid.describe(index)))?;
        recheck = false;
        for (i, r) in refs.iter().enumerate() {
            if same[i] {
                out.count(i, index, &fork.evaluate(&r.claim), r);
            } else {
                out.different[i] += 1;
            }
        }
        out.evaluated += 1;
    }
    Ok(())
}

fn run_grid(
    theory: &dyn Theory,
    grid: &Grid,
    refs: &[Reference],
    threads: usize,
) -> Result<Partial, String> {
    let chunk = (grid.points / (threads as u64 * 16)).clamp(1, MAX_CHUNK);
    let next = AtomicU64::new(0);
    let stop = AtomicBool::new(false);
    let work = || -> Result<Partial, (u64, String)> {
        let mut out = Partial::new(refs.len());
        let mut statements = Statements::new(theory, grid, refs);
        while !stop.load(Ordering::Relaxed) {
            let start = next.fetch_add(chunk, Ordering::Relaxed);
            if start >= grid.points {
                break;
            }
            let range = start..(start + chunk).min(grid.points);
            // An evaluator that panics on a legal knob setting is a finding.
            let ran = catch_unwind(AssertUnwindSafe(|| {
                run_chunk(theory, grid, refs, range.clone(), &mut statements, &mut out)
            }))
            .unwrap_or_else(|_| {
                Err(format!(
                    "evaluator panicked between {} and {}",
                    grid.describe(range.start),
                    grid.describe(range.end - 1)
                ))
            });
            if let Err(e) = ran {
                stop.store(true, Ordering::Relaxed);
                return Err((start, e));
            }
        }
        Ok(out)
    };
    let results: Vec<_> = if threads <= 1 {
        vec![work()]
    } else {
        std::thread::scope(|s| {
            let workers: Vec<_> = (0..threads).map(|_| s.spawn(work)).collect();
            workers
                .into_iter()
                .map(|w| {
                    w.join()
                        .unwrap_or_else(|_| Err((0, "worker panicked".into())))
                })
                .collect()
        })
    };
    let mut total = Partial::new(refs.len());
    let mut failure: Option<(u64, String)> = None;
    for r in results {
        match r {
            Ok(p) => total.merge(p),
            Err(e) if failure.as_ref().is_none_or(|f| e.0 < f.0) => failure = Some(e),
            Err(_) => {}
        }
    }
    match failure {
        Some((_, e)) => Err(e),
        None => Ok(total),
    }
}

/// Reproduce one retained change through the ordinary evaluator.
fn confirm(
    theory: &dyn Theory,
    grid: &Grid,
    reference: &Reference,
    key: StateKey,
    index: u64,
) -> Result<Counterexample, String> {
    let id = reference.claim.id_str();
    let mut digits = Vec::new();
    grid.digits(index, &mut digits);
    let at = grid.describe(index);
    let live = grid.fork(theory, &digits)?.evaluate_all();
    let verdict = live
        .iter()
        .find(|(c, _)| c == &reference.claim)
        .map(|(_, v)| v)
        .ok_or_else(|| format!("'{id}' is a different statement at {at}"))?;
    let base = [(reference.claim.clone(), reference.verdict.clone())];
    let diff = diff_verdicts(&base, &live)
        .pop()
        .filter(|_| StateKey::of(verdict) == key)
        .ok_or_else(|| format!("'{id}' at {at} did not reproduce; sweep discarded"))?;
    Ok(Counterexample {
        knobs: grid.assignment(index),
        diff,
        summary: verdict.summary.clone(),
    })
}

fn run_encoding(
    label: String,
    theory: &dyn Theory,
    grid: &Grid,
    baseline: &[(Claim, Verdict)],
    threads: usize,
) -> Result<EncodingReport, String> {
    let refs: Vec<_> = baseline
        .iter()
        .map(|(claim, verdict)| Reference {
            claim: claim.clone(),
            verdict: verdict.clone(),
            key: StateKey::of(verdict),
        })
        .collect();
    let total = run_grid(theory, grid, &refs, threads)?;
    let mut claims = Vec::new();
    for ((r, mut tallies), different) in refs.iter().zip(total.claims).zip(total.different) {
        tallies.sort_by_key(|t| t.first);
        let mut states = Vec::new();
        for t in tallies {
            states.push(StateCount {
                kind: t.key.kind,
                class: t.key.class,
                derivation: t.key.derivation,
                empirical: t.key.empirical,
                judgment: t.key.judgment(),
                has_nll: t.key.has_nll,
                points: t.points,
                changed: t.changed,
                counterexample: t
                    .first_changed
                    .map(|index| confirm(theory, grid, r, t.key, index))
                    .transpose()?,
            });
        }
        claims.push(ClaimTally {
            claim: r.claim.id_str().to_string(),
            statement_hash: r.claim.statement_hash().to_hex(),
            different_statement: different,
            states,
        });
    }
    Ok(EncodingReport {
        encoding: label,
        evaluated: total.evaluated,
        rejected: total.rejected,
        first_rejection: total.first_rejection.map(|(_, reason)| reason),
        claims,
    })
}

/// Evaluate `claims` (all of them when empty) at every grid point, on the
/// live encoding and, with `variants`, on each structural mutation. Changes
/// are always relative to the live encoding at its live knobs.
pub fn bulk_sweep(
    theory: &dyn Theory,
    claims: &[String],
    axes: &[BulkAxis],
    variants: bool,
) -> Result<BulkReport, String> {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    bulk_sweep_on(theory, claims, axes, variants, threads)
}

/// [`bulk_sweep`] with an explicit thread count. The report is the same for
/// every count.
pub fn bulk_sweep_on(
    theory: &dyn Theory,
    claims: &[String],
    axes: &[BulkAxis],
    variants: bool,
    threads: usize,
) -> Result<BulkReport, String> {
    let grid = build_grid(theory, axes)?;
    let mut baseline = theory.evaluate_all();
    for id in claims {
        if !baseline.iter().any(|(c, _)| c.id_str() == id) {
            return Err(format!("unknown claim '{id}' on '{}'", theory.id()));
        }
    }
    if !claims.is_empty() {
        baseline.retain(|(c, _)| claims.iter().any(|id| c.id_str() == id));
    }
    let threads = threads
        .max(1)
        .min(usize::try_from(grid.points).unwrap_or(usize::MAX));
    let mut encodings = vec![run_encoding(
        "baseline".into(),
        theory,
        &grid,
        &baseline,
        threads,
    )?];
    if variants {
        for (label, mutant) in theory.structural_mutations() {
            encodings.push(run_encoding(
                label,
                mutant.as_ref(),
                &grid,
                &baseline,
                threads,
            )?);
        }
    }
    Ok(BulkReport {
        theory: theory.id().into(),
        axes: grid
            .axes
            .iter()
            .map(|a| AxisReport {
                knob: a.spec.name.into(),
                origin: a.spec.origin.as_str(),
                values: a.values.len() as u64,
            })
            .collect(),
        points: grid.points,
        encodings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::domain_probes;
    use crate::{Command, Lab, Response, Role};
    use physis_core::error::CoreError;
    use physis_core::knob::Knobbed;
    use physis_model::World;

    fn axis(knob: &str, values: &str) -> BulkAxis {
        BulkAxis {
            knob: knob.into(),
            values: values.into(),
        }
    }

    /// Up to three probes on as many knobs as fit in `limit` points.
    fn probe_axes(theory: &dyn Theory, limit: usize) -> Vec<BulkAxis> {
        let mut axes = Vec::new();
        let mut points = 1;
        for (spec, live) in theory.snapshot() {
            let mut tokens: Vec<String> = Vec::new();
            for v in domain_probes(&spec.domain, &live) {
                if !tokens.contains(&v.display()) && tokens.len() < 3 {
                    tokens.push(v.display());
                }
            }
            if points * tokens.len() <= limit {
                points *= tokens.len();
                axes.push(axis(spec.name, &tokens.join(",")));
            }
        }
        axes
    }

    type StateRow = (
        VerdictKind,
        ClaimClass,
        DerivationAssurance,
        EmpiricalStatus,
        String,
        bool,
    );

    /// The slow path: one fork, one `evaluate_all` and one `diff_verdicts`
    /// per point, sharing only the grid with the engine.
    fn assert_matches_reference(theory: &dyn Theory, axes: &[BulkAxis]) {
        let grid = build_grid(theory, axes).unwrap();
        let baseline = theory.evaluate_all();
        let report = bulk_sweep_on(theory, &[], axes, false, 3).unwrap();
        assert_eq!(report, bulk_sweep_on(theory, &[], axes, false, 1).unwrap());
        let got = &report.encodings[0];

        let mut rejected = 0;
        let mut different: BTreeMap<String, u64> = BTreeMap::new();
        // (points, changed, first changed knobs and diff) per claim and state
        type Cell = (u64, u64, Option<(BTreeMap<String, KnobValue>, VerdictDiff)>);
        let mut want: BTreeMap<String, Vec<(StateRow, Cell)>> = BTreeMap::new();
        for index in 0..grid.points {
            let knobs = grid.assignment(index);
            let mut fork = theory.fork();
            let set = axes
                .iter()
                .try_for_each(|a| fork.set(&a.knob, knobs[&a.knob].clone()).map(|_| ()));
            let drifted = theory
                .snapshot()
                .into_iter()
                .any(|(s, live)| fork.get(s.name).unwrap() != *knobs.get(s.name).unwrap_or(&live));
            if set.is_err() || drifted {
                rejected += 1;
                continue;
            }
            let after = fork.evaluate_all();
            let diffs = diff_verdicts(&baseline, &after);
            for (c, v) in &after {
                if !baseline.iter().any(|(b, _)| b == c) {
                    *different.entry(c.id_str().into()).or_default() += 1;
                    continue;
                }
                let label = Judgment::from_lab(
                    v.class,
                    v.kind,
                    v.empirical(),
                    v.derivation(),
                    false,
                    v.numeric_lo(),
                    v.numeric_hi(),
                    v.statistical_nll(),
                )
                .label();
                let nll = v.statistical_nll().is_some();
                let row = (v.kind, v.class, v.derivation(), v.empirical(), label, nll);
                let cells = want.entry(c.id_str().into()).or_default();
                let slot = cells.iter().position(|(r, _)| *r == row);
                let slot = slot.unwrap_or_else(|| {
                    cells.push((row, (0, 0, None)));
                    cells.len() - 1
                });
                let cell = &mut cells[slot].1;
                cell.0 += 1;
                if let Some(d) = diffs.iter().find(|d| d.claim == c.id_str()) {
                    cell.1 += 1;
                    cell.2.get_or_insert_with(|| (knobs.clone(), d.clone()));
                }
            }
        }
        assert_eq!(got.rejected, rejected, "{}", theory.id());
        assert_eq!(got.evaluated + got.rejected, grid.points);
        for tally in &got.claims {
            let moved = different.remove(&tally.claim).unwrap_or(0);
            assert_eq!(tally.different_statement, moved, "{}", tally.claim);
            let cells = want.remove(&tally.claim).unwrap_or_default();
            let rows: Vec<_> = tally
                .states
                .iter()
                .map(|s| {
                    let label = s.judgment.clone();
                    let row = (s.kind, s.class, s.derivation, s.empirical, label, s.has_nll);
                    let first = s
                        .counterexample
                        .as_ref()
                        .map(|x| (x.knobs.clone(), x.diff.clone()));
                    (row, (s.points, s.changed, first))
                })
                .collect();
            assert_eq!(rows, cells, "{} {}", theory.id(), tally.claim);
        }
        assert!(want.is_empty());
    }

    #[test]
    fn every_theory_and_mutant_agrees_with_the_ordinary_evaluator() {
        let lab = Lab::standard();
        let mut swept = 0;
        for id in lab.theory_ids() {
            let theory = lab.theory(&id).unwrap();
            let axes = probe_axes(theory, 60);
            if axes.is_empty() {
                continue;
            }
            assert_matches_reference(theory, &axes);
            for (_, mutant) in theory.structural_mutations() {
                assert_matches_reference(mutant.as_ref(), &axes);
            }
            swept += 1;
        }
        assert!(swept >= 30, "only {swept} theories expose knobs");
    }

    #[test]
    fn statement_knobs_lists_every_knob_that_moves_a_statement() {
        let lab = Lab::standard();
        for id in lab.theory_ids() {
            let theory = lab.theory(&id).unwrap();
            let listed = theory
                .statement_knobs()
                .expect("built-in theories list them");
            assert!(listed.iter().all(|k| theory.spec(k).is_ok()), "{id}");
            // From every listed setting, no unlisted knob moves a claim.
            let mut starts = vec![theory.fork()];
            for k in listed {
                let spec = theory.spec(k).unwrap();
                for v in domain_probes(&spec.domain, &theory.get(k).unwrap()) {
                    let mut fork = theory.fork();
                    fork.set(k, v).unwrap();
                    starts.push(fork);
                }
            }
            for start in starts {
                let live = start.claims();
                for (spec, value) in start.snapshot() {
                    for probe in domain_probes(&spec.domain, &value) {
                        let mut fork = start.fork();
                        if !listed.contains(&spec.name) && fork.set(spec.name, probe).is_ok() {
                            assert!(fork.claims() == live, "{id} {}", spec.name);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_verdict_on_another_statement_is_not_counted() {
        let lab = Lab::standard();
        let theory = lab.theory("type-iib").unwrap();
        let claim = "consistency.anomaly-cancellation";
        let axes = [axis("kind", "type-iib,heterotic-e8e8,type-iia")];
        let report = bulk_sweep(theory, &[claim.into()], &axes, false).unwrap();
        let tally = &report.encodings[0].claims[0];
        assert_eq!(tally.different_statement, 1);
        assert_eq!(tally.states.iter().map(|s| s.points).sum::<u64>(), 2);
        assert!(report.render().contains("not compared at 1 points"));
    }

    #[test]
    fn observers_can_sweep_without_touching_the_lab() {
        let mut lab = Lab::standard();
        lab.set_role(Role::Explorer);
        let journal = lab.journal().len();
        let knobs = lab.theory("type-iib").unwrap().snapshot();
        let response = lab.exec(Command::Bulk {
            theory: "type-iib".into(),
            claims: vec!["consistency.critical-dimension".into()],
            axes: vec![axis("total_dim", "9..11")],
            variants: false,
        });
        let Response::Ok {
            bulk: Some(report),
            text,
            ..
        } = response
        else {
            panic!("bulk report missing: {}", response.text());
        };
        let states = &report.encodings[0].claims[0].states;
        let fails = states.iter().find(|s| s.kind == VerdictKind::Fails);
        let fails = fails.expect("a wrong critical dimension fails");
        assert_eq!((fails.points, fails.changed), (2, 2));
        let first = fails.counterexample.as_ref().unwrap();
        assert_eq!(first.knobs["total_dim"], KnobValue::UInt(9));
        assert!(text.contains("at total_dim=9"), "{text}");
        assert_eq!(lab.journal().len(), journal);
        assert_eq!(lab.theory("type-iib").unwrap().snapshot(), knobs);
    }

    #[test]
    fn variants_are_compared_with_the_live_encoding() {
        let lab = Lab::standard();
        let theory = lab.theory("bell-test").unwrap();
        let claim = "quantum.tsirelson-bound".to_string();
        let report = bulk_sweep(theory, &[claim], &[axis("visibility", "0..1/5")], true).unwrap();
        assert_eq!(report.encodings.len(), 3);
        for e in &report.encodings {
            let broken = e.encoding == "add-pr-box";
            let changed: u64 = e.claims[0].states.iter().map(|s| s.changed).sum();
            assert_eq!(changed, if broken { 5 } else { 0 }, "{}", e.encoding);
        }
    }

    #[test]
    fn axes_expand_exactly_or_fail() {
        let lab = Lab::standard();
        let bell = lab.theory("bell-test").unwrap();
        let spec = bell.spec("visibility").unwrap();
        assert_eq!(
            axis_values(spec, "0..1/3").unwrap(),
            [0.0, 0.5, 1.0].map(KnobValue::Float)
        );
        assert_eq!(axis_values(spec, "1,1.0,0").unwrap().len(), 2);
        let log = axis_values(spec, "log:0.01..1/3").unwrap();
        assert_eq!(
            (&log[0], &log[2]),
            (&KnobValue::Float(0.01), &KnobValue::Float(1.0))
        );
        assert!(matches!(log[1], KnobValue::Float(x) if (x - 0.1).abs() < 1e-12));
        for bad in [
            "log:0..1/3",
            "log:0.5",
            "log:all",
            "log:0.1..1",
            "",
            "all",
            "0..1",
            "0..1/1",
            "1..0/3",
            "0..2/3",
            "nan",
            "0..1/x",
            "0,,1",
        ] {
            assert!(axis_values(spec, bad).is_err(), "{bad}");
        }
        let too_many = format!("0..1/{}", MAX_AXIS_VALUES + 1);
        assert!(axis_values(spec, &too_many).is_err());
        let iib = lab.theory("type-iib").unwrap();
        let sweep = |axes: &[BulkAxis]| bulk_sweep(iib, &[], axes, false).unwrap_err();
        assert!(sweep(&[]).contains("at least one"));
        let twice = [axis("total_dim", "9"), axis("total_dim", "10")];
        assert!(sweep(&twice).contains("duplicate"));
        let unknown = bulk_sweep(iib, &["nope".into()], &twice[..1], false);
        assert!(unknown.unwrap_err().contains("unknown claim"));
        let olbers = lab.theory("olbers-static").unwrap();
        let axes: Vec<_> = olbers
            .specs()
            .iter()
            .filter(|s| matches!(s.domain, KnobDomain::Float { .. }))
            .map(|s| {
                let KnobDomain::Float { min, max } = s.domain else {
                    unreachable!()
                };
                axis(s.name, &format!("{min}..{max}/{MAX_AXIS_VALUES}"))
            })
            .collect();
        assert!(axes.len() >= 2);
        let err = bulk_sweep(olbers, &[], &axes, false).unwrap_err();
        assert!(err.contains("points"), "{err}");
    }

    /// Bell test with a deliberately broken evaluator.
    struct Broken {
        inner: Box<dyn Theory>,
        panics: bool,
        declared: Option<&'static [&'static str]>,
    }

    impl Knobbed for Broken {
        fn specs(&self) -> &'static [KnobSpec] {
            self.inner.specs()
        }
        fn get(&self, name: &str) -> Result<KnobValue, CoreError> {
            self.inner.get(name)
        }
        fn set(&mut self, name: &str, value: KnobValue) -> Result<KnobValue, CoreError> {
            self.inner.set(name, value)
        }
    }

    impl Theory for Broken {
        fn id(&self) -> &'static str {
            self.inner.id()
        }
        fn name(&self) -> &'static str {
            self.inner.name()
        }
        fn summary(&self) -> &'static str {
            self.inner.summary()
        }
        fn world(&self) -> Option<World> {
            None
        }
        fn statement_knobs(&self) -> Option<&'static [&'static str]> {
            self.declared
        }
        /// The statement follows the knob unless this copy panics.
        fn claims(&self) -> Vec<Claim> {
            let v = self.inner.get("visibility").unwrap().display();
            let text = if self.panics { "fixed" } else { &v };
            vec![Claim::new(
                "broken.claim",
                text,
                physis_core::LayerId::Quantum,
                ClaimClass::ModelInternal,
            )]
        }
        fn evaluate(&self, claim: &Claim) -> Verdict {
            let live = self.inner.get("visibility").unwrap();
            assert!(!self.panics || live == KnobValue::Float(1.0), "boom");
            Verdict::holds(claim, "ran")
        }
        fn fork(&self) -> Box<dyn Theory> {
            Box::new(Broken {
                inner: self.inner.fork(),
                panics: self.panics,
                declared: self.declared,
            })
        }
    }

    #[test]
    fn a_panic_or_a_false_statement_list_discards_the_sweep() {
        let lab = Lab::standard();
        let broken = |panics, declared| Broken {
            inner: lab.theory("bell-test").unwrap().fork(),
            panics,
            declared,
        };
        let axes = [axis("visibility", "0..1/50")];
        for threads in [1, 4] {
            let run = |b: &Broken| bulk_sweep_on(b, &[], &axes, false, threads);
            let err = run(&broken(true, Some(&[]))).unwrap_err();
            assert!(err.contains("panicked"), "{err}");
            let err = run(&broken(false, Some(&[]))).unwrap_err();
            assert!(err.contains("statement_knobs"), "{err}");
            for honest in [None, Some(&["visibility"][..])] {
                let report = run(&broken(false, honest)).unwrap();
                assert_eq!(report.encodings[0].claims[0].different_statement, 49);
            }
        }
    }
}
