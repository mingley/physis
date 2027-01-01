# How many sterile neutrinos an anomaly-free U(1) needs

A new gauge symmetry `U(1)_F` acting differently on the three Standard Model
generations must cancel six anomalies. Sterile neutrinos, which carry only
the new charge, can repair two of them. This note counts the assignments
exactly and asks how many neutrinos each one needs.

Anomaly freedom is a necessary consistency condition. Nothing here checks
masses, mixing, flavour bounds, or the running of the new coupling, so none of
these assignments is claimed to be a viable model.

## Results

1. **A published claim has a counterexample.** For `B-L`,
   [arXiv:0706.0473](https://arxiv.org/abs/0706.0473) says the only integer
   solutions with four right-handed neutrinos are the three-neutrino ones
   plus a zero charge. Four nonzero integers work, in units where the usual
   solution is `{1, 1, 1}`:

   ```text
   {-1400, -1305, 1339, 1369}    sum = 3    sum of cubes = 3
   ```

   This is the smallest example: an exhaustive search finds no other with
   every charge at most 1400 in size, and one more, `{-1805, -1421, 1429,
   1800}`, up to 20000. Infinitely many exist (proof below). Four
   *fractional* charges were already known: arXiv:1709.08417 uses
   `{1/3, 2/3, 2/3, 4/3}` up to sign.

2. **Five integer-charged neutrinos always suffice, and sometimes five are
   necessary.** A congruence modulo 27 rules out four for some
   assignments. The smallest case has every Standard Model charge equal to
   `±1`.

3. **Most assignments need exactly four, often with enormous charges.** Among
   the 261,958,503 assignments with coprime charges up to 10, 21.6% can be
   completed with three or fewer, 6.0% need five, and 69.9% need exactly
   four. For 2.5% the answer is still open. Some four-neutrino completions
   need charges more than 1,000 digits long, though every Standard Model
   charge is at most 10.

4. **The published counts reproduce and extend.** All 40 numbers in tables 2
   and 3 of [arXiv:1812.04602](https://arxiv.org/abs/1812.04602) match. Six
   further rows are below.

## Setup

Fields are left-handed: `Q, u^c, d^c, L, e^c`, with multiplicities
`6, 3, 3, 2, 1` and `6Y = 1, -4, 2, -3, 6`, three generations each. The Standard
Model charges must cancel `SU(3)²F`, `SU(2)²F`, `Y²F` and `YF²` themselves.
They leave a residual `A = Σ m F` and `B = Σ m F³`. Singlet charges `n_i` must
satisfy `Σ n_i = -A` and `Σ n_i³ = -B`.

- **Bound:** every Standard Model charge is an integer with `|F| ≤ Qmax`.
- **Quotiented:** permutations of generations within each species, overall
  sign, and common integer factors.
- **Not quotiented:** adding a multiple of hypercharge. Assignments related by
  `F → aF + bY` are counted separately, as in the published tables.
- **Singlet charges** are nonzero integers of any size, in the unit where the
  Standard Model charges are coprime.

That last unit matters. Rescaling the whole model by 3 allows neutrino
charges in thirds and can lower the number needed. The `±1` example below needs
five in integer units and four in thirds: scaled by 3, `{4, 12, 23, -24}`
cancels it up to overall sign.

## Counts

| Qmax | SM only | SM + 3 neutrinos | source |
|---:|---:|---:|---|
| 8 | 7,068 | 3,612,734 | matches published |
| 9 | 14,354 | 9,587,085 | matches published |
| 10 | 23,800 | 21,546,920 | matches published |
| 11 | 37,006 | 45,378,378 | this scan |
| 12 | 67,968 | 95,067,546 | this scan |
| 13 | 100,388 | 180,207,252 | this scan |
| 14 | 144,102 | 324,627,816 | this scan |
| 15 | 223,605 | 595,857,832 | this scan |
| 16 | 310,691 | 1,002,483,711 | this scan |

In this table neutrino charges also obey `|F| ≤ Qmax`, and the all-zero
assignment is included, following the published convention. The paper reports
24,748 seconds for its last row on a laptop. The rows through 10 take
under half a second on four cores here. That compares different hardware
and different algorithms: this scan counts by residual and does not list the
solutions.

## Neutrinos needed

Coprime Standard Model charges with `Qmax = 10`, zero assignment excluded:

| fewest neutrinos | assignments | share |
|---|---:|---:|
| 0 | 23,799 | 0.01% |
| 1 | 585,094 | 0.22% |
| 2 | 5,092,772 | 1.94% |
| 3 | 50,961,475 | 19.45% |
| 4 | 183,163,621 | 69.92% |
| 5 | 15,639,292 | 5.97% |
| 4 or 5, undecided | 6,492,450 | 2.48% |

Zero to three are decided with no bound on the neutrino charges. Five means
the modulo 27 rule excludes four. Four means a witness was found and checked
in exact integers. It was found in one of three stages, as the next
section describes.

Of the 50,961,475 assignments needing exactly three, only 12,896,598 have a
completion with neutrino charges at most 10. A scan that applies the same
bound to neutrinos misses the rest. The largest charge that any of them
needs or allows is 201.

## Settling four against five

After the congruence test, 21,599,907 assignments (14,958 residuals) were
undecided. Three searches, each finding charges the previous one misses:

| search | what is bounded | assignments settled | residuals |
|---|---|---:|---:|
| pair sums up to 60, differences up to 2,000 | all four charges, roughly | 168,056,164 | before this table |
| one charge up to 10,000, three unbounded | the smallest charge | 6,318,534 | 5,679 |
| pair sums up to 3,000, differences unbounded | one pair sum | 8,788,923 | 7,733 |
| still undecided | | 6,492,450 | 1,546 |

- **One charge fixed.** For each `w`, the other three charges come from
  factoring `(x+y)(y+z)(z+x) = ((a-w)³ - b + w³)/3`, so they are unbounded.
  No undecided residual has a solution with its smallest charge at most 100.
  The smallest found has smallest charge 221:
  `{-328, -328, 221, 391}` with sum -44 and cube sum -4772.
- **One pair sum fixed.** For pair sums `P` and `a - P`, the cube condition is
  a binary quadratic form `P m² + (a-P) n² = R`. PARI's `qfbsolve` and the
  Pell automorphisms give all its solutions for each `P`. The largest witness
  has 1,218 digits. This stage runs outside Rust
  ([pair_pell.py](pair_pell.py)), and each witness is checked in exact
  integers before it counts. It found four for all 200 residuals already
  settled by the previous stage that were tried as a control.

The 1,546 left are not spread evenly: 1,248 have `|A| ≤ 10`, and most have
`A ≡ 1, 2, 4 (mod 9)`. A sample of 323 was searched with pair sums up to 20,000
and none was settled. No local obstruction explains them:

- four charges reach every such residual modulo `2^14` and `3^9`;
- they also reach every residual modulo each prime up to 97.

Two explanations remain. The solutions may be astronomically large, as the
1,218-digit witnesses suggest, or there may be a global obstruction such as
an integral Brauer–Manin obstruction on the cubic surface
`x³ + y³ + z³ + (a-x-y-z)³ = b`. A first test with the quaternion algebra
`(-3a(a³-4b), x+y)` does not obstruct. This is the open question.

## Proofs

**Three or fewer is decidable.** For three charges with sum `a` and cube sum
`b`, `(x+y)(y+z)(z+x) = (a³-b)/3`. If the right side is nonzero, its divisors
give every solution. If it is zero, one charge equals `a` and one neutrino
already suffices.

**Five suffice.** For integers `a ≡ b (mod 6)`, put `m = (b-a³)/6`. Then
`{a, m+1, m-1, -m, -m}` has sum `a` and cube sum `a³ + 6m = b`. The congruence
always holds for anomaly residuals because `F³ ≡ F (mod 6)` term by term. The
identity is the classical one for multiples of 6 as sums of four cubes.

**Four can be impossible.** Cubes are `0, ±1 (mod 9)`, following the
charge modulo 3. If `b ≡ 4 (mod 9)`, four cubes reach it only when every charge
is `1 (mod 3)`. Write each as `1 + 3u`. Then `a = 4 + 3U` and
`b ≡ 4 + 9U = 3a - 8 (mod 27)`, where `U = Σ u`. So `b ≡ 4 (mod 9)` with
`b ≢ 3a - 8 (mod 27)` excludes four. The mirror case is `b ≡ 5 (mod 9)` with
`b ≢ 3a + 8 (mod 27)`. A test checks this rule against all quadruples modulo 27.

**Example.** Take `Q = u^c = e^c = (-1, -1, 1)` and `d^c = L = (1, 1, 1)`. The
residual is `(5, 5)`, and `5 ≢ 3·5 + 8 (mod 27)`, so four integer neutrinos
cannot work. Five of charge `-1` do.

**Infinitely many four-neutrino `B-L` solutions.** Split the charges into
pairs with sums 34 and -31 and differences `m, n`. The conditions become
`34m² - 31n² = -3167`, solved by `(2644, 2769)`. If `x² - 1054y² = 1`, then
`(xm + 31yn, xn + 34ym)` is another solution. Since 1054 is not a square, there
are infinitely many such `(x, y)` with `y` even, which preserves parity and
hence integer charges. The next one has 19-digit charges.

## Controls

- Changing the sign of the `u^c` term in `YF²` misses the published counts.
- Moving one of the four `B-L` charges by one unit breaks cancellation.
- At `Qmax = 1` the scan equals a direct loop that evaluates all anomalies
  field by field and shares none of the scan's algebra.
- The minimum for small residuals is compared with a box search.

## What is and is not new

On 2027-01-01 every paper INSPIRE lists as citing arXiv:0706.0473 (147),
hep-ph/0510181 (103), arXiv:2012.04139 (9) or arXiv:1812.04602 (127) was
screened by title and abstract. The screen looked for four neutrinos,
minimum neutrino counts, sums of cubes and integer solutions. None reports
an integer four-neutrino `B-L` solution, a minimum neutrino count, or a
modulo 27 rule. The closest is
[arXiv:1907.10018](https://arxiv.org/abs/1907.10018), which uses four
neutrinos with `B-L` charges `-2, -2, (1 ± √17)/2`, which are irrational.
Recent work on integral Hasse failures for cubic surfaces
([arXiv:2311.10008](https://arxiv.org/abs/2311.10008),
[arXiv:2407.16315](https://arxiv.org/abs/2407.16315)) treats diagonal and
Markoff-type surfaces, not this one.

Earlier web searches, including arXiv listings, on 2026-12-31 found
no earlier integer four-neutrino `B-L` solution, no modulo 27 obstruction for
sterile neutrinos, no classification by minimum number, and no counts beyond
`Qmax = 10`. That is a limited search, not proof of priority.

Known before this note:

- [hep-ph/0510181](https://arxiv.org/abs/hep-ph/0510181) proves that singlets
  can always complete arbitrary quark and lepton charges, and reduces
  one example to five.
- [arXiv:2012.04139](https://arxiv.org/abs/2012.04139) treats three
  right-handed neutrinos with generation-independent charges.
- [arXiv:1905.13729](https://arxiv.org/abs/1905.13729) gives the general
  solution for `Σ z = Σ z³ = 0`.

The published wording was read through an automated page reader, not from
the typeset PDF. Check the passage on `N_R = 4` before citing the
counterexample against it.

Open here: whether the remaining 1,546 residuals admit four charges.

## Replay

```bash
cargo test -p physis-theory anomaly_atlas
cargo run --release -p physis-theory --example anomaly_atlas -- atlas 16
cargo run --release -p physis-theory --example anomaly_atlas -- singlets 10
cargo run --release -p physis-theory --example anomaly_atlas -- four 3 3 20000
cargo run --release -p physis-theory --example anomaly_atlas -- four 15 135 100
cargo run --release -p physis-theory --example anomaly_atlas -- sweep 10 10000 > sweep.txt
grep unresolved sweep.txt | python3 -I docs/research/sterile-neutrino-count/pair_pell.py 3000
```

The sweep takes about seven minutes on four cores. The Pell stage takes
about three minutes when the input is split across four processes.
