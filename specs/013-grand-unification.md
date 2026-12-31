# 013 — Grand unification (SU(5))

Status: active
Layer: interaction / particle / effective
Id: `su5-gut`

## Purpose

The Georgi–Glashow SU(5) grand unified theory sits one layer above the Standard
Model and sharpens the lab's central theme — **accommodate vs derive** — with
real empirical stakes. The SM *accommodates* charge quantization and the weak
mixing angle as inputs; SU(5) *derives* both from the single requirement that
one generation of fermions fills a complete SU(5) multiplet (`5̄ ⊕ 10`).
Complete `5bar + 10` lives on the IR package of `su5-gut`. A missing 10
(`add-missing-10`) is not a `supersymmetric` knob.

It is equally a lesson in honest failure: minimal (non-SUSY) SU(5) does **not**
unify the gauge couplings and predicts proton decay at a rate already excluded
by Super-Kamiokande. Those claims `fail`. This is a theory the lab records as
empirically refuted — exactly the epistemic honesty the project is built on.

## Object

| id | object |
|---|---|
| `su5-gut` | Georgi–Glashow SU(5). Complete `5bar + 10` lives on the IR package; `add-missing-10` is not a knob |

## Knob

| knob | effect |
|---|---|
| `supersymmetric` | MSSM matter. Flips `gut.coupling-unification` from `fails` to `holds` (as a `heuristic`) and `gut.proton-decay-viable` from `fails` to `undecidable`, at the price of unobserved superpartners. A missing 10 is not this knob: `add-missing-10` is an IR mutation. |

## Claims

| id | meaning | status |
|---|---|---|
| `gut.sm-embedding` | SM fermions fill `5̄ ⊕ 10`. On `su5-gut` this names a complete 5bar + 10 generation. `add-missing-10` appends `missing 10` and the cell fails. That is not a knob. `supersymmetric` stays a knob | `phenomenological`, holds (verified chain, and the `5̄ ⊕ 10` built from the weights of the `5` matches the SM field table exactly). Domain: complete 5bar + 10 generation |
| `gut.charge-quantization` | every charge is a multiple of 1/3 | **executed**: tracelessness on the `5` fixes the quark charge from the lepton one, and all component charges are enumerated. `Tr Q = 0` alone is the grav anomaly and does not quantize charge |
| `gut.weinberg-angle` | `sin²θ_W = 3/8` at unification | **exact Ratio** / P3N, not GQW at `M_Z`. Domain: unification-scale |
| `gut.weinberg-angle-mz` | GQW running of that 3/8 down to `M_Z` matches 0.231 | **computed** (one-loop RGE), knob-sensitive, `heuristic`. Domain: `M_Z` |
| `gut.weinberg-angle-mz-interval` | `sin²θ_W(M_Z)` from PDG 2022 `α_s` and `α_em⁻¹`, one-loop input range widened by the [two-loop and threshold envelope](#thresholds-and-two-loop-running-what-the-miss-means), vs the PDG 2024 fit | **empirical receipt** (interval-subset) plus **statistical computed** NLL of the one-loop centre (not P3N). Minimal SU(5) **excluded** over the whole declared box; MSSM **inconclusive**, because its unknown masses move the prediction further than the one-loop miss. Not GUT-scale `3/8`. Domain: `M_Z` |
| `gut.coupling-unification` | the three couplings meet at one scale | **computed** (one-loop RGE), knob-sensitive |
| `gut.coupling-unification-interval` | `α_s(M_Z)` from PDG 2024 `sin²θ_W` and PDG 2022 `α_em⁻¹`, widened the same way, vs PDG 2022 `α_s` | **empirical receipt** (interval-subset) plus **statistical computed** NLL of the one-loop centre (not P3N). Minimal SU(5) **excluded** over the whole declared box; MSSM **inconclusive**, because its unknown masses move the prediction further than the one-loop miss. Not GUT-scale `3/8`. Domain: `M_Z` |
| `gut.inverse-alpha-em-mz-interval` | `α_em⁻¹(M_Z)` from PDG 2024 `sin²θ_W` and PDG 2022 `α_s`, widened the same way, vs PDG 2022 `α_em⁻¹` | **empirical receipt** (interval-subset) plus **statistical computed** NLL of the one-loop centre (not P3N). Minimal SU(5) **excluded** over the whole declared box; MSSM **inconclusive**, because its unknown masses move the prediction further than the one-loop miss. Not GUT-scale `3/8`. Domain: `M_Z` |
| `gut.proton-decay-viable` | predicted `τ_p` consistent with experiment | **computed** dim-6 envelope vs Super-K, `heuristic`. With SUSY it is `undecidable`: the dimension-5 decay `p → K⁺ν̄` is not computed |
| `gut.proton-lifetime-sk` | dim-6 `τ/B(p→e+π0)` from `M_GUT^4` vs Super-Kamiokande **dataset** | **empirical receipt**. Takenaka et al. Phys. Rev. D 102, 112011 (2020), 90% CL `> 2.4×10³⁴ yr`. Minimal SU(5) **excluded**; MSSM dim-6 **compatible**. Decade envelope for missing matrix elements. Not P3N, not dim-5, not `p→μ+π0`. Domain: `p→e+π0` / dim-6 / Super-K 90% CL. |

## The two computed theorems

Both numbers are computed from the *same* `SM_WEYL_FIELDS` table the anomalies
use (`crates/physis-theory/src/standard_model.rs`), so there is one source of
fermion truth:

- **Charge quantization** (`gut_trace_charge_exact`): `Q` is a traceless generator of
  SU(5), so `Tr Q = Σ colour·weak·Y = ΣY = 0` over one generation as an exact
  `Ratio`. That sum is the gravitational `[grav]²U(1)` anomaly already
  certified as P3N on `consistency.anomaly-cancellation`. The GUT cell
  stays `executed`: `Q = T₃ + Y` and `Σ T₃ = 0` do not mint a second
  certificate. Charge is still a *consequence* of the embedding, not a
  postulate — but the overlay is not `CertifiedNumeric`.
- **Weak mixing angle** (`gut_weinberg_traces_exact`): because the SU(5) generators are
  equally normalized at unification, `sin²θ_W = Tr(T₃²)/Tr(Q²)` over a complete
  multiplet. Using `Q = T₃ + Y` and `Σ T₃ = 0` per weak multiplet, the sums give
  `ΣT₃² = 2` and `ΣQ² = 16/3`, so `sin²θ_W = 3/8` exactly in Q. Overlay
  `CertifiedNumeric` / P3N. This is **not** Georgi–Quinn–Weinberg running to `M_Z`
  and not the heuristic 3% band.

Honesty note: `3/8 = 0.375` is the *boundary condition at the GUT scale*.
Georgi–Quinn–Weinberg running of that number down to `M_Z` is
`gut.weinberg-angle-mz`: it uses `α_em` and `α_s` only (not the measured
mixing angle), so it is not tautological with `3/8`.

## Gauge-coupling unification is *computed*, not asserted

`gut.coupling-unification` is backed by an actual one-loop
renormalization-group computation (`crates/physis-theory/src/rge.rs`). Each
inverse coupling runs linearly in `t = ln(μ/M_Z)`:

```text
α_i⁻¹(μ) = α_i⁻¹(M_Z) − (b_i / 2π) · t
```

with the standard one-loop coefficients `b = (41/10, −19/6, −7)` for the SM and
`(33/5, 1, −3)` for the MSSM. Starting from the measured electroweak inputs at
`M_Z` (`α_em⁻¹`, `sin²θ_W`, `α_s`, in `physis-model` constants), the code fixes
the unification point from the `α_1`/`α_2` crossing and **predicts** `α_3(M_Z)`:

- **Minimal SM**: predicted `α_3(M_Z) ≈ 0.071` vs measured `0.118` — a ~40%
  miss, with a low `M_GUT ≈ 10¹³ GeV`. The couplings do not meet.
- **MSSM**: predicted `α_3(M_Z) ≈ 0.117` vs measured `0.118` — agreement to
  ~1%, with `M_GUT ≈ 2×10¹⁶ GeV`. The couplings (nearly) meet.

Both verdicts are `Heuristic` (one loop is an approximation; two-loop terms and
SUSY thresholds shift the percent-level numbers, and MSSM unification rests on
unobserved superpartners), but the numbers in the evidence are genuinely
computed. The low SM `M_GUT` is also what feeds `gut.proton-decay-viable`: the
dimension-6 rate scales as `M_GUT⁻⁴`, so a low scale means a short, excluded
lifetime.

`gut.coupling-unification-interval` and
`gut.inverse-alpha-em-mz-interval` are the empirical siblings. They solve
the same relation as GQW for `α_s` and for `α_em⁻¹`, and are judged by the
rule in the next section.

## Thresholds and two-loop running: what the miss means

The three interval cells are one relation solved for three different
couplings. For the MSSM it reads

```text
α_3⁻¹(M_Z) = α_em⁻¹(M_Z) · (15 sin²θ_W − 3)/7 + S
```

`S = 0` is one loop with every superpartner at `M_Z` and every heavy
SU(5) state at one common mass. `S` collects everything that assumption
leaves out (`crates/physis-theory/src/gut_threshold.rs`).

**The one-loop miss is 0.00028 in `α_s`, not 0.00000222.** The exact
input range is `α_s ∈ [0.116405, 0.116720]`, with upper end
`22400/191913`, against a PDG lower end of 0.1170. The earlier figure
came from an interval formula that used each input several times and so
overstated the range. In terms of `S`, touching the PDG interval needs
`S ≤ −0.0205`. With the exact range, one-loop MSSM also misses in the
weak-angle direction (`0.231175` against `0.23125`), which the looser
formula had shown as an overlap.

**What moves `S`,** with every superpartner at one mass `M_S`, no heavy
splitting and `h_t² = 0.5`:

| Source | Contribution to `S` | Compared with the 0.0205 needed |
|---|---|---|
| Scheme matching, no masses involved | −0.0114 | 0.55 times |
| Two-loop gauge running, `M_S = M_Z` | −0.853 to −0.838 | about 41 times |
| Superpartners at 1 TeV | +0.517 | 25 times, opposite sign |
| Color-triplet Higgs 10 times lighter than the other heavy states | +0.471 | 23 times, opposite sign |
| Top Yukawa | about +0.04 | 2 times, opposite sign |

**The scan:**

| MSSM case | `S` | `α_s(M_Z)` | Against 0.1170 to 0.1188 |
|---|---|---|---|
| One loop only | 0 | 0.1164 to 0.1167 | below |
| All superpartners at `M_Z` | −0.822 to −0.806 | 0.1285 to 0.1291 | above |
| All at 1 TeV | −0.281 to −0.262 | 0.1201 to 0.1207 | above |
| All at 2 TeV | −0.124 to −0.107 | 0.1179 to 0.1184 | **inside** |
| All at 5 TeV | +0.082 to +0.099 | 0.1151 to 0.1156 | below |
| All at 10 TeV | +0.236 to +0.254 | 0.1131 to 0.1136 | below |
| 1 TeV, color triplet at half the common heavy mass | −0.139 to −0.121 | 0.1181 to 0.1186 | **inside** |
| Independent masses, 1 to 10 TeV, heavy states within 10 times | −2.88 to +2.88 | 0.087 to 0.176 | overlaps |
| Declared box | −5.06 to +4.52 | 0.076 to 0.285 | overlaps |

**Verdict.** The MSSM miss is not an exclusion, and it is not support
either. Two-loop running alone reverses its sign, and the declared box
contains spectra that agree and spectra that miss on both sides. The
three MSSM cells report `undecidable` / `inconclusive`. The 2 TeV row is a
witness that agreement is possible, not a prediction of superpartner masses.

Minimal SU(5) **is** excluded. It needs `S ≤ −5.52`, and the declared box
gives `−1.25` to `+0.04`. Letting its heavy states spread by a factor
10,000 either side of a common mass reaches only `−2.88`.

**Declared box.** Each superpartner multiplet lies independently in
`[M_Z, 10 TeV]` (three degenerate generations). Each heavy multiplet lies
within a factor 10 of a common mass, with the adjoint octet and triplet
degenerate in the supersymmetric case. `h_t² ∈ [0, 1.2]` along the whole
running. These are chosen ranges, fixed before the comparison. They are
not collider limits, not a likelihood, and the verdict does not say how
probable any point is.

**Bounded.** Input uncertainty, rounding, and integration error at this
order. `S` is linear in every `ln M`, so the box range is attained at a
corner instead of sampled. The two-loop integrals use outward-rounded
interval steps that contain the trajectory.

**Not bounded.** Three-loop terms, finite (non-log) electroweak-scale
superpartner corrections, bottom and tau Yukawas at large `tan β`,
two-loop coefficients for a split spectrum between its thresholds (one
common `M_S` is scanned instead), and Planck-suppressed operators. To
exclude the whole MSSM box they would have to shift `S` by more than 4
units, about five times the entire two-loop term. Proton-decay limits on the color triplet are
a separate constraint and are not applied here.

The PDG weak angle decouples the top quark, and a broken-phase top shifts
all three inverse couplings by the same `2/3` coefficient, so its mass
log cancels in `S`. The inputs mix PDG editions: the 2024 electroweak
review lists `α_em⁻¹(M_Z) = 127.930 ± 0.008`, which would move the
right-hand side by 0.0014, or 7% of the one-loop miss.

Sources: threshold coefficients for the heavy states match
[arXiv:1304.0343, eq. 16](https://arxiv.org/pdf/1304.0343). The two-loop
and Yukawa coefficients are from
[Martin and Vaughn, eq. 4.5](https://arxiv.org/pdf/hep-ph/9311340v3).
The scheme term follows
[Langacker and Polonsky, eq. 13](https://ar5iv.labs.arxiv.org/html/hep-ph/9210235).

```sh
cargo run --release -p physis-theory --example gut_threshold_scan
```

## Georgi–Quinn–Weinberg: `3/8` run down to `M_Z`

`gut.weinberg-angle-mz` is the low-energy sibling of the `3/8` theorem. Given
`α_em(M_Z)` and `α_s(M_Z)`, one-loop unification `α_1 = α_2 = α_3` at a single
`M_U` **predicts** `sin²θ_W(M_Z)`:

```text
t = 2π (α_em⁻¹ − 8/3 α_s⁻¹) / [(5/3)(b₁−b₃) + (b₂−b₃)]
α₂⁻¹(M_Z) = α_s⁻¹ + (b₂−b₃) t / 2π
sin²θ_W(M_Z) = α₂⁻¹(M_Z) / α_em⁻¹
```

This does **not** use the measured mixing angle (that would recover `3/8` at
the `α_1`/`α_2` crossing by construction). Complementary to
`gut.coupling-unification`, which uses the measured `sin²θ_W` to fix `α_1`/`α_2`
and predicts `α_3`.

- **Minimal SU(5)**: predicted `sin²θ_W(M_Z) ≈ 0.207` vs measured `0.231` — a
  ~10% miss. The claim **fails**.
- **MSSM**: predicted `sin²θ_W(M_Z) ≈ 0.231` vs `0.231` — agreement to a few
  parts per thousand, at `M_U ≈ 2×10¹⁶ GeV`. The claim **holds** as a
  `heuristic`.

`gut.weinberg-angle-mz-interval` is the empirical sibling. It encloses the
one-loop prediction by the PDG 2022 one-sigma hulls of `α_s(M_Z) = 0.1179(9)`
and `α_em⁻¹(M_Z) = 127.951 ± 0.009`, widens it by the
[two-loop and threshold envelope](#thresholds-and-two-loop-running-what-the-miss-means),
and compares the result with the registered PDG `sin²θ_W(M_Z)` hull.
Compatible means the prediction lies inside the data, not that the
intervals merely overlap. The cell also records the Gaussian negative
log-likelihood (NLL) of the one-loop centre rounded to five decimal
places, `(x − μ)²/(2σ²)`, which omits the correlations of the full
electroweak fit and knows nothing of the envelope. `physis enclose`
independently parses the interval endpoints; that is not
`CertifiedNumeric` and is not P3N.

`set su5-gut supersymmetric true` flips the heuristic mixing-angle cell
`fails → holds` and the three interval cells `fails → undecidable`.

### PDG 2024 weak-angle input

Table 10.2 gives the MS-bar weak mixing angle at the Z mass.
Table 10.8 reports `0.23129 ± 0.00004` for **all data** and
`0.23122 ± 0.00008` for the **LHC** subset. The registered dataset
uses all data. Its earlier `0.23122 ± 0.00001` matched neither row.
[PDG Table 10.2, p. 7](https://pdg.lbl.gov/2024/reviews/rpp2024-rev-standard-model.pdf#page=7) · [PDG Table 10.8, p. 32](https://pdg.lbl.gov/2024/reviews/rpp2024-rev-standard-model.pdf#page=32)

| One-loop centre | NLL, earlier listing | NLL, corrected all-data fit |
|---|---|---|
| Minimal SU(5) predicts `sin²θ_W = 0.20759` (rounded) | 2,791,884.5 | 175,528.125 |
| MSSM predicts `sin²θ_W = 0.23093` (rounded) | 420.5 | 40.5 |

The NLL scores only the rounded one-loop centre, so it does not decide
the claim. Reproduce the verdicts in both directions with the same two
settings.

```sh
physis --json --role explorer conditions su5-gut gut.weinberg-angle-mz-interval supersymmetric=false,true
physis --json --role explorer conditions su5-gut gut.coupling-unification-interval supersymmetric=false,true
```

The dataset slug and formal claim IDs are stable. Earlier empirical
receipts still decode with their original dataset hashes. Replaying an
earlier journal that set `supersymmetric=true` reports `MISMATCH` on the
corrected build because the recorded interval verdicts differ.
Use the original revision to reproduce that journal.

### Two-loop running

The verdict also carries a **two-loop** result: `GaugeRunning` integrates the
coupled two-loop RGEs `d(α_i⁻¹)/dt = −b_i/2π − (1/8π²)·Σ_j b_ij α_j` with RK4
(the gauge two-loop matrices `b_ij` for the SM and MSSM), finds the
`α_1⁻¹ = α_2⁻¹` crossing, and reports the residual `α_3⁻¹` gap there. The
qualitative picture is unchanged and sharpened: minimal SU(5) misses (≈12% gap,
`M_GUT ≈ 10¹³ GeV`), while the MSSM meets to a few percent at
`M_GUT ≈ 3×10¹⁶ GeV` — the phenomenological unification scale. The residual
two-loop gap in the MSSM is the well-known few-percent discrepancy closed by
SUSY and heavy-state thresholds, which the interval cells now enclose.

## The knob → verdict diff

```
physis run su5-gut               # coupling-unification, proton-decay, weinberg-angle-mz: fail
physis hypothesize su5-gut       # add-missing-10 is IR, not set
physis encode su5-gut            # complete 5bar + 10; not P3S, not a kernel proof
physis set su5-gut supersymmetric true
```

`physis hypothesize su5-gut` forks the package with a missing 10
(`equation missing 10`); that is not a knob (`set su5-gut missing_10`
is unknown). The incomplete encoding fails `gut.sm-embedding` while
GUT-scale `3/8` still holds. `supersymmetric` stays a knob. Mutants
are not installed.

`set su5-gut supersymmetric true` flips `gut.coupling-unification` and
`gut.weinberg-angle-mz` `fails → holds` (as `heuristic`s), because switching the
beta coefficients from SM to MSSM brings the computed `α_3(M_Z)` and
`sin²θ_W(M_Z)` into agreement and raises `M_GUT`. The three interval
cells and `gut.proton-decay-viable` flip `fails → undecidable`.
The Super-K cell
`gut.proton-lifetime-sk` flips `fails → holds` on the empirical axis
(`excluded → compatible`): the dim-6 `M_GUT^4` envelope sits below the
Takenaka et al. 90% CL hull for minimal SU(5) and inside it for MSSM dim-6.
That is not P3N and not a dimension-5 operator. Minimal SU(5) is falsified;
SUSY SU(5) survives current dim-6 Super-K bounds but requires superpartners
that have not been seen, and their unknown masses leave its coupling
predictions undecided.

## Relation to the string-critique

The heterotic gauge chains verified in `crates/physis-model/src/gauge.rs`
(`E₈ ⊃ E₆ ⊃ SO(10) ⊃ SU(5) ⊃ SM`) pass through SU(5). This GUT layer is where a
string compactification would have to *land* to make contact with observed
physics — and where the "does the alternative earn empirical contact?" question
becomes concrete.

## Non-goals (this milestone)

- A two-loop GQW *prediction* of `sin²θ_W(M_Z)` (the one-loop closed form is
  the historical theorem; two-loop shooting is later).
- A fit or likelihood over superpartner and heavy masses (the interval cells
  enclose a declared box; they do not rank points inside it).
- A dynamical proton-decay *rate* from the dimension-6 operator coefficients
  (the verdict uses the computed `M_GUT` in the order-of-magnitude `M_GUT^4`
  scaling with a decade envelope; not lattice matrix elements).
- Dimension-5 SUSY proton decay (this cell is the dim-6 `p→e+π0` mode only).
- SO(10)/E₆ as separate theories (the embedding chain already reaches them).

## Related

- `specs/005-string-critique.md` — the SM anomaly/hypercharge theorems
- `specs/004-theories-and-claims.md` — the `Theory` trait
- `plans/003-m2-empirical-contact.md` — the empirical-contact milestone
