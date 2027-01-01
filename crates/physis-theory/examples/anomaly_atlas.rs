//! Count anomaly-free `U(1)_F` assignments and the sterile neutrinos they need.
use physis_theory::anomaly_atlas::{
    all_quadruples, all_triples, anomalies, atlas, four_excluded_mod_27, min_singlets, primitive,
    residual_counts, sweep_four, witnesses, MinSinglets, YF2,
};
use std::process::ExitCode;
use std::time::Instant;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let number = |i: usize| args.get(i).and_then(|s| s.parse::<i64>().ok());
    match (args.first().map(String::as_str), number(1), number(2)) {
        (Some("atlas"), Some(q @ 1..=20), None) => table(q),
        (Some("singlets"), Some(q @ 1..=20), None) => singlets(q),
        (Some("sweep"), Some(q @ 1..=20), Some(w @ 1..=1_000_000)) => sweep(q, w),
        (Some("four"), Some(a), Some(b)) => {
            let Some(h @ 0..=100_000) = number(3) else {
                return usage();
            };
            let found = all_quadruples(a, b, h);
            println!("{} quadruples with |charge| <= {h}", found.len());
            for s in found {
                println!("{s:?}");
            }
        }
        _ => return usage(),
    }
    ExitCode::SUCCESS
}

fn table(qmax: i64) {
    let mut scans = Vec::new();
    println!("qmax,sm,sm_symmetric,sm_nu,sm_nu_symmetric");
    for q in 0..=qmax {
        let start = Instant::now();
        scans.push(residual_counts(q, YF2));
        if let Some(r) = atlas(&scans, YF2).last() {
            println!(
                "{},{},{},{},{}",
                r.qmax, r.sm, r.sm_symmetric, r.sm_nu, r.sm_nu_symmetric
            );
        }
        eprintln!("qmax {q}: {:.2?}", start.elapsed());
    }
}

fn singlets(qmax: i64) {
    let scans: Vec<_> = (0..=qmax).map(|q| residual_counts(q, YF2)).collect();
    let prim = primitive(&scans);
    let zero_self_inverse = atlas(&scans, YF2)[qmax as usize - 1].sm_symmetric - 1;
    // [0, 1, 2, 3, 4, 5, four-or-five], up to overall sign.
    let mut models = [0u64; 7];
    let mut pairs = [0u64; 7];
    let (mut three_in_box, mut largest) = (0u64, (0i64, (0, 0), [0i64; 3]));
    let mut first_five: Option<(i64, i64)> = None;
    let work: Vec<_> = prim
        .iter()
        .filter(|(&(a, b), _)| (a, b) >= (-a, -b))
        .map(|(&r, &n)| (r, n))
        .collect();
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    let answers: Vec<_> = std::thread::scope(|scope| {
        let parts: Vec<_> = (0..workers)
            .map(|w| {
                let work = &work;
                scope.spawn(move || {
                    let part = work.iter().skip(w).step_by(workers);
                    part.map(|&((a, b), n)| {
                        let r = min_singlets(-a, -b, 60, 2_000);
                        ((a, b), n, r.expect("integer charges give A = B mod 6"))
                    })
                    .collect::<Vec<_>>()
                })
            })
            .collect();
        parts
            .into_iter()
            .flat_map(|p| p.join().expect("a worker panicked"))
            .collect()
    });
    for ((a, b), n, r) in answers {
        let n = if (a, b) == (0, 0) {
            (n + zero_self_inverse) / 2
        } else {
            n
        };
        let k = match &r {
            MinSinglets::Exactly(s) => s.len(),
            MinSinglets::FourOrFive(_) => 6,
        };
        models[k] += n;
        pairs[k] += 1;
        if k == 5 {
            assert!(four_excluded_mod_27(a, b));
            if first_five.is_none_or(|(x, y)| (b.abs(), a.abs(), b) < (y.abs(), x.abs(), y)) {
                first_five = Some((a, b));
            }
        }
        if k == 3 {
            let all = all_triples(-a, -b).expect("three singlets are needed");
            let height = |t: &[i64; 3]| t.iter().map(|x| x.abs()).max().unwrap_or(0);
            if all.iter().any(|t| height(t) <= qmax) {
                three_in_box += n;
            }
            for t in all {
                if (height(&t), (a, b)) > (largest.0, largest.1) {
                    largest = (height(&t), (a, b), t);
                }
            }
        }
    }
    let total: u64 = models.iter().sum();
    println!("qmax {qmax}: {total} coprime SM assignments up to sign and generation order");
    println!("needed,models,percent,residuals");
    for (k, label) in ["0", "1", "2", "3", "4", "5", "4 or 5"].iter().enumerate() {
        println!(
            "{label},{},{:.4},{}",
            models[k],
            100.0 * models[k] as f64 / total as f64,
            pairs[k]
        );
    }
    println!("needing 3 with a completion inside |charge| <= {qmax}: {three_in_box}");
    println!(
        "largest charge in any 3-singlet completion: {} for residual {:?}: {:?}",
        largest.0, largest.1, largest.2
    );
    if let Some(r) = first_five {
        if let (Some(sm), Some(MinSinglets::Exactly(nu))) = (
            witnesses(qmax, r, 1).first(),
            min_singlets(-r.0, -r.1, 1, 1),
        ) {
            println!("five needed: residual {r:?}, Q,u^c,d^c,L,e^c = {sm:?}, singlets {nu:?}");
            assert_eq!(anomalies(sm, &nu), [0; 6]);
        }
    }
}

/// Retry every undecided residual with one charge up to `wmax`, others unbounded.
fn sweep(qmax: i64, wmax: i64) {
    let scans: Vec<_> = (0..=qmax).map(|q| residual_counts(q, YF2)).collect();
    let undecided: Vec<_> = primitive(&scans)
        .into_iter()
        .filter(|&((a, b), _)| (a, b) >= (-a, -b))
        .filter(|&((a, b), _)| {
            matches!(
                min_singlets(-a, -b, 60, 2_000),
                Some(MinSinglets::FourOrFive(_))
            )
        })
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let found = std::sync::Mutex::new(Vec::new());
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(&((a, b), n)) = undecided.get(i) else {
                    break;
                };
                let four = sweep_four(-a, -b, wmax).expect("products stay within u64");
                if let Some(s) = four {
                    let cubes: i128 = s.iter().map(|&x| (x as i128).pow(3)).sum();
                    assert_eq!((s.iter().sum::<i64>(), cubes), (-a, -b as i128));
                }
                found
                    .lock()
                    .expect("a worker panicked")
                    .push(((a, b), n, four));
            });
        }
    });
    let mut found = found.into_inner().expect("a worker panicked");
    found.sort();
    let (mut models, mut residuals, mut smallest) = (0u64, 0usize, 0i64);
    for (r, n, four) in &found {
        match four {
            Some(s) => {
                models += n;
                residuals += 1;
                smallest = smallest.max(s.iter().map(|x| x.abs()).min().unwrap_or(0));
            }
            None => println!("unresolved {} {} {n}", r.0, r.1),
        }
    }
    let total: u64 = found.iter().map(|x| x.1).sum();
    println!(
        "qmax {qmax}, one charge up to {wmax}: four neutrinos found for {models} of {total} \
         undecided assignments ({residuals} of {} residuals); largest smallest charge {smallest}",
        found.len()
    );
}

fn usage() -> ExitCode {
    eprintln!(
        "use atlas <qmax 1..20>, singlets <qmax 1..20>, sweep <qmax 1..20> <wmax>, \
         or four <sum> <cube sum> <height>"
    );
    ExitCode::FAILURE
}
