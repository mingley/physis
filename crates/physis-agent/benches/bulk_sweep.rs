//! Points per second: one `evaluate_all` + `diff_verdicts` per point, the
//! work `sweep` does, against the bulk engine on one core and on all.
//!
//! `cargo bench -p physis-agent --bench bulk_sweep`

use std::hint::black_box;
use std::time::Instant;

use physis_agent::bulk::{bulk_sweep_on, BulkAxis};
use physis_agent::Lab;
use physis_core::knob::KnobValue;
use physis_theory::critique::diff_verdicts;

const CASES: &[(&str, &[(&str, &str)])] = &[
    ("wilson-su3", &[("beta", "0.1..10/400000")]),
    (
        "type-iib",
        &[
            ("total_dim", "all"),
            ("observed_dim", "all"),
            ("flux_bits", "0..199"),
        ],
    ),
    ("planck", &[("temperature", "3000..8000/8000")]),
    ("general-relativity", &[("r_min", "2.1..9/8000")]),
    ("bell-test", &[("visibility", "0..1/8000")]),
];

fn main() {
    let lab = Lab::standard();
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    println!(
        "{:<20} {:>9} {:>12} {:>12} {:>12}",
        "theory",
        "points",
        "serial/s",
        "bulk x1/s",
        format!("bulk x{cores}/s")
    );
    for (id, axes) in CASES {
        let theory = lab.theory(id).expect("case names a live theory");
        let axes: Vec<_> = axes
            .iter()
            .map(|(knob, values)| BulkAxis {
                knob: (*knob).into(),
                values: (*values).into(),
            })
            .collect();
        let bulk = |threads| {
            let start = Instant::now();
            let report = bulk_sweep_on(theory, &[], &axes, false, threads).expect("legal grid");
            let points = black_box(report).points;
            (points, points as f64 / start.elapsed().as_secs_f64())
        };
        let (points, one) = bulk(1);
        let (_, all) = bulk(cores);

        let baseline = theory.evaluate_all();
        let live: KnobValue = theory.get(&axes[0].knob).expect("live knob");
        let start = Instant::now();
        let mut n = 0_u32;
        while start.elapsed().as_secs_f64() < 1.0 {
            let mut fork = theory.fork();
            fork.set(&axes[0].knob, live.clone())
                .expect("live value is legal");
            black_box(diff_verdicts(&baseline, &fork.evaluate_all()));
            n += 1;
        }
        let serial = f64::from(n) / start.elapsed().as_secs_f64();
        println!("{id:<20} {points:>9} {serial:>12.0} {one:>12.0} {all:>12.0}");
    }
}
