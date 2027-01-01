"""Find four integers with a given sum and sum of cubes, of any size.

Reads lines "A B n" (an anomaly residual and its model count, as printed by
`anomaly_atlas -- sweep`) and looks for four singlet charges with sum -A and
cube sum -B. Each answer is checked in exact integers before it is printed.

Pair the charges as (P+m)/2, (P-m)/2, (Q+n)/2, (Q-n)/2 with Q = a - P. The
cube sum becomes P m^2 + Q n^2 = (4b - P^3 - Q^3)/3, a binary quadratic
form. PARI's qfbsolve gives its solutions up to automorphisms, and the
automorphisms come from the Pell equation t^2 - (-AC) u^2 = 1. Every |P| up
to PMAX is tried. A miss says nothing about larger P.

Needs PARI through cypari2 (pip install cypari2). Not part of CI.
Usage: python3 pair_pell.py PMAX < residuals.txt
"""

import math
import sys

import cypari2

pari = cypari2.Pari()


def representations(A, C, R):
    """Solutions (x, y) of A x^2 + C y^2 = R, up to automorphisms."""
    g = math.gcd(A, C)
    if R % g:
        return []
    A, C, R = A // g, C // g, R // g
    if -A * C > 0 and math.isqrt(-A * C) ** 2 == -A * C:
        # The form factors: (A x - k y)(A x + k y) = A R.
        k, N, out = math.isqrt(-A * C), A * R, []
        for d in map(int, pari.divisors(abs(N))):
            for d1 in (d, -d):
                d2 = N // d1
                if (d1 + d2) % (2 * A) == 0 and (d2 - d1) % (2 * k) == 0:
                    out.append(((d1 + d2) // (2 * A), (d2 - d1) // (2 * k)))
        return out
    if A < 0 and C < 0:
        A, C, R = -A, -C, -R
    if A > 0 and C > 0 and R < 0:
        return []
    return [(int(s[0]), int(s[1])) for s in pari.qfbsolve(pari.Qfb(A, 0, C), R, 3)]


def automorphs(A, C):
    """Powers of the generator of proper automorphs of A x^2 + C y^2.

    Twelve powers cover every class modulo 2, which is all the parity test
    below can see.
    """
    g = math.gcd(A, C)
    A, C = A // g, C // g
    D = -A * C
    mats = [(1, 0, 0, 1)]
    if D <= 0 or math.isqrt(D) ** 2 == D:
        return mats
    t, u = map(int, pari("my(e=quadunit(%d)); [real(e), imag(e)]" % (4 * D)))
    if t * t - D * u * u == -1:
        t, u = t * t + D * u * u, 2 * t * u
    assert t * t - D * u * u == 1
    m = (t, -C * u, A * u, t)
    for _ in range(12):
        p = mats[-1]
        mats.append((p[0] * m[0] + p[1] * m[2], p[0] * m[1] + p[1] * m[3],
                     p[2] * m[0] + p[3] * m[2], p[2] * m[1] + p[3] * m[3]))
    return mats


def four(a, b, pmax):
    """Four nonzero integers with sum a and cube sum b, or None."""
    for P in range(-pmax, pmax + 1):
        Q = a - P
        R = 4 * b - P ** 3 - Q ** 3
        if P == 0 or Q == 0 or R % 3 or R == 0:
            continue
        R //= 3
        sols = representations(P, Q, R)
        if not sols:
            continue
        for m0, n0 in sols:
            for x in automorphs(P, Q):
                m, n = x[0] * m0 + x[1] * n0, x[2] * m0 + x[3] * n0
                if (m - P) % 2 or (n - Q) % 2:
                    continue
                s = sorted([(P + m) // 2, (P - m) // 2, (Q + n) // 2, (Q - n) // 2])
                assert sum(s) == a and sum(v ** 3 for v in s) == b
                if 0 not in s:
                    return P, s
    return None


if __name__ == "__main__":
    pmax = int(sys.argv[1])
    for line in sys.stdin:
        A, B, n = map(int, line.split()[-3:])
        found = four(-A, -B, pmax)
        if found:
            print("found", A, B, n, found[0], found[1], flush=True)
        else:
            print("unresolved", A, B, n, flush=True)
