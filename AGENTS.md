# Project instructions

This repository is the FeatureScript parser/linter toolchain. Complete guidance for
driving it — commands, exit codes, output formats, configuration, precision tips and
pitfalls — lives in the project skill:

- [`.agents/skills/featurescript-cad/SKILL.md`](.agents/skills/featurescript-cad/SKILL.md) — see **Verify with the linter**.

Build and test from the repository root:

```bash
cargo build --release --locked
cargo test --workspace
tools/gate.sh --quick        # format, clippy, build, tests, records, baselines
```

The gate and the step measurement print what they are doing while they run (`tools/step.py`): a
step's output as it comes, and a line every 20 seconds for a step still running; a step ends at
two hours. Read a long run's output during the run. Every wait on a run carries a time limit, and
a condition waited for is checked once by hand before the loop runs.

Deep references: [docs/RULES.md](docs/RULES.md),
[docs/GRAMMAR_AUDIT.md](docs/GRAMMAR_AUDIT.md), [docs/JSON_SCHEMA.md](docs/JSON_SCHEMA.md),
[docs/GATES.md](docs/GATES.md), [docs/MEMORY_AUDIT.md](docs/MEMORY_AUDIT.md),
[CHANGELOG.md](CHANGELOG.md).
