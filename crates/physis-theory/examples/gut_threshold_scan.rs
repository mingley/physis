//! Print the threshold and two-loop scan quoted in specs/013.
//! `cargo run --release -p physis-theory --example gut_threshold_scan`

use physis_data::pdg_2022_alpha_s_mz;
use physis_theory::gut_threshold::{Bound, Shift, ThresholdModel, HEAVY_SPLIT};

fn row(model: &ThresholdModel, name: &str, s: Shift) {
    let data = pdg_2022_alpha_s_mz().statistical;
    let a = model
        .running()
        .predicted_alpha3_mz_shifted_interval(s.total().to_interval());
    let verdict = if a.disjoint(data) {
        "outside"
    } else if data.contains(a) {
        "inside"
    } else {
        "overlaps"
    };
    let f = |b: Bound| format!("{:+.4}..{:+.4}", b.lo, b.hi);
    println!(
        "| {name} | {} | {} | {} | {} | {} | {:.4}..{:.4} | {verdict} |",
        f(s.light),
        f(s.heavy),
        f(s.gauge2),
        f(s.top),
        f(s.total()),
        a.lo.to_f64(),
        a.hi.to_f64()
    );
}

fn main() {
    for susy in [true, false] {
        let model = ThresholdModel::new(susy);
        let need = model.needed_shift();
        println!("\nsupersymmetric={susy}");
        println!(
            "one-loop alpha_s {:.10}..{:.10}; S to touch or cover data {:+.6}..{:+.6}",
            model.running().predicted_alpha3_mz_interval().lo.to_f64(),
            model.running().predicted_alpha3_mz_interval().hi.to_f64(),
            need.lo.to_f64(),
            need.hi.to_f64()
        );
        println!("d S / d ln M:");
        for f in model.light_multiplets() {
            println!("  {:<14} {:+.4}", f.name, model.light_coefficient(f).lo);
        }
        for g in model.heavy_groups() {
            println!("  {:<14} {:+.4}", g[0].name, model.heavy_coefficient(g).lo);
        }
        let first = model.shift(&model.degenerate(91.1876, 0.5));
        println!(
            "scheme matching {:+.6}..{:+.6}",
            first.scheme.lo, first.scheme.hi
        );
        println!("| case | superpartners | heavy | two-loop gauge | top | S | alpha_s | vs data |");
        println!("|---|---|---|---|---|---|---|---|");
        let masses: &[f64] = if susy {
            &[91.1876, 300.0, 1000.0, 2000.0, 3000.0, 5000.0, 10_000.0]
        } else {
            &[91.1876]
        };
        for &mass in masses {
            let s = model.shift(&model.degenerate(mass, 0.5));
            row(&model, &format!("all at {mass} GeV"), s);
        }
        if susy {
            for split in [0.1, 0.3, 0.5, 0.7, 2.0, 10.0] {
                let mut p = model.degenerate(1000.0, 0.5);
                *p.heavy.last_mut().unwrap() = Bound::point(split).ln();
                row(
                    &model,
                    &format!("1 TeV, color triplet x{split}"),
                    model.shift(&p),
                );
            }
            row(
                &model,
                "box 1-10 TeV, no heavy split",
                model.shift(&model.mass_box((1000.0, 10_000.0), 1.0)),
            );
            row(
                &model,
                "box 1-10 TeV, heavy x10",
                model.shift(&model.mass_box((1000.0, 10_000.0), HEAVY_SPLIT)),
            );
        } else {
            for split in [1e2, 1e3, 1e4] {
                row(
                    &model,
                    &format!("heavy x{split}"),
                    model.shift(&model.mass_box((91.1876, 1e4), split)),
                );
            }
        }
        row(&model, "declared box", model.shift(&model.declared_box()));
    }
}
