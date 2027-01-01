//! Exact counts of anomaly-free flavour-dependent `U(1)_F` charge
//! assignments for three Standard Model generations, and the number of
//! sterile neutrinos each assignment needs.
//!
//! Everything here is integer arithmetic. Fields are left-handed Weyl
//! multiplets, so right-handed fields enter as conjugates. Anomaly freedom is
//! a necessary consistency condition; it does not make a model viable.
//!
//! Definitions, proofs, bounds and literature:
//! `docs/research/sterile-neutrino-count/RESULT.md`.

use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Mutex;

/// Multiplicity and `6Y` of the left-handed fields `Q, u^c, d^c, L, e^c`.
pub const SPECIES: [(i64, i64); 5] = [(6, 1), (3, -4), (3, 2), (2, -3), (1, 6)];

/// The five Standard Model species, three generations each.
pub type Charges = [[i64; 3]; 5];

/// Sums a set of singlets must cancel: `(Σ m F, Σ m F³)` over the SM fields.
pub type Residual = (i64, i64);

/// Number of assignments for each singlet residual.
pub type ResidualCounts = BTreeMap<Residual, u64>;

/// `[SU(3)²F, SU(2)²F, Y²F, YF², grav²F, F³]` with `6Y` in place of `Y`.
///
/// Evaluated field by field from [`SPECIES`]. The scan solves the first four
/// analytically, so this is the independent check on each witness.
pub fn anomalies(sm: &Charges, singlets: &[i64]) -> [i64; 6] {
    let mut a = [0; 6];
    for (i, (triple, (m, y))) in sm.iter().zip(SPECIES).enumerate() {
        for &f in triple {
            a[0] += [2, 1, 1, 0, 0][i] * f;
            a[1] += [3, 0, 0, 1, 0][i] * f;
            a[2] += m * y * y * f;
            a[3] += m * y * f * f;
            a[4] += m * f;
            a[5] += m * f * f * f;
        }
    }
    for &f in singlets {
        a[4] += f;
        a[5] += f * f * f;
    }
    a
}

/// Sorted charge triples in `[-qmax, qmax]`, bucketed by their sum.
/// Entries are `(Σ F², Σ F³)`; bucket `s` is at index `s + 3 qmax`.
fn triples(qmax: i64) -> Vec<Vec<(i64, i64)>> {
    let mut buckets = vec![Vec::new(); (6 * qmax + 1) as usize];
    for a in -qmax..=qmax {
        for b in a..=qmax {
            for c in b..=qmax {
                buckets[(a + b + c + 3 * qmax) as usize]
                    .push((a * a + b * b + c * c, a * a * a + b * b * b + c * c * c));
            }
        }
    }
    buckets
}

/// Count every assignment with `|F| <= qmax` that cancels the four anomalies
/// not involving singlets, grouped by the residual left for singlets.
///
/// Generation permutations are quotiented; overall sign and common factors
/// are not. `yf2` holds the five relative coefficients of the `Y F²` anomaly:
/// pass [`YF2`] for the Standard Model, or a mutation as a negative control.
pub fn residual_counts(qmax: i64, yf2: [i64; 5]) -> ResidualCounts {
    assert!((0..=40).contains(&qmax), "qmax must be in 0..=40");
    let t = triples(qmax);
    let bucket = |s: i64| -> &[(i64, i64)] {
        if s.abs() <= 3 * qmax {
            &t[(s + 3 * qmax) as usize]
        } else {
            &[]
        }
    };
    let bmax = 45 * qmax.pow(3);
    let smax = 3 * qmax * qmax;
    let xmax = (yf2[0].abs() + yf2[1].abs()) * smax;
    // A = -4 Σ F_Q - Σ F_u. The map F -> -F sends A to -A, so A < 0 is mirrored.
    let next = AtomicI64::new(0);
    let out = Mutex::new(ResidualCounts::new());
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                let mut hist = vec![0u64; (2 * bmax + 1) as usize];
                let mut left = vec![Vec::new(); (2 * xmax + 1) as usize];
                loop {
                    let a = next.fetch_add(1, Ordering::Relaxed);
                    if a > 15 * qmax {
                        break;
                    }
                    hist.fill(0);
                    for q in -3 * qmax..=3 * qmax {
                        let u = -a - 4 * q;
                        // The three linear mixed anomalies fix the other sums.
                        let (ds, ls, es) = (bucket(-2 * q - u), bucket(-3 * q), bucket(2 * q - u));
                        let us = bucket(u);
                        if us.is_empty() || ds.is_empty() || ls.is_empty() || es.is_empty() {
                            continue;
                        }
                        left.iter_mut().for_each(Vec::clear);
                        for &(q2, q3) in bucket(q) {
                            for &(u2, u3) in us {
                                left[(yf2[0] * q2 + yf2[1] * u2 + xmax) as usize]
                                    .push(6 * q3 + 3 * u3);
                            }
                        }
                        for &(d2, d3) in ds {
                            for &(l2, l3) in ls {
                                for &(e2, e3) in es {
                                    let need = -(yf2[2] * d2 + yf2[3] * l2 + yf2[4] * e2);
                                    if need.abs() > xmax {
                                        continue;
                                    }
                                    let b = 3 * d3 + 2 * l3 + e3 + bmax;
                                    for &x in &left[(need + xmax) as usize] {
                                        hist[(b + x) as usize] += 1;
                                    }
                                }
                            }
                        }
                    }
                    let mut out = out.lock().expect("a scan worker panicked");
                    for (i, &n) in hist.iter().enumerate().filter(|(_, &n)| n > 0) {
                        let b = i as i64 - bmax;
                        out.insert((a, b), n);
                        if a > 0 {
                            out.insert((-a, -b), n);
                        }
                    }
                }
            });
        }
    });
    out.into_inner().expect("a scan worker panicked")
}

/// `m · 6Y / 6` for each species: the `Y F²` anomaly coefficients.
pub const YF2: [i64; 5] = [1, -2, 1, -1, 1];

fn mobius(mut n: i64) -> i64 {
    let mut mu = 1;
    let mut p = 2;
    while n > 1 {
        if n % p == 0 {
            n /= p;
            if n % p == 0 {
                return 0;
            }
            mu = -mu;
        }
        p += 1;
    }
    mu
}

/// Counts of solutions up to generation permutations, overall sign and common
/// rescaling, for one charge bound. Conventions of arXiv:1812.04602, tables
/// 2 and 3; the all-zero solution is included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AtlasRow {
    /// Bound on every charge.
    pub qmax: i64,
    /// Inequivalent solutions with all three neutrino charges zero.
    pub sm: u64,
    /// Of those, the ones equal to their own charge inverse.
    pub sm_symmetric: u64,
    /// Inequivalent solutions with three neutrinos, `|F| <= qmax`.
    pub sm_nu: u64,
    /// Of those, the ones equal to their own charge inverse.
    pub sm_nu_symmetric: u64,
}

/// Charge-inversion-symmetric assignments: every species is `{-a, 0, a}`.
fn symmetric(qmax: i64, yf2: [i64; 5]) -> u64 {
    let mut n = 0;
    let r = || 0..=qmax;
    for (q, u, d) in r().flat_map(|q| r().flat_map(move |u| r().map(move |d| (q, u, d)))) {
        for (l, e) in r().flat_map(|l| r().map(move |e| (l, e))) {
            let f = [q, u, d, l, e];
            if (0..5).map(|i| yf2[i] * f[i] * f[i]).sum::<i64>() == 0 {
                n += 1;
            }
        }
    }
    n
}

/// Build the published table through `scans.len() - 1`, where `scans[q]` is
/// [`residual_counts`] at bound `q` with the same `yf2`.
pub fn atlas(scans: &[ResidualCounts], yf2: [i64; 5]) -> Vec<AtlasRow> {
    // Raw counts by bound: [SM, SM symmetric, SM+3nu, SM+3nu symmetric].
    let raw: Vec<[i64; 4]> = scans
        .iter()
        .enumerate()
        .map(|(q, scan)| {
            let q = q as i64;
            let mut nu: HashMap<Residual, u64> = HashMap::new();
            for (i, bucket) in triples(q).iter().enumerate() {
                for &(_, cube) in bucket {
                    *nu.entry((3 * q - i as i64, -cube)).or_default() += 1;
                }
            }
            let with_nu: u64 = scan
                .iter()
                .map(|(r, n)| n * nu.get(r).copied().unwrap_or(0))
                .sum();
            let sym = symmetric(q, yf2);
            [
                scan.get(&(0, 0)).copied().unwrap_or(0),
                sym,
                with_nu,
                sym * (q as u64 + 1),
            ]
            .map(|n| n as i64)
        })
        .collect();
    (1..scans.len() as i64)
        .map(|q| {
            // Möbius inversion removes common factors; `- 1` sets zero aside.
            let p: [i64; 4] = std::array::from_fn(|c| {
                (1..=q)
                    .map(|d| mobius(d) * (raw[(q / d) as usize][c] - 1))
                    .sum()
            });
            AtlasRow {
                qmax: q,
                sm: ((p[0] + p[1]) / 2 + 1) as u64,
                sm_symmetric: (p[1] + 1) as u64,
                sm_nu: ((p[2] + p[3]) / 2 + 1) as u64,
                sm_nu_symmetric: (p[3] + 1) as u64,
            }
        })
        .collect()
}

/// Restrict the last scan to assignments whose SM charges are coprime.
/// The all-zero assignment is dropped; both overall signs are kept.
pub fn primitive(scans: &[ResidualCounts]) -> ResidualCounts {
    let q = scans.len() as i64 - 1;
    let mut signed: BTreeMap<Residual, i64> = BTreeMap::new();
    for d in 1..=q {
        let mu = mobius(d);
        for (&(a, b), &n) in &scans[(q / d) as usize] {
            let n = n as i64 - i64::from((a, b) == (0, 0));
            // The zero assignment always has residual (0, 0), so this drops it.
            *signed.entry((a * d, b * d * d * d)).or_default() += mu * n;
        }
    }
    signed
        .into_iter()
        .filter(|&(_, n)| n != 0)
        .map(|(r, n)| (r, u64::try_from(n).expect("Möbius count is negative")))
        .collect()
}

/// How many nonzero integer charges have a given sum and sum of cubes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MinSinglets {
    /// Exactly this many, with a witness.
    Exactly(Vec<i64>),
    /// Four or five: the witness has five, no four were found within the
    /// search effort, and no congruence excludes four.
    FourOrFive(Vec<i64>),
}

fn exact_sqrt(n: i128) -> Option<i64> {
    if n < 0 {
        return None;
    }
    let mut r = (n as f64).sqrt() as i128;
    while r * r > n {
        r -= 1;
    }
    while (r + 1) * (r + 1) <= n {
        r += 1;
    }
    (r * r == n).then(|| i64::try_from(r).ok()).flatten()
}

/// Two integers with this sum and product.
fn pair(sum: i64, product: i128) -> Option<(i64, i64)> {
    let (sum, r) = (
        sum as i128,
        exact_sqrt(sum as i128 * sum as i128 - 4 * product)? as i128,
    );
    // r² ≡ sum² (mod 4), so the halves are integers.
    Some((
        i64::try_from((sum - r) / 2).ok()?,
        i64::try_from((sum + r) / 2).ok()?,
    ))
}

/// Every integer triple with sum `a` and cube sum `b`, sorted.
///
/// Uses `(x+y)(y+z)(z+x) = (a³ - b)/3`. The product is finite and nonzero
/// unless `b = a³`, when `{a, t, -t}` works for every `t` and `None` is
/// returned. The list is therefore complete with no bound on the charges.
pub fn all_triples(a: i64, b: i64) -> Option<Vec<[i64; 3]>> {
    let diff = (a as i128).pow(3) - b as i128;
    if diff == 0 {
        return None;
    }
    let mut out = Vec::new();
    if diff % 3 != 0 {
        return Some(out);
    }
    let n = diff / 3;
    let mut u = 1i128;
    // Some factor has absolute value at most |n|^(1/3).
    while u * u * u <= n.abs() {
        if n % u == 0 {
            for s in [u, -u] {
                if let Some((v, w)) = pair(2 * a - s as i64, n / s) {
                    let mut t = [a - s as i64, a - v, a - w];
                    t.sort_unstable();
                    out.push(t);
                }
            }
        }
        u += 1;
    }
    out.sort_unstable();
    out.dedup();
    Some(out)
}

/// True when no four integers have sum `a` and cube sum `b`, by residues.
///
/// If `b ≡ ±4 (mod 9)`, four cubes force every charge to be `±1 (mod 3)` with
/// one sign, and then `b ≡ 3a ∓ 8 (mod 27)`.
pub fn four_excluded_mod_27(a: i64, b: i64) -> bool {
    match b.rem_euclid(9) {
        4 => (b - 3 * a + 8).rem_euclid(27) != 0,
        5 => (b - 3 * a - 8).rem_euclid(27) != 0,
        _ => false,
    }
}

/// Five charges with sum `a` and cube sum `b`; they exist iff `a ≡ b (mod 6)`.
pub fn five(a: i64, b: i64) -> Option<[i64; 5]> {
    let gap = b as i128 - (a as i128).pow(3);
    let m = i64::try_from(gap / 6).ok()?;
    (gap % 6 == 0).then_some([a, m + 1, m - 1, -m, -m])
}

/// Search for four nonzero charges as two pairs with sums `p` and `a - p`.
/// Every `|p| <= pmax` and first difference up to `mmax` is tried.
pub fn find_four(a: i64, b: i64, pmax: i64, mmax: i64) -> Option<[i64; 4]> {
    for p in (1..=pmax).flat_map(|p| [p, -p]) {
        let q = a - p;
        // 3 (p m² + q n²) = 4b - p³ - q³ for pair differences m and n.
        let r = 4 * b as i128 - (p as i128).pow(3) - (q as i128).pow(3);
        if q == 0 || r % 3 != 0 {
            continue;
        }
        let r = r / 3;
        for m in (p.rem_euclid(2)..=mmax).step_by(2) {
            let rest = r - p as i128 * m as i128 * m as i128;
            if p > 0 && q > 0 && rest < 0 {
                break;
            }
            if rest % q as i128 != 0 {
                continue;
            }
            let Some(n) = exact_sqrt(rest / q as i128) else {
                continue;
            };
            if (n - q) % 2 != 0 {
                continue;
            }
            let mut s = [(p + m) / 2, (p - m) / 2, (q + n) / 2, (q - n) / 2];
            if s.contains(&0) {
                continue;
            }
            s.sort_unstable();
            return Some(s);
        }
    }
    None
}

fn mul_mod(a: u64, b: u64, m: u64) -> u64 {
    (a as u128 * b as u128 % m as u128) as u64
}

fn pow_mod(mut b: u64, mut e: u64, m: u64) -> u64 {
    let mut r = 1 % m;
    while e > 0 {
        if e & 1 == 1 {
            r = mul_mod(r, b, m);
        }
        b = mul_mod(b, b, m);
        e >>= 1;
    }
    r
}

/// Deterministic Miller-Rabin for every `u64`.
fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    for p in [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        if n % p == 0 {
            return n == p;
        }
    }
    let (mut d, mut r) = (n - 1, 0);
    while d % 2 == 0 {
        d /= 2;
        r += 1;
    }
    'witness: for a in [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        let mut x = pow_mod(a, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        for _ in 1..r {
            x = mul_mod(x, x, n);
            if x == n - 1 {
                continue 'witness;
            }
        }
        return false;
    }
    true
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// A nontrivial factor of an odd composite `n` (Pollard rho, Brent).
fn rho(n: u64) -> u64 {
    for c in 1.. {
        let f = |x: u64| (mul_mod(x, x, n) + c) % n;
        let (mut x, mut y, mut d) = (2u64, 2u64, 1u64);
        while d == 1 {
            x = f(x);
            y = f(f(y));
            d = gcd(x.abs_diff(y), n);
        }
        if d != n {
            return d;
        }
    }
    unreachable!()
}

fn factor_into(n: u64, out: &mut Vec<u64>) {
    if n == 1 {
        return;
    }
    if is_prime(n) {
        out.push(n);
        return;
    }
    for p in [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        if n % p == 0 {
            out.push(p);
            return factor_into(n / p, out);
        }
    }
    let d = rho(n);
    factor_into(d, out);
    factor_into(n / d, out);
}

/// Every positive divisor of `n > 0`.
fn divisors(n: u64) -> Vec<u64> {
    let mut primes = Vec::new();
    factor_into(n, &mut primes);
    primes.sort_unstable();
    let mut divs = vec![1u64];
    let mut i = 0;
    while i < primes.len() {
        let p = primes[i];
        let k = primes[i..].iter().take_while(|&&q| q == p).count();
        let len = divs.len();
        let mut pk = 1;
        for _ in 0..k {
            pk *= p;
            for j in 0..len {
                divs.push(divs[j] * pk);
            }
        }
        i += k;
    }
    divs
}

/// Four integers with sum `a` and cube sum `b`, one of them `|w| <= wmax`.
///
/// For each `w` the other three are found by factoring
/// `(x+y)(y+z)(z+x) = ((a-w)³ - b + w³)/3`, so they are unbounded: the
/// search is exhaustive over `w` alone. Returns `None` if a product would
/// leave the `u64` range.
pub fn sweep_four(a: i64, b: i64, wmax: i64) -> Option<Option<[i64; 4]>> {
    for w in (0..=wmax).flat_map(|w| [w, -w]).skip(1) {
        let s = (a - w) as i128;
        let n = s.pow(3) - (b as i128 - (w as i128).pow(3));
        if n % 3 != 0 {
            continue;
        }
        let n = n / 3;
        if n == 0 {
            if s != 0 {
                return Some(Some(sorted4([w, s as i64, 1, -1])));
            }
            continue;
        }
        let abs = u64::try_from(n.unsigned_abs()).ok()?;
        for d in divisors(abs) {
            for d in [d as i128, -(d as i128)] {
                // x + y = d, so z = s - d and (y+z) + (z+x) = 2s - d.
                let Ok(sum) = i64::try_from(2 * s - d) else {
                    continue;
                };
                if let Some((v, u)) = pair(sum, n / d) {
                    let t = [w as i128, s - d, s - v as i128, s - u as i128];
                    if let Ok(t) = t
                        .map(i64::try_from)
                        .into_iter()
                        .collect::<Result<Vec<_>, _>>()
                    {
                        return Some(Some(sorted4([t[0], t[1], t[2], t[3]])));
                    }
                }
            }
        }
    }
    Some(None)
}

fn sorted4(mut s: [i64; 4]) -> [i64; 4] {
    s.sort_unstable();
    s
}

/// Fewest nonzero integer charges with sum `a` and cube sum `b`.
///
/// Zero to three are decided exactly. `None` means `a ≢ b (mod 6)`, which no
/// set of integers satisfies.
pub fn min_singlets(a: i64, b: i64, pmax: i64, mmax: i64) -> Option<MinSinglets> {
    use MinSinglets::{Exactly, FourOrFive};
    let five = five(a, b)?;
    if (a, b) == (0, 0) {
        return Some(Exactly(vec![]));
    }
    let cube = (a as i128).pow(3);
    if b as i128 == cube {
        return Some(Exactly(vec![a]));
    }
    if a != 0 && (cube - b as i128) % (3 * a as i128) == 0 {
        if let Some((x, y)) = pair(a, (cube - b as i128) / (3 * a as i128)) {
            return Some(Exactly(vec![x, y]));
        }
    }
    if let Some(t) = all_triples(a, b).and_then(|t| t.first().copied()) {
        return Some(Exactly(t.to_vec()));
    }
    if four_excluded_mod_27(a, b) {
        return Some(Exactly(five.to_vec()));
    }
    Some(match find_four(a, b, pmax, mmax) {
        Some(s) => Exactly(s.to_vec()),
        None => FourOrFive(five.to_vec()),
    })
}

/// Every sorted integer quadruple in `[-height, height]` with sum `a`, cube
/// sum `b` and no cancelling pair. Exhaustive in the box.
pub fn all_quadruples(a: i64, b: i64, height: i64) -> Vec<[i64; 4]> {
    assert!(
        (0..=100_000).contains(&height),
        "height must be in 0..=100000"
    );
    let mut out = Vec::new();
    for w in -height..=height {
        for x in w..=height {
            let s = a - w - x;
            if s < 2 * x {
                break;
            }
            if s == 0 {
                continue; // the other two charges would cancel
            }
            let c = b - w * w * w - x * x * x;
            let num = s * s * s - c;
            if num % (3 * s) != 0 {
                continue;
            }
            if let Some((y, z)) = pair(s, (num / (3 * s)) as i128) {
                let set = [w, x, y, z];
                if y >= x
                    && z <= height
                    && !(w + x == 0 || w + y == 0 || w + z == 0 || x + y == 0 || x + z == 0)
                {
                    out.push(set);
                }
            }
        }
    }
    out
}

/// Every canonical SM assignment at bound `qmax` with this residual, up to
/// `limit`. Slow and direct; used to exhibit concrete models.
pub fn witnesses(qmax: i64, residual: Residual, limit: usize) -> Vec<Charges> {
    let mut by_sum: BTreeMap<i64, Vec<[i64; 3]>> = BTreeMap::new();
    for a in -qmax..=qmax {
        for b in a..=qmax {
            for c in b..=qmax {
                by_sum.entry(a + b + c).or_default().push([a, b, c]);
            }
        }
    }
    let empty = Vec::new();
    let get = |s: i64| by_sum.get(&s).unwrap_or(&empty);
    let mut out = Vec::new();
    for q in -3 * qmax..=3 * qmax {
        let u = -residual.0 - 4 * q;
        for &fq in get(q) {
            for &fu in get(u) {
                for &fd in get(-2 * q - u) {
                    for &fl in get(-3 * q) {
                        for &fe in get(2 * q - u) {
                            let sm = [fq, fu, fd, fl, fe];
                            if anomalies(&sm, &[]) == [0, 0, 0, 0, residual.0, residual.1] {
                                out.push(sm);
                                if out.len() == limit {
                                    return out;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scans(qmax: i64, yf2: [i64; 5]) -> Vec<ResidualCounts> {
        (0..=qmax).map(|q| residual_counts(q, yf2)).collect()
    }

    /// Tables 2 and 3 of arXiv:1812.04602.
    #[test]
    fn reproduces_published_atlas_counts() {
        let got: Vec<_> = atlas(&scans(4, YF2), YF2)
            .iter()
            .map(|r| (r.sm, r.sm_symmetric, r.sm_nu, r.sm_nu_symmetric))
            .collect();
        assert_eq!(
            got,
            [
                (8, 8, 38, 16),
                (22, 14, 358, 48),
                (82, 32, 4_116, 154),
                (251, 56, 24_552, 338)
            ]
        );
    }

    #[test]
    fn wrong_hypercharge_weight_misses_published_counts() {
        let mutated = [1, 2, 1, -1, 1];
        let rows = atlas(&scans(2, mutated), mutated);
        assert_ne!((rows[1].sm, rows[1].sm_nu), (22, 358));
    }

    /// Field-by-field enumeration that shares no algebra with the scan.
    #[test]
    fn scan_agrees_with_direct_enumeration() {
        let mut t = Vec::new();
        for a in -1..=1 {
            for b in a..=1 {
                for c in b..=1 {
                    t.push([a, b, c]);
                }
            }
        }
        let mut direct = ResidualCounts::new();
        for &q in &t {
            for &u in &t {
                for &d in &t {
                    for &l in &t {
                        for &e in &t {
                            let a = anomalies(&[q, u, d, l, e], &[]);
                            if a[..4] == [0; 4] {
                                *direct.entry((a[4], a[5])).or_default() += 1;
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(residual_counts(1, YF2), direct);
    }

    #[test]
    fn five_singlets_always_suffice_and_residue_rule_is_sharp() {
        // Brute-force residues of all quadruples, independent of the rule.
        let mut reachable = std::collections::BTreeSet::new();
        for w in 0..27i64 {
            for x in w..27 {
                for y in x..27 {
                    for z in y..27 {
                        let c = w.pow(3) + x.pow(3) + y.pow(3) + z.pow(3);
                        reachable.insert(((w + x + y + z) % 27, c % 27));
                    }
                }
            }
        }
        let mut excluded = 0;
        for a in 0..27 {
            for b in (0..27).filter(|b| (a - b) % 3 == 0) {
                let rule = four_excluded_mod_27(a, b);
                assert_eq!(rule, !reachable.contains(&(a, b)), "({a}, {b})");
                excluded += u32::from(rule);
            }
        }
        assert_eq!(excluded, 36);
        for a in -20..=20i64 {
            for b in -300..=300i64 {
                let got = five(a, b);
                assert_eq!(got.is_some(), (a - b) % 6 == 0);
                if let Some(s) = got {
                    assert_eq!(s.iter().sum::<i64>(), a);
                    assert_eq!(s.iter().map(|x| x.pow(3)).sum::<i64>(), b);
                }
            }
        }
    }

    #[test]
    fn minimum_matches_box_search() {
        for a in -6..=6i64 {
            for b in (-120..=120i64).filter(|b| (a - b) % 6 == 0) {
                let Some(MinSinglets::Exactly(s)) = min_singlets(a, b, 40, 400) else {
                    continue;
                };
                assert_eq!(s.iter().sum::<i64>(), a);
                assert_eq!(s.iter().map(|x| x.pow(3)).sum::<i64>(), b);
                assert!(s.is_empty() || s.len() == 5 || !s.contains(&0));
                let h = 60i64;
                let mut best = 5;
                for x in -h..=h {
                    for y in x..=h {
                        let z = a - x - y;
                        if x.pow(3) + y.pow(3) + z.pow(3) == b {
                            best = best.min([x, y, z].iter().filter(|&&v| v != 0).count());
                        }
                    }
                }
                assert!(s.len() <= best, "({a}, {b}): {s:?} against {best}");
            }
        }
    }

    /// B-L with three units: arXiv:0706.0473 lists {1,1,1} and {-5,4,4} for
    /// three neutrinos and states that no four nonzero integers work.
    #[test]
    fn b_minus_l_with_four_integer_neutrinos_exists() {
        assert_eq!(all_triples(3, 3).unwrap(), [[-5, 4, 4], [1, 1, 1]]);
        let four = [-1400, -1305, 1339, 1369];
        let b_minus_l = [[1; 3], [-1; 3], [-1; 3], [-3; 3], [3; 3]];
        let nu = four.map(|n: i64| 3 * n);
        assert_eq!(anomalies(&b_minus_l, &nu), [0; 6]);
        // Negative control: one charge off by one unit.
        assert_ne!(
            anomalies(&b_minus_l, &[nu[0], nu[1], nu[2], nu[3] + 3]),
            [0; 6]
        );
        // Below height 1400 only the three-neutrino solutions appear.
        let padded = [[-5, 0, 4, 4], [0, 1, 1, 1]];
        assert_eq!(all_quadruples(3, 3, 1399), padded);
        assert_eq!(all_quadruples(3, 3, 1400), [four, padded[0], padded[1]]);
    }

    /// Unbounded in three charges: finds what the pair search at
    /// `|p| <= 60` misses, and nothing where mod 27 forbids four.
    #[test]
    fn sweep_finds_large_four_neutrino_completions() {
        assert!(matches!(
            min_singlets(-44, -4772, 60, 2_000),
            Some(MinSinglets::FourOrFive(_))
        ));
        assert_eq!(sweep_four(-44, -4772, 220), Some(None));
        let four = sweep_four(-44, -4772, 221).unwrap().unwrap();
        assert_eq!(four, [-328, -328, 221, 391]);
        assert_eq!(sweep_four(-5, -5, 3_000), Some(None));
        assert_eq!(divisors(360).len(), 24);
        assert!(is_prime(18_446_744_073_709_551_557));
    }
}
