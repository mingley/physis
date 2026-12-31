//! physis — turn knobs on typed theories of reality.

use physis::{Journal, Lab, ResearchBudget, Role};
use physis_agent::Command;

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let opts = match extract_opts(&raw) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(2);
        }
    };

    let mut lab = Lab::standard();
    if let Some(path) = &opts.journal {
        match Journal::file(path) {
            // Persist this session's new events to the file; existing history
            // is loaded and replayed so `set` turns accumulate across process
            // runs into one coherent, replayable session.
            Ok(journal) => {
                *lab.journal_mut() = journal;
                lab.restore_from_journal();
            }
            Err(e) => {
                eprintln!("error: cannot open journal '{path}': {e}");
                std::process::exit(2);
            }
        }
    }
    // Role and budget gate the live command, not journal reconstitution.
    lab.set_role(opts.role);
    lab.set_budget(opts.budget);

    let cmd = match parse(&opts.args) {
        Ok(c) => c,
        Err(help) => {
            eprintln!("{help}");
            std::process::exit(if opts.args.is_empty() { 0 } else { 2 });
        }
    };
    let response = lab.exec(cmd);
    if opts.json {
        // Structured output for agents: the full typed response (matrix,
        // diffs, verdicts) as JSON, not just the human-readable text.
        match serde_json::to_string_pretty(&response) {
            Ok(s) => println!("{s}"),
            Err(e) => eprintln!("error: could not serialize response: {e}"),
        }
    } else {
        match &response {
            physis_agent::Response::Ok { text, .. } => print!("{text}"),
            physis_agent::Response::Err { message } => eprintln!("error: {message}"),
        }
    }
    std::process::exit(response.exit_code());
}

struct CliOpts {
    journal: Option<String>,
    json: bool,
    role: Role,
    budget: ResearchBudget,
    args: Vec<String>,
}

/// Strip leading global options. Options must precede the subcommand.
fn extract_opts(args: &[String]) -> Result<CliOpts, String> {
    let mut journal = None;
    let mut json = false;
    let mut role = Role::Lab;
    let mut budget = ResearchBudget::unlimited();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--journal" | "-j" if i + 1 < args.len() => {
                journal = Some(args[i + 1].clone());
                i += 2;
            }
            "--json" => {
                json = true;
                i += 1;
            }
            "--role" if i + 1 < args.len() => {
                let name = &args[i + 1];
                role = Role::parse(name).ok_or_else(|| {
                    format!(
                        "unknown role '{name}' (lab|explorer|formalizer|proof-searcher|falsifier|reviewer|auditor|replication-agent|empirical-analyst|numerical-verifier|provenance-auditor|encoding-auditor|judge)"
                    )
                })?;
                i += 2;
            }
            "--budget" if i + 1 < args.len() => {
                budget = ResearchBudget::parse(&args[i + 1])?;
                i += 2;
            }
            _ => break,
        }
    }
    Ok(CliOpts {
        journal,
        json,
        role,
        budget,
        args: args[i..].to_vec(),
    })
}

fn parse(args: &[String]) -> Result<Command, String> {
    if args.is_empty() || args[0] == "help" || args[0] == "--help" || args[0] == "-h" {
        return Err(usage());
    }
    match args[0].as_str() {
        "layers" => Ok(Command::Layers),
        "theories" => Ok(Command::Theories),
        "knobs" => Ok(Command::Knobs {
            theory: args.get(1).cloned(),
        }),
        "run" => {
            let theory = args.get(1).ok_or_else(usage)?.clone();
            Ok(Command::Run { theory })
        }
        "set" => {
            if args.len() < 4 {
                return Err(usage());
            }
            Ok(Command::Set {
                theory: args[1].clone(),
                knob: args[2].clone(),
                value: args[3].clone(),
            })
        }
        "experiments" => Ok(Command::Experiments),
        "epistemics" => Ok(Command::Epistemics),
        "why" => {
            let claim = args.get(1).ok_or_else(usage)?.clone();
            Ok(Command::Why { claim })
        }
        "evidence" => {
            let claim = args.get(1).ok_or_else(usage)?.clone();
            Ok(Command::Evidence { claim })
        }
        "experiment" => {
            let id = args
                .get(1)
                .cloned()
                .unwrap_or_else(|| "string-critique".into());
            Ok(Command::Experiment { id })
        }
        "journal" => Ok(Command::Journal),
        "score" => {
            let theory = args.get(1).ok_or_else(usage)?.clone();
            Ok(Command::Score { theory })
        }
        "replay" => {
            let path = args.get(1).ok_or_else(usage)?.clone();
            Ok(Command::Replay { path })
        }
        "prove" => {
            let claim = args.get(1).ok_or_else(usage)?.clone();
            Ok(Command::Prove { claim })
        }
        "falsify" => {
            let claim = args.get(1).ok_or_else(usage)?.clone();
            Ok(Command::Falsify { claim })
        }
        "conditions" => {
            let [_, theory, claim, first, rest @ ..] = args else {
                return Err(usage());
            };
            let axes = std::iter::once(first)
                .chain(rest)
                .map(|axis| {
                    let (knob, raw) = axis.split_once('=').ok_or_else(usage)?;
                    let values: Vec<_> = raw.split(',').map(|s| s.trim().to_string()).collect();
                    if knob.is_empty() || values.iter().any(String::is_empty) {
                        return Err(usage());
                    }
                    Ok(physis_agent::conditions::ConditionAxis {
                        knob: knob.into(),
                        values,
                    })
                })
                .collect::<Result<_, _>>()?;
            Ok(Command::Conditions {
                theory: theory.clone(),
                claim: claim.clone(),
                axes,
            })
        }
        "bulk" => {
            let (theory, rest) = args[1..].split_first().ok_or_else(usage)?;
            let (mut claims, mut axes, mut variants) = (Vec::new(), Vec::new(), false);
            for arg in rest {
                match arg.split_once('=') {
                    Some((knob, values)) => axes.push(physis_agent::bulk::BulkAxis {
                        knob: knob.into(),
                        values: values.into(),
                    }),
                    None if arg == "--variants" => variants = true,
                    None if arg.starts_with('-') => return Err(usage()),
                    None => claims.push(arg.clone()),
                }
            }
            if axes.is_empty() {
                return Err(usage());
            }
            Ok(Command::Bulk {
                theory: theory.clone(),
                claims,
                axes,
                variants,
            })
        }
        "sweep" => {
            if args.len() < 4 {
                return Err(usage());
            }
            let values = args[3]
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            Ok(Command::Sweep {
                theory: args[1].clone(),
                knob: args[2].clone(),
                values,
            })
        }
        "branch" => {
            let name = args.get(1).ok_or_else(usage)?.clone();
            Ok(Command::Branch { name })
        }
        "checkout" => {
            let name = args.get(1).ok_or_else(usage)?.clone();
            Ok(Command::Checkout { name })
        }
        "compare" => {
            if args.len() < 3 {
                return Err(usage());
            }
            Ok(Command::Compare {
                a: args[1].clone(),
                b: args[2].clone(),
            })
        }
        "audit" => Ok(Command::Audit),
        "design" => {
            if args.len() < 3 {
                return Err(usage());
            }
            Ok(Command::Design {
                theories: args[1..].to_vec(),
            })
        }
        "sensitivity" => {
            if args.len() < 3 {
                return Err(usage());
            }
            Ok(Command::Sensitivity {
                theory: args[1].clone(),
                knob: args[2].clone(),
            })
        }
        "hypothesize" => Ok(Command::Hypothesize {
            theory: args.get(1).cloned(),
        }),
        "review" => {
            let claim = args.get(1).ok_or_else(usage)?.clone();
            Ok(Command::Review { claim })
        }
        "loop" => Ok(Command::Loop),
        "inspect" => Ok(Command::Inspect {
            axis: args.get(1).cloned(),
            value: args.get(2).cloned(),
        }),
        "formalize" => {
            let claim = args.get(1).ok_or_else(usage)?.clone();
            Ok(Command::Formalize { claim })
        }
        "reproduce" => {
            let claim = args.get(1).ok_or_else(usage)?.clone();
            Ok(Command::Reproduce { claim })
        }
        "gaps" => Ok(Command::Gaps),
        "enclose" => {
            let claim = args.get(1).ok_or_else(usage)?.clone();
            Ok(Command::Enclose { claim })
        }
        "cite" => {
            let claim = args.get(1).ok_or_else(usage)?.clone();
            Ok(Command::Cite { claim })
        }
        "constant" => Ok(Command::Constant {
            name: args.get(1).cloned(),
        }),
        "encode" => {
            let theory = args.get(1).ok_or_else(usage)?.clone();
            Ok(Command::Encode { theory })
        }
        "judge" => {
            let claim = args.get(1).ok_or_else(usage)?.clone();
            Ok(Command::Judge { claim })
        }
        "step" => {
            let scope = args.get(1).cloned();
            let max_steps = match args.get(2) {
                None => 1,
                Some(raw) => raw.parse::<u32>().map_err(|_| usage())?,
            };
            Ok(Command::Step { scope, max_steps })
        }
        "research" => match args.get(1).map(String::as_str) {
            Some("plan") => {
                let path = args.get(2).ok_or_else(usage)?.clone();
                Ok(Command::ResearchPlan { path })
            }
            Some("step") => {
                let manifest = args.get(2).ok_or_else(usage)?.clone();
                let campaign = args.get(3).ok_or_else(usage)?.clone();
                Ok(Command::ResearchStep { manifest, campaign })
            }
            Some("status") => {
                let campaign = args.get(2).ok_or_else(usage)?.clone();
                Ok(Command::ResearchStatus { campaign })
            }
            Some("export") => {
                let campaign = args.get(2).ok_or_else(usage)?.clone();
                let format = args.get(3).cloned();
                Ok(Command::ResearchExport { campaign, format })
            }
            _ => Err(usage()),
        },
        other => Err(format!("unknown command '{other}'\n{}", usage())),
    }
}

fn usage() -> String {
    r#"physis — mechanically verifiable models of reality

USAGE:
    physis [--journal <file.jsonl>] [--json] [--role <role>] [--budget prove=N,review=N,set=N] <command>
    physis layers
    physis theories
    physis knobs [theory]
    physis run <theory>
    physis set <theory> <knob> <value>
    physis score <theory>
    physis epistemics
    physis why <claim-id>
    physis evidence <claim-id>
    physis prove <claim-id>
    physis formalize <claim-id>
    physis reproduce <claim-id>
    physis gaps
    physis enclose <claim-id>
    physis cite <claim-id>
    physis constant [name]
    physis encode <theory>
    physis judge <claim-id>
    physis falsify <claim-id>
    physis sweep <theory> <knob> <v1,v2,...>
    physis conditions <theory> <claim> <knob=v1,v2,...> [...]
    physis bulk <theory> [claim-id ...] <knob=v1,v2|lo..hi|lo..hi/n|log:lo..hi/n|all> [...] [--variants]
    physis branch <name>
    physis checkout <name>
    physis compare <theory-a> <theory-b>
    physis design <theory> <theory> [...]
    physis sensitivity <theory> <knob>
    physis hypothesize [theory]
    physis review <claim-id>
    physis inspect [trust|class|origin|gap|judgment] <value>
    physis loop
    physis step [scope] [max-steps]
    physis audit
    physis experiments
    physis experiment [string-critique | em-vacuum | computation | field-modes | gauge-lattice | thermo | blackbody | solid | gravity | olbers | bell]
    physis journal
    physis replay <journal.jsonl>
    physis research plan <manifest.json>
    physis research step <manifest.json> <campaign-dir>
    physis research status <campaign-dir>
    physis research export <campaign-dir> [json|markdown]

EXAMPLES:
    physis experiment string-critique
    physis run type-iib
    physis set type-iib total_dim 9
    physis set standard-model generations 2
    physis --journal session.jsonl set type-iib total_dim 9
    physis replay session.jsonl

List available theory IDs with `physis theories`.

Docs: specs/  plans/  docs/  AGENTS.md
"#
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    #[test]
    fn parse_bulk_separates_claims_axes_and_variants() {
        match parse(&argv(&["bulk", "t", "a.b", "k=0..1/9", "--variants"])) {
            Ok(Command::Bulk {
                theory,
                claims,
                axes,
                variants: true,
            }) => {
                assert_eq!((theory.as_str(), claims), ("t", vec!["a.b".to_string()]));
                assert_eq!(
                    (axes[0].knob.as_str(), axes[0].values.as_str()),
                    ("k", "0..1/9")
                );
            }
            other => panic!("unexpected parse: {other:?}"),
        }
        assert!(parse(&argv(&["bulk"])).is_err());
        assert!(parse(&argv(&["bulk", "t", "a.b"])).is_err());
        assert!(parse(&argv(&["bulk", "t", "k=1", "--variant"])).is_err());
    }

    #[test]
    fn parse_research_plan_takes_manifest_path() {
        match parse(&argv(&["research", "plan", "m.json"])) {
            Ok(Command::ResearchPlan { path }) => assert_eq!(path, "m.json"),
            other => panic!("unexpected parse: {other:?}"),
        }
    }

    #[test]
    fn parse_research_plan_requires_path() {
        assert!(parse(&argv(&["research", "plan"])).is_err());
    }

    #[test]
    fn parse_research_step_takes_manifest_and_campaign() {
        match parse(&argv(&["research", "step", "m.json", "camp"])) {
            Ok(Command::ResearchStep { manifest, campaign }) => {
                assert_eq!(manifest, "m.json");
                assert_eq!(campaign, "camp");
            }
            other => panic!("unexpected parse: {other:?}"),
        }
    }

    #[test]
    fn parse_research_step_requires_both_paths() {
        assert!(parse(&argv(&["research", "step", "m.json"])).is_err());
        assert!(parse(&argv(&["research", "step"])).is_err());
    }

    #[test]
    fn parse_research_status_takes_campaign() {
        match parse(&argv(&["research", "status", "camp"])) {
            Ok(Command::ResearchStatus { campaign }) => assert_eq!(campaign, "camp"),
            other => panic!("unexpected parse: {other:?}"),
        }
    }

    #[test]
    fn parse_research_status_requires_path() {
        assert!(parse(&argv(&["research", "status"])).is_err());
    }

    #[test]
    fn parse_research_export_takes_campaign_and_optional_format() {
        match parse(&argv(&["research", "export", "camp"])) {
            Ok(Command::ResearchExport { campaign, format }) => {
                assert_eq!(campaign, "camp");
                assert_eq!(format, None);
            }
            other => panic!("unexpected parse: {other:?}"),
        }
        match parse(&argv(&["research", "export", "camp", "markdown"])) {
            Ok(Command::ResearchExport { campaign, format }) => {
                assert_eq!(campaign, "camp");
                assert_eq!(format, Some("markdown".to_string()));
            }
            other => panic!("unexpected parse: {other:?}"),
        }
    }

    #[test]
    fn parse_research_export_requires_path() {
        assert!(parse(&argv(&["research", "export"])).is_err());
    }

    #[test]
    fn parse_research_rejects_unknown_subcommand() {
        // No `publish` subcommand: campaigns never publish by themselves.
        assert!(parse(&argv(&["research", "publish", "camp"])).is_err());
        assert!(parse(&argv(&["research"])).is_err());
    }
}
