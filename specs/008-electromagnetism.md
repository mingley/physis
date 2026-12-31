# 008 — Electromagnetism

Status: active
Layer: field / interaction
Id: `em-vacuum`

## Purpose

Electromagnetism is the first **domain reuse** (see `specs/007-reuse-domains.md`).
It proves the workspace is not a string-theory toy: the same typed substrate —
`Qty` quantities, layers, knobs, claims, verdicts, the `Theory` trait, and the
experiment/matrix machinery — hosts classical electromagnetism without forking
`physis-core` or `physis-model`.

In isotropic Maxwell theory the wave speed is `1/√(εμ)`. Physis checks
whether the typed constitutive inputs reproduce `c` to their printed
precision. Changing the inputs can change the verdict.

## Objects

| id | object |
|---|---|
| `maxwell-vacuum` | Classical EM in vacuum: a U(1) gauge field of light (homogeneous Faraday IR) |
| `linear-medium` | Classical EM in a linear medium (`ε_r`, `μ_r` knobs; isotropic-linear constitutive IR) |
| `ohm-circuit` | Lumped-element circuit theory: the quasi-static effective limit of Maxwell (`frequency_hz` knob; lumped branch IR) |

## Knobs

| theory | knob | effect |
|---|---|---|
| `linear-medium` | `epsilon_r` | relative permittivity ε_r ≥ 1; raises the refractive index n = √(ε_r μ_r). Constitutive form is not this knob: `add-tellegen` is an IR mutation. Pasteur chirality is not this knob: `add-chiral` is an IR mutation |
| `linear-medium` | `mu_r` | relative permeability μ_r ≥ 1; raises n |
| `ohm-circuit` | `frequency_hz` | operating frequency; the lumped model holds while the wavelength c/f dwarfs the circuit. Topology is not this knob: `add-tline` is an IR mutation. Lumped KVL is not this knob: `add-flux` is an IR mutation |

`maxwell-vacuum` has no knobs (vacuum is the unit medium). Homogeneous Faraday is not a knob: `add-monopole` is an IR mutation. Massless Gauss is not a knob: `add-proca` is an IR mutation.

## Claims

| id | meaning | class |
|---|---|---|
| `em.wave-speed-c` | EM waves travel at c | Checks the dimensionless residual in vacuum and isotropic media. The default glass-like medium fails. |
| `em.gauss` | Gauss's law | model-internal on `maxwell-vacuum` (named domain: source-free massless Maxwell; verified numerically on a Coulomb field). `add-proca` appends `proca m2 A` and the Coulomb residual of `∇·E + m² φ` is the Proca mass term, so this cell fails. That is not a knob. Linear-medium Gauss stays a phenomenological macroscopic fact (encoding-wide). Ohm-circuit Gauss is lumped Q = CV (encoding-wide Holds) |
| `em.faraday` | Faraday's law | model-internal on `maxwell-vacuum` (named domain: source-free homogeneous `dF=0`; verified numerically on a plane wave, and the closed magnetic flux of `B = dA` through the shared DEC 2-sphere vanishes). `add-monopole` appends `dF = *j_m` and both the plane-wave residual of `∇×E + ∂B/∂t + J_m` and the 2-complex flux (+1) are the magnetic current, so this cell fails. That is not a knob. `flip-orientation` appends `orientation flip` and the Stokes pairing breaks (flux −2), so this cell fails while `d² = 0` still holds: the flux check is not a relabeled simplex identity. `add-boundary` appends `boundary open` and no closed flux exists, so this cell is inapplicable with the quantified Stokes term (−1). Neither is a knob. Linear-medium Faraday stays a phenomenological macroscopic fact (encoding-wide). Ohm-circuit Faraday is lumped KVL (named domain: lumped Kirchhoff voltage). `add-flux` appends `loop dPhi/dt` and the mesh residual of `∮E·dl + dΦ/dt` is `dB/dt × L²`, so this cell fails. That is not a knob |
| `em.ampere` | Ampère–Maxwell law | The vacuum model tests a fixed transverse Maxwell wave. It satisfies the massless equation and fails on the `add-proca` and `drop-displacement-current` forks. An isotropic medium is tested on its own wave at `1/√(ε_r μ_r)`; Tellegen and chiral media are asserted. |
| `em.charge-conservation` | ∂ρ/∂t + ∇·J = 0 | model-internal in Maxwell: `ρ` and `J` are read off a generic potential through Gauss and Ampère and `∂ρ/∂t + ∇·J` is evaluated. `drop-displacement-current` appends `ampere without dE/dt` and this cell fails, as does `add-proca` (the field equations then need the Lorenz condition); on `ohm-circuit`, Kirchhoff current law of the lumped branch netlist. Domain: lumped Kirchhoff nodes. `add-tline` appends `tline 0 1` and this cell fails. That is not a knob. Maxwell's continuity copy stays encoding-wide |
| `em.constitutive-linear` | isotropic linear D = εE, B = μH; unique n = √(ε_r μ_r) | model-internal on `linear-medium` (named domain). `add-tellegen` appends `constitutive tellegen` and n₊ ≠ n₋, so this cell fails. `add-chiral` appends `constitutive chiral` and n_L ≠ n_R, so this cell fails. That is not a knob. `epsilon_r` still flips `em.wave-speed-c`. Maxwell vacuum Holds encoding-wide (unit medium). Ohm-circuit inapplicable |
| `em.lorentz-invariance` | boost invariance of the field equations | model-internal: `D, H` are computed from `E, B`, both are boosted at β = 0.6, and the law must still hold. Fails in a medium with a rest frame; holds when `ε_r μ_r = 1`. Asserted `fails` for a circuit |
| `em.quasi-static-valid` | the lumped-element approximation is valid | phenomenological (ohm-circuit names `λ > 100 ×` circuit size); inapplicable to full Maxwell (encoding-wide) |

## The control: `ohm-circuit`

Lumped circuit theory is the quasi-static, long-wavelength limit of Maxwell.
Kirchhoff's current law *is* charge conservation on a lumped node graph;
Kirchhoff's voltage law *is* Faraday's law. Wave propagation is dropped
(`em.wave-speed-c` inapplicable) and the theory has a preferred rest frame
(`em.lorentz-invariance` fails). The lumped branch lives on the IR package
(`branch R 0 1`). A transmission-line delay is a package mutation
(`add-tline`), not a knob: `em.charge-conservation` fails on the mutant.
Kirchhoff's voltage law is Faraday on that lumped mesh; an unlumped
mesh flux is a second package mutation (`add-flux`), not a frequency
knob: `em.faraday` fails on the mutant. The two forks are independent.
It is valid only while the wavelength `c/f` dwarfs the circuit: raising
`frequency_hz` past that point flips `em.quasi-static-valid` from `holds`
to `fails`, using typed `Qty<Length>` wavelengths. That frequency knob is
orthogonal to the tline encoding. The ohm-circuit quasi-static cell names
`λ > 100 ×` circuit-size regime; Maxwell's copy of the slug stays
encoding-wide and inapplicable.

## Homogeneous Maxwell equations, verified

In vacuum, `em.gauss`, `em.faraday`, and `em.ampere` evaluate specific fields.
Gauss's law checks that the Coulomb field `E = r̂/r²` has `∇·E = 0` away
from the source (residual ≲ 1e-4) and that its flux through a cube counts the
enclosed charge and nothing else. For Faraday and Ampère, a plane wave
`E = ŷ cos(x−t)`, `B = ẑ cos(x−t)` (natural units) is checked by central finite
differences to satisfy `∂B/∂t + ∇×E = 0` and `∂E/∂t − ∇×B = 0` to residual
≲ 1e-6. Homogeneous Faraday lives on the Maxwell vacuum IR package
(`maxwell dF=0`). Faraday also runs on a live 2-complex: the closed magnetic
flux of `B = dA` through the shared DEC 2-sphere — the same `d₁` incidence
the dec claims use, paired with the sphere's fundamental cycle — must vanish
exactly. A magnetic current is a package mutation (`add-monopole`):
the residual of `∂B/∂t + ∇×E + J_m` is the uniform current, the 2-complex
flux is +1, and Faraday fails. Corrupt orientation data is a third package
mutation (`flip-orientation`): the Stokes pairing breaks (flux −2) and
Faraday fails while `d² = 0` still holds. Open-boundary data is a fourth
(`add-boundary`): no closed flux exists, so the cell is inapplicable with
the quantified Stokes term (−1). A Proca mass term is a second package
mutation (`add-proca`): the Coulomb residual of `∇·E + m² φ` is the mass
term and Gauss fails. In a medium Faraday/Ampère/Gauss revert to
phenomenological cells (macroscopic form).

### Transverse plane wave

`physis why em.ampere` reports the sampled vacuum residual and its
`1e-6` tolerance. Run `physis hypothesize maxwell-vacuum` to compare the
same field on the `add-proca` fork. Adding `m² A` changes both Gauss's law
and Ampère's law. The source-free spatial equation in natural units is
`∇×B − ∂t E + m² A = 0`. [Retinò, Spallicci and Vaivads, Eq. 4](https://doi.org/10.1016/j.astropartphys.2016.05.006)

For `φ = 0` and `A_y = sin(x − ωt)`, the signed y residual is
`(1 + m² − ω²) sin(x − ωt)`. The CLI holds `k = ω = 1` fixed. Across
the same eight samples the maximum absolute residual goes from about
`2.2e-12` in Maxwell vacuum to `0.9001` at the fork's `m² = 1`. As a
control, the test evaluates a transverse Proca solution at `ω = √2` and
obtains a maximum of about `3.4e-9`. The failing verdict applies to the
fixed Maxwell wave in the massive equation.

## Proof obligations (C2.2: documented skip)

The C4.2 Stokes-flux check contributes no new proof obligation, and none
is added. The flux polynomial assembled from the live incidence data
(sphere `d₁` rows plus fundamental signs) coincides with the catalog
3-simplex identity `dec.d-squared-one` up to sign: the 2-sphere is the
tetrahedron boundary, so closed-flux vanishing *is* `d₂ ∘ d₁ = 0` on
that 3-simplex. A dedicated `em.faraday` catalog row would be a duplicate
of existing coboundary algebra, so C2.2 closes with this note instead.
The coincidence is pinned by test
(`faraday_flux_obligation_is_coboundary_algebra`: the flux polynomial
vanishes identically and sums with `tetrahedron_d2` to zero), alongside
the topological pin (`sphere_is_the_tetrahedron_boundary`). Sign-mutation
rejection rides on the existing machinery: `add-sign-flip` breaks `d²`
at the dec level, and `flip-orientation` breaks the Stokes pairing
(flux −2) at the EM evaluator level while `d² = 0` still holds.

## Vacuum wave-speed consistency

For isotropic inputs the evaluator forms `ε·μ·c²` as a
`Qty<Dimensionless>`, with `ε = ε₀ ε_r` and `μ = μ₀ μ_r`. It reports
the signed residual from one. A finite residual with magnitude at most
`1e-11` holds. A larger magnitude fails and a non-finite result is
undecidable. Run `physis why em.wave-speed-c` to see the residual and limit.

With the CODATA 2018 printed values and exact SI `c`, the residual is
`−4.34 × 10⁻¹⁴` in binary64. Allowing half of each last printed decimal
digit gives a product residual range of approximately
`[−9.6694 × 10⁻¹², +9.5824 × 10⁻¹²]`. The comparison limit rounds this
print precision up. CODATA derives `ε₀ = 1/(μ₀c²)`, so agreement tests
internal consistency. An independent measurement of propagation would
require separate observations. [CODATA 2018, Table XXXI](https://physics.nist.gov/cuu/pdf/JPCRD2018CODATA.pdf#page=47) · [NIST archived values](https://physics.nist.gov/cuu/Constants/ArchiveASCII/allascii_2018.txt)

```sh
cargo run --quiet --locked -p physis -- --json --role explorer conditions \
  linear-medium em.wave-speed-c epsilon_r=1,1.0000000001,2.25
```

The three values give `holds`, `fails` and `fails`, respectively.
The former evaluator treated the middle value as vacuum. For a control
on the vacuum constants themselves, run
`cargo test -p physis-theory wave_speed_rejects_changed_typed_vacuum_constants`.
Raising the typed permittivity by one part in 10⁸ gives a residual of
`+9.99996 × 10⁻⁹` and fails.

## Knob → verdict

A linear medium with `n = √(ε_r μ_r) > 1` slows light below `c` and selects a
rest frame:

```
physis experiment em-vacuum
physis set linear-medium epsilon_r 1   # n → 1, wave-speed-c and lorentz-invariance flip to holds
physis hypothesize linear-medium       # add-tellegen and add-chiral are IR, not set
physis hypothesize maxwell-vacuum      # add-monopole, add-proca, flip-orientation, add-boundary are IR, not set
physis set ohm-circuit frequency_hz 1e10   # electrically short → lumped model fails
physis hypothesize ohm-circuit             # add-tline and add-flux are IR, not set
```

The knob turn `epsilon_r: 2.25 → 1` flips both `em.wave-speed-c` and
`em.lorentz-invariance` from `fails` to `holds`. That is orthogonal to
Tellegen mixing and Pasteur chirality: `em.constitutive-linear` still
holds after the knob turn, and fails on the `add-tellegen` or
`add-chiral` IR forks. Homogeneous Faraday
on Maxwell fails on the `add-monopole` IR fork and on the
`flip-orientation` IR fork (flux −2 while `d² = 0` holds), and is
inapplicable on the `add-boundary` IR fork. Massless Gauss
fails only on the `add-proca` IR fork. None is an `ε_r` knob and
none is a silent linear-medium install.

## Non-goals (this milestone)

- A PDE field solver or a numerical FDTD engine.
- Smooth differential forms. Discrete exterior calculus shipped separately
  (`specs/015-exterior-calculus.md`): the de Rham coboundary makes `d ∘ d = 0`
  exact on a simplicial complex, the algebra behind homogeneous `dF = 0`.
- Circuit theory (`ohm-circuit`) as a full SPICE engine or transmission-line
  PDE. The IR forks are a delay equation and a lumped Faraday residual,
  not a simulator.

## Related

- `specs/007-reuse-domains.md` — how domains are added
- `plans/004-m3-domain-reuse.md` — the milestone
