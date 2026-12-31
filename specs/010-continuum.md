# 010 — Continuum

Status: active
Layer: field
Id: `field-modes`

## Purpose

M4's seed: represent a **field as an actual local object**, not a boolean flag.
`klein-gordon` is a real scalar field on a finite 1D periodic lattice of `N`
sites coupled by a nearest-neighbour discrete Laplacian. Its normal modes are
*computed*, so stability, causality, and the continuum dispersion are theorems
of the computation rather than tabulated facts. Next-nearest coupling is an
IR package mutation (`add-next-nearest`), not a knob. An unbounded minus-φ⁴
potential is a second package mutation (`add-quartic`), not a `mass_squared`
knob: `V(φ) = ½ m² φ² − φ⁴/4` runs to −∞ and `field.stable` fails.

`dirac-fermion` is a 1D naive lattice Dirac operator on the same kind of
chain. Doubling is computed: `sin(ka) = 0` at `k = 0` and `k = π/a` when
`N` is even, so `fermion.no-doublers` fails. A Wilson `r` term is an IR
package mutation (`add-wilson`), not a mass knob. Next-nearest hopping is
a second package mutation (`add-next-nearest`): `c sin(2ka)/a` is not
nearest-neighbour and `field.local` fails.

## Objects

| id | object | experiment |
|---|---|---|
| `klein-gordon` | real scalar field on an N-site 1D periodic lattice | `field-modes` |
| `dirac-fermion` | 1D naive lattice Dirac fermion (Wilson r is IR) | `field-modes` |
| `wilson-u1` | compact U(1) lattice gauge field (links + plaquettes) | `gauge-lattice` |
| `wilson-su2` | non-abelian SU(2) Wilson lattice gauge field | `gauge-lattice` |
| `wilson-su3` | non-abelian SU(3) Wilson lattice gauge field (QCD group) | `gauge-lattice` |

## Knobs

| theory | knob | effect |
|---|---|---|
| `klein-gordon` | `sites` | number of lattice sites N (the local degrees of freedom) |
| `klein-gordon` | `mass_squared` | m² in natural units; **negative values make the zero mode tachyonic** |
| `klein-gordon` | `spacing` | lattice spacing a. Stencil is not this knob: `add-next-nearest` is an IR mutation. Potential boundedness is not `mass_squared`: `add-quartic` is an IR mutation |
| `dirac-fermion` | `sites` | number of lattice sites N |
| `dirac-fermion` | `mass` | Dirac mass m. Doubling is not this knob: `add-wilson` is an IR mutation. Hopping range is not this knob: `add-next-nearest` is an IR mutation |
| `dirac-fermion` | `spacing` | lattice spacing a |

## Computed spectrum

```
ω_j² = m² + (4/a²) · sin²(π j / N),   j = 0 … N-1   (klein-gordon)
E_j  = √( (sin(k_j a)/a)² + M(k_j)² )                 (dirac-fermion)
M(k) = m                                              (naive)
M(k) = m + (2r/a) sin²(ka/2)                          (Wilson r = 1)
```

There is nothing tabulated here: the module computes ω_j² or E_j for every mode.

## Claims

| id | meaning | how it is decided |
|---|---|---|
| `field.finite-modes` | N normal modes | N = `sites` |
| `field.dispersion-continuum-limit` | long-wavelength ω² matches m² + k² | computed relative error < 5% on the longest non-zero mode. Domain: that mode, not Nyquist, not the Richardson `|k a| < 1` probe |
| `field.stable` | vacuum bounded below | `min_j ω_j² ≥ 0` and `V` sampled at a large φ. Domain: quadratic Klein-Gordon potential. `add-quartic` appends `potential minus-phi4` and this cell fails. That is not a knob |
| `field.causal` | signals travel no faster than c | front speed of the continuum limit, `√((ω²(k) − ω²(0))/k²) ≤ c`. The mass term drops out. `add-next-nearest` widens the stencil without renormalizing it, the front moves at √2 c, and this cell fails |
| `field.local` | nearest-neighbour coupling | structural: the IR package is `laplacian nn` on `klein-gordon`. Domain: nearest-neighbour 1D periodic lattice. `add-next-nearest` appends `laplacian nnn` and this cell fails. That is not a knob. On `dirac-fermion` (named domain: nearest-neighbour 1D lattice Dirac), live hopping is `sin(ka)/a`. `add-next-nearest` appends `dirac nnn` and the kinetic piece `c sin(2ka)/a` is the next-nearest residual, so this cell fails. That is not a knob. Wilson r stays nearest-neighbour |
| `field.second-order-accurate` | discretization error ∝ a² | computed Richardson order p ≈ 2 when `|k a| < 1` at a fixed probe k. If `|k a| ≥ 1`, **undecidable** / `inconclusive` (`InsufficientPrecision`): too coarse to certify the stencil, not a failed theorem. The 1.8–2.2 window is not P3N. |
| `fermion.no-doublers` | one light fermion in the Brillouin zone | computed on `dirac-fermion` (named domain: naive 1D lattice Dirac). **fails** on the live encoding: `sin(ka) = 0` at `k = 0` and `k = π/a`. `add-wilson` appends `dirac wilson` and the edge copy has mass `m + 2r/a`, so this cell holds. That is not a knob. Inapplicable on odd `N` (no `k = π/a` mode) and on Klein–Gordon |

## Knob → verdict

```
physis experiment field-modes
physis set klein-gordon mass_squared -1
```

`mass_squared: 1 → -1` flips `field.stable` `holds → fails` (the zero mode has
`ω² < 0`). `field.causal` still holds: a negative mass² makes group velocities
exceed c or lose meaning, but the signal front stays on the light cone, so the
field is unstable rather than faster than light. This is the *same* instability notion as the bosonic string's
tachyon (`consistency.no-tachyon` in the string lab), but here it is computed
from the lattice spectrum rather than encoded.

## Gauge field on links: `wilson-u1`

A compact U(1) lattice gauge theory whose degrees of freedom live on the links;
the unimproved Wilson action sums `1 − cos(θ_plaquette)` over 1×1 plaquettes.
That stencil lives on the IR package. A 2×1 rectangle term is a package
mutation (`add-rectangle`), not a knob: `gauge.local` fails on the mutant.
A fundamental Higgs is a second package mutation (`add-higgs`): static
charges are screened and `gauge.confining` fails. That is not a `beta`
knob. Knobs: `dimension` (2–4), `beta` (β = 1/g²), `sites_per_side`.

| claim | meaning | how it is decided |
|---|---|---|
| `gauge.invariant` | invariance under `U_μ(x) → g(x) U_μ(x) g(x+μ̂)†` | **computed**: the action of a random link field is compared before and after a random gauge transformation (which must actually move the links). `add-link-mass` appends `link-mass re-tr-u` and this cell fails. That is not a knob |
| `gauge.local` | only neighbouring links couple (1×1 plaquettes) | structural of the unimproved stencil. Domain: nearest-neighbour Wilson plaquettes. `add-rectangle` appends `wilson-rectangle 2x1` and this cell fails. That is not a knob. U(1) and SU(N) share the stencil dialect and each has a live package |
| `gauge.confining` | static charges are confined | U(1): encoded in 2D/3D, heuristic across the 4D transition near β ≈ 1.01. SU(N): encoded in 2D/3D, **conjecture** in 4D (mass gap). Domain: pure Wilson gauge field. `add-higgs` appends `higgs fundamental` and this cell fails (perimeter-law screening). That is not a knob |
| `gauge.asymptotic-freedom` | the coupling runs to zero at high energy | **computed** one-loop `b₀ = 11N/3 − 2n_f/3 − n_s/6`: SU(N) `holds`; pure U(1) has `b₀ = 0` and `fails` (it is free, not Landau-poled). `add-17-flavours` appends `quarks fundamental 17` and SU(2)/SU(3) fail. `inapplicable` outside D = 4 |
| `gauge.strong-coupling-area-law` | leading strong-coupling expansion gives an area law | **computed**: `σ = −ln u + O(u⁴)`, with `u` the one-plaquette Weyl integral. Holds only while the first omitted term `2(D−2)u⁴` is below 0.1; beyond that it is `undecidable`, except 4D U(1) past its transition, which `fails`. All three default couplings are outside the range |
| `gauge.exact-area-law-2d` | 2D gauge theory confines at all couplings | **computed benchmark**: U(1) via the single-cell transfer-matrix ratio `c₁/c₀` (grid quadrature; single-plaquette volume, periodic-θ boundary, open-boundary 2D factorization) cross-checked against the independent Bessel reference `I₁(β)/I₀(β)` to `1e-9`; SU(N) via `σ = −ln u` from the Weyl integral of the Wilson weight (the Casimir formula `(N²−1)/(2β)` is only its continuum limit); `> 0` for every β (theorem); `inapplicable` in D > 2; numerical disagreement is `undecidable`, not a verdict on the theorem. Domain: 2D Wilson lattice / exact plaquette factorization |

### Abelian vs non-abelian

The lab contrasts compact U(1) (QED-like) with SU(2)/SU(3) Yang–Mills:

- U(1) is **not** asymptotically free and **deconfines** in 4D above β ≈ 1.01.
- SU(N) **is** asymptotically free and is *expected* to confine in 4D — but 4D
  Yang–Mills existence and the mass gap are unproven (a Clay Millennium
  Problem), so `gauge.confining` for SU(N) in 4D `holds` with class
  `conjecture`. There is no `theorem` tag to assign. This is the honesty
  discipline again: a famous open problem is recorded as open.

In two dimensions the gauge theories are **exactly solvable**. For compact U(1)
the gauge integral factorizes plaquette by plaquette, so the fundamental Wilson
loop of area `A` is exactly `⟨W⟩ = (c₁/c₀)ᴬ = e^{−σA}` with
`σ = −ln(c₁/c₀)`, where `cₙ` are the single-cell transfer-matrix character
eigenvalues. Because `0 < c₁/c₀ < 1` for every finite `β`, `σ > 0`
always — 2D compact U(1) confines at *all* couplings, a genuine theorem
(`gauge.exact-area-law-2d`). The verdict rests on a computed benchmark: the
ratio comes from trapezoidal character quadrature on a grid-doubled periodic-θ
mesh (single-plaquette volume; open-boundary 2D factorization; no finite volume
simulated and no periodic-lattice `1/V` correction claimed) and must agree with
the independent Bessel power-series reference `I₁(β)/I₀(β)` to `1e-9`. A
charge-2 character or a sign-flipped Boltzmann weight fails that comparison.
Grid non-convergence or reference disagreement is `undecidable` numerics, never
evidence against the theorem.

The non-abelian case is equally exact (2D Yang–Mills is solvable, Migdal/Witten):
the fundamental Wilson loop has string tension `σ = −ln u(β)`, where
`u = ⟨Re Tr U⟩/N` on one plaquette is a Weyl integral over the group. The Casimir
formula `(g²/2)·C₂(fund) = (N²−1)/(2β)` is its `β → ∞` limit, not the lattice
value. Since `0 < u < 1`, `σ` is positive for every finite `β`, so 2D SU(N) confines
at all couplings too — a **theorem**, in pointed contrast to the 4D mass gap,
which stays a `conjecture`. Both are `inapplicable` in `D > 2`, where the
factorization fails. `set wilson-u1 dimension 2` (or `set wilson-su3 dimension 2`)
turns this claim from `inapplicable` to `holds`.

The `gauge.confining` verdict is the *physical* claim (heuristic/conjecture);
`gauge.strong-coupling-area-law` is the **computed** companion — the first term
of the convergent strong-coupling expansion. At small `β` it is `−ln(β/2)` for
U(1), `−ln(β/4)` for SU(2) and `−ln(β/2N²)` for `N ≥ 3`; SU(2) differs because
its doublet is pseudoreal. Outside the range where the next term is small the
claim is `undecidable`: a leading term that is still positive proves nothing
there.

```
physis experiment gauge-lattice
physis set wilson-u1 beta 2         # 4D U(1): confining → Coulomb (deconfined)
physis set wilson-u1 dimension 3    # U(1) confines at any β
physis set wilson-su3 beta 100      # weak coupling: strong-coupling area law is undecidable
```

## Non-goals (this milestone seed)

- A full 3+1 lattice field theory or a real-time PDE solver.
- Monte-Carlo sampling behind confinement verdicts (still phenomenological cells plus
  one heuristic 4D U(1) transition).
- Interactions / renormalization beyond the Wilson stencil.

```
physis hypothesize wilson-u1        # add-rectangle and add-higgs are IR, not set
physis hypothesize wilson-su3       # same stencil forks on SU(3)
physis hypothesize klein-gordon     # add-next-nearest and add-quartic are IR, not set
physis hypothesize dirac-fermion    # add-wilson and add-next-nearest are IR, not set
```

## Spacetime projection

`Theory::world()` returns `Option<World>`. `klein-gordon` and `dirac-fermion`
report an honest 1+1-dimensional world (one time direction, one spatial lattice
direction) rather than borrowing 3+1 Minkowski; `wilson-u1` reports its lattice
dimension.
Non-physics domains (computation) return `None`. This replaced the earlier
placeholder-world rough edge.

## Related

- `plans/005-m4-continuum.md`
- `specs/002-ontology-layers.md` (the `field` layer)
