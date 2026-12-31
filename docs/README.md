# physis documentation

## Start here

- **New to the lab?** Read the [README](../README.md), then [RESEARCH-LAB.md](RESEARCH-LAB.md), then run the [string lab](STRING-EXPERIMENT.md).
- **Implementing a task?** Pick one up from [TODO.md](../TODO.md), follow [the research workflow](RESEARCH-LAB.md), and check [ARCHITECTURE.md](ARCHITECTURE.md) for the crate you touch.
- **Driving the CLI as an agent?** See [AGENT-PROTOCOL.md](AGENT-PROTOCOL.md) for commands, flags, roles, and journals.

## Page index

| Doc | Contents |
|---|---|
| [RESEARCH-LAB.md](RESEARCH-LAB.md) | Research approach, current CLI session, evidence reading and agent handoff |
| [Excursion counts and hidden entropy](research/excursion-counts/RESULT.md) | Sharp three-state dissipation bounds, recovery from timing, and a test for unknown hidden state count |
| [Hidden entropy from immediate returns and mean jump activity](research/excursion-activity/RESULT.md) | Sharp minimum across all finite state counts, the smallest compatible hidden state count, and a replayable joint knob search |
| [Exact equilibrium feasibility from three jump statistics](research/excursion-equilibrium/RESULT.md) | The sharp minimum mean, a five-state realization and a boundary with arbitrarily small positive dissipation |
| [How many sterile neutrinos an anomaly-free U(1) needs](research/sterile-neutrino-count/RESULT.md) | Exact counts of flavour-dependent charge assignments, a five-neutrino bound with a mod 27 obstruction, and a counterexample to a published four-neutrino claim |

| [Paper checks](research/papers/README.md) | Located claims from published and preprint papers, recomputed, with controls and outcomes |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Crate diagram and knob-turn data flow |
| [LAYERS.md](LAYERS.md) | Ontology tower and smallest empirical stuff |
| [KNOBS.md](KNOBS.md) | Inventory of default-lab knobs |
| [THEORIES.md](THEORIES.md) | SM, GR, strings, observer-geometry |
| [AGENT-PROTOCOL.md](AGENT-PROTOCOL.md) | CLI and library protocol |
| [STRING-EXPERIMENT.md](STRING-EXPERIMENT.md) | How to run and read the first lab |

Contracts live in `/specs`. Sequencing lives in `/plans`. Standing orders live in `/AGENTS.md`.

For implementation status, see [TODO.md](../TODO.md). The contracts cover
[independent reproduction](../specs/021-independent-reproduction.md)
and [research campaigns](../specs/022-research-campaigns.md).
