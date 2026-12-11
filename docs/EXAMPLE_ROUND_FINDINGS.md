# Linter findings from the first FeatureScript example round

- **Date:** 2026-12-10
- **Scope:** how `fscript` behaved while five intermediate FeatureScript examples were written,
  linted, committed to Onshape and regenerated — and what that reveals about the linter's gaps
  and defects.
- **Evidence convention:** every claim below was re-derived by running the shipped binary
  (`target/release/fscript`, fscript 0.1.0) or by observing the live Onshape session. Probe
  sources are embedded so the runs can be repeated; the throwaway files used at the time lived in
  `/tmp/fsrev/` and are not part of the repository.
- **Related:** [README.md](README.md) (repo), [RULES.md](RULES.md) (rule registry and evidence),
  [examples/README.md](../examples/README.md) (the five delivered examples).

## Remediation status — 2026-12-11

The eleven root causes behind all 19 opt-in probes have been fixed. The probes now run in the normal suite: 52 example-round tests pass with zero ignored, and the full debug workspace suite and clippy gate pass. Original example sources are unchanged, and live Onshape was not rerun during remediation.

New checks cover effective duplicate resolution, imported-constant collisions, message-aware SARIF fingerprints and run-level SARIF input failures, literal pattern cardinality, statically provable UNION tools/query defects, and recursive Standard Library fields. Dynamic or unknown operation flow remains silent. The RC-11 correction is explicit: inferred V3013+ drafts populate `inferReferenceOptions`; `referenceEntityDraftOptions` is computed only on the pre-V3013 path.

The observations below are historical evidence from the original examples and should be read as the pre-remediation baseline, not as current behavior.

## 1. What the round did

Five intermediate custom features were composed against the project skill, gated with the linter,
then committed to the private Onshape document `fs-linter-verification`:

| # | File | Technique focus |
|---|---|---|
| 01 | `examples/example-01-hex-bolt.fs` | hex prism + cylinder union, edge-query chamfer |
| 02 | `examples/example-02-l-bracket.fs` | profile extrude, reentrant + convex fillets, four bores |
| 03 | `examples/example-03-v-groove-pulley.fs` | revolved notched half-profile |
| 04 | `examples/example-04-keyed-shaft-collar.fs` | ring, keyway slot, radial set-screw hole |
| 05 | `examples/example-05-heatsink.fs` | base + `opPattern` fins fused |

Workflow per example: read the project skill and its references, look up uncertain Standard
Library APIs, write the file, iterate `fscript check` then `fscript lint --std
onshape-std-library-mirror`, then commit to the cloud and insert the feature into a Part Studio.
Work notes with the full linter history are in `examples/notes/`.

## 2. The linter's response, per example

| Example | Diagnostics on first write | Iterations | Final state |
|---|---|---|---|
| 01 hex bolt | none | 0 | 0/0/0, exit 0 |
| 02 L-bracket | none (one voluntary refinement afterwards) | 0–1 | 0/0/0, exit 0 |
| 03 pulley | none | 0 | 0/0/0, exit 0 |
| 04 collar | `syntax-error` 66:1; then `bound-spec-shape` (31 errors + 30 infos) + `precondition-analysis-failed` | 2 | 0/0/0, exit 0 |
| 05 heatsink | none | 0 | 0/0/0, exit 0 — **but functionally wrong at runtime** |

Two facts stand out:

1. Four of five files were accepted with **zero diagnostics on the first write**.
2. The only file that needed real editing (04) needed it for a reason the linter explained well,
   and the only file that produced **wrong geometry** (05) was accepted completely silently.

## 3. Finding F1 — no cross-operation body accounting (blind spot, highest impact)

**Observation.** The heatsink's fuse was originally:

```featurescript
opBoolean(context, id + "fuse", {
        "tools" : finBodies,
        "targets" : qCreatedBy(baseId, EntityType.BODY),
        "operationType" : BooleanOperationType.UNION
});
```

where `finBodies` is the seed fin plus an `opPattern` of the rest, and `baseId` is a `fCuboid`
created in the same feature. This regenerated into **eight disjoint solids** (`Parts (8)` in
Part Studio 5) — base plus seven fins — with *no* error notice anywhere.

**Reconstruction.** Reverting the delivered fix reproduces the pre-fix file exactly (159 lines).
Linting it:

```
$ ./target/release/fscript lint /tmp/fsrev/e9-prefix-heatsink.fs \
      --std onshape-std-library-mirror --max-warnings 0
std library: onshape-std-library-mirror (FeatureScript 2960)
1 file(s): 0 error(s), 0 warning(s), 0 info
EXIT=0
```

The corrected tools-only union lints identically:

```featurescript
const allBodies = qUnion([qCreatedBy(baseId, EntityType.BODY), finBodies]);
opBoolean(context, id + "fuse", {
        "tools" : allBodies,
        "operationType" : BooleanOperationType.UNION
});
```

```
$ ./target/release/fscript lint e3-tools.fs --std onshape-std-library-mirror
1 file(s): 0 error(s), 0 warning(s), 0 info          # same as the broken variant
```

**Widened probes.**

- `opBoolean` written with `targets`+`tools` versus tools-only: **identical clean output**, although
  they differ at runtime (`/tmp/fsrev/e3-targets.fs`, `/tmp/fsrev/e3-tools.fs`).
- An `opPattern` whose result is never consumed by anything — the clearest possible "dead
  operation" — is **clean**:

```featurescript
opPattern(context, id + "orphan", {
        "entities" : qCreatedBy(id + "base", EntityType.BODY),
        "transforms" : [transform(vector(20 * millimeter, 0 * meter, 0 * meter))],
        "instanceNames" : ["a"]
});
```

```
$ ./target/release/fscript lint e5-dead-op.fs --std onshape-std-library-mirror
1 file(s): 0 error(s), 0 warning(s), 0 info
```

- Rule inventory: `fscript rules --json` lists **111** rules. Filtering for `boolean`, `pattern`,
  `consum`, `body`, `topolog`, `operation`, `delete` yields only `operator-lt-returns-boolean` and
  `non-boolean-condition`. There is **no rule class for operation results, body consumption or
  boolean scoping**.

**Consequence.** A feature whose boolean silently drops its tools is indistinguishable, to the
linter, from a correct one. Neither `fscript lint` nor Onshape's own static analysis catches it —
only inserting the feature into a Part Studio did. Any statement of the form "linter-clean implies
the bodies fused" is unsupported. This is a coverage gap rather than a wrong message, but it is
the gap that matters most for modeling work: it hides *geometric* error behind a clean report.

## 4. Finding F2 — duplicate, self-contradicting diagnostics for one defect

Passing an out-of-shape bound spec through a **named constant** produces an error and an info at
the *same* line and column, with opposing meanings:

```
/tmp/fsrev/e8-faithful.fs:7:20: error[bound-spec-shape]: definition.bore: Only the first map entry may have a min and a max (…)
/tmp/fsrev/e8-faithful.fs:7:20: info[bound-spec-shape]: Only the first map entry may have a min and a max (…) [value only: Onshape 3132 accepts a spec it does not use as bounds]
```

Totals for that file: **5 errors, 0 warnings, 4 infos, exit 1** (four entry-level errors, four
entry-level infos, plus `precondition-analysis-failed`). This is exactly what example 04's work
note recorded as "error + info", so the note is corroborated.

The two messages contradict each other in the same breath: one reports a fault, the other states
Onshape accepts the construct. Onshape's own live output for the same source is one warning per
constant (see F3), so the linter is both duplicating and amplifying. Suggested remedy: when the
call-site error fires, suppress the entry-level info (or merge the pair into a single finding).

Probe source (`BOUNDS_B`-style constant used at a predicate):

```featurescript
FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

const BORE_BOUNDS =
{
    (meter) : [0.001, 0.02, 0.2],
    (millimeter) : [1, 20, 200],
    (inch) : [0.04, 0.8, 8]
} as LengthBoundSpec;

export const faithful = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Bore" }
        isLength(definition.bore, BORE_BOUNDS);
    }
    {
    });
```

## 5. Finding F3 — severity depends on the spelling, not only the semantics

The *same* defect is an **error** through a named constant and only an **info** when the map is
written inline at the call:

| Form | Linter | Live Onshape static analysis |
|---|---|---|
| `isLength(definition.w, { (meter):[...], (millimeter):[...], (inch):[...] })` (inline) | `info`, exit 0 | **silent** (no notices) |
| `const B = {...}; isLength(definition.w, B)` | `error` + `info`, exit 1 | 3 warnings incl. `precondition-analysis-failed` |

Live Onshape result for the named-constant form (temporary uncommitted buffer of Feature Studio 2,
restored afterwards):

```
warning 7:20  definition.bore: Only the first map entry may have a min and a max
warning 14:20 definition.outer: Only the first map entry may have a min and a max
warning 19:14 Nonconforming feature function 'faithful': precondition analysis failed
```

Live result for the inline form: **no notices at all** for the edited studio.

**Interpretation.** The calibration is faithful — Onshape genuinely behaves differently for the
two spellings, and the linter reproduces it. Two consequences are worth carrying forward:

- The inline form passes with exit 0, yet the later unit entries' ranges are **silently not applied
  as bounds**: the dialog will accept values outside the intended minimum/maximum without
  complaint. The only trace is an info whose trailing tag is easy to skip. Under-reporting a
  modeling hazard.
- Anyone comparing "inline versus factored" versions of the same feature can see severity change
  for reasons that are invisible in the diff. Worth a line in the rule documentation beyond the
  registry's terse parenthetical.

## 6. Finding F4 — `duplicate-top-level` is info, but last-wins can silently change geometry

Combining the five files into one committed module required care because two examples declare a
top-level constant with the same name:

- `examples/example-03-v-groove-pulley.fs:33` — `WIDTH_BOUNDS`, millimetre default **30**
- `examples/example-04-keyed-shaft-collar.fs:26` — `WIDTH_BOUNDS`, millimetre default **15**

The linter's rule:

```
/tmp/fsrev/e2-dup-const.fs:5:7: info[duplicate-top-level]: `WIDTH_BOUNDS` is declared more than once at top level
1 file(s): 0 error(s), 0 warning(s), 1 info
EXIT=0
```

Registry basis: Onshape is *silent* here (`silent (case 27 [A])`), so the severity matches
observation. But the semantic effect of last-wins is that the first example's dialog bounds would
be **replaced** by the second's — a quiet geometry-affecting change, reported at info level. The
combined module was fixed by renaming one constant (and is linted as its own unit), but that
rename was found by reading the files, not by the linter: the colliding concatenation was never
linted. Running it now shows exactly how little the linter would have said:

```
$ ./target/release/fscript lint /tmp/fsrev/naive-combined.fs --std onshape-std-library-mirror
/tmp/fsrev/naive-combined.fs:525:7: info[duplicate-top-level]: `WIDTH_BOUNDS` is declared more than once at top level
  const WIDTH_BOUNDS =
        ^^^^^^^^^^^^
  = https://cad.onshape.com/FsDoc/top-level.html (unverified)
std library: onshape-std-library-mirror (FeatureScript 2960)
1 file(s): 0 error(s), 0 warning(s), 1 info
EXIT=0
```

One info, exit 0 — while the effective meaning of the pulley's width bounds changes silently.

Suggested remedy: escalate `duplicate-top-level` to **warning** when the duplicate initializers
differ (and keep info when they are identical).

## 7. Finding F5 — `--std` is silently ignored and unreported when no input parses

```
$ ./target/release/fscript lint /tmp/fsrev/nope.fs --std "$PWD/onshape-std-library-mirror"
/tmp/fsrev/nope.fs: error: could not be read: No such file or directory (os error 2)
std library: none found (imports resolved from the documentation index; interpreter typechecks off)
1 file(s): 0 error(s), 0 warning(s), 0 info (1 file(s) could not be linted)
EXIT=1
```

The JSON form confirms `"std_dirs": []`. The exit status is correct (1, matching the documented
contract), but the message tells the user their explicit `--std` was not found even though it was
never consulted. Cosmetic, but it misdirects debugging.

## 8. Verified non-findings

Recorded so the round does not leave false alarms behind:

- **Missing-path exit code.** An early reading of this round suggested a missing input exited 0.
  That was an artifact of piping through `tail` (`$?` was `tail`'s status). Re-measured directly:
  exit **1**, both text and JSON.
- **Strict warning gate.** One `unused-declaration` warning exits 0 normally and **1** under
  `--max-warnings 0`, with `fscript: 1 warning(s), above the limit of 0`.
- **Syntax handling.** `check` fails on a syntax error with exit 1; `lint` reports it, marks the
  file as syntax-errored, and states that semantic findings come from the recovered tree.
- **`unknown-identifier` sensitivity.** A control probe calling a made-up symbol produced
  `warning[unknown-identifier]`, proving `--std` runs resolve symbols rather than passing vacuously.

## 9. Standing caveat — std version skew

Every delivered file targets `FeatureScript 3132`, while the supplied mirror self-reports
**2960** (`std library: onshape-std-library-mirror (FeatureScript 2960)`). Severities are
version-aware via the file header, but the symbol table comes from the 2960 corpus: an API whose
signature changed between 2960 and 3132 would be resolved against stale information. Nothing in
this round hit that (all used APIs are long-stable), but the workflow's clean bills of health are
conditional on it.

## 10. What the linter did well

- Caught the malformed second `annotation` block in example 04 (`syntax-error` 66:1) and then the
  bound-spec cascade, which was a genuine usability bug: Onshape hides a feature whose precondition
  analysis fails, so the original form would not have appeared in the Part Studio menu.
- `bound-spec-shape`'s split behaviour is not sloppiness: it reproduces a real Onshape quirk
  (constant vs inline), confirmed against the live service rather than assumed.
- Registry metadata (`severity`, `hides_feature`, verbatim Onshape wording, case references) made
  every finding above verifiable within minutes.

## 11. Recommended follow-ups

1. **Rule work**
   - Dedupe/suppress the contradicting entry-level info when the call-site `bound-spec-shape` error
     fires (F2).
   - Escalate `duplicate-top-level` to warning when initializers differ (F4).
   - Consider at least documenting, if not implementing, body-consumption heuristics for
     new-body features (F1) — even a narrow rule covering "`opBoolean` with `targets` and patterned
     `tools`" would have caught this round's only defect.
2. **Regression cases** for each change, in the style of `tests/onshape/checks/`, plus golden
   fixtures pinned in `crates/fs-lint/tests/onshape_golden.rs`.
3. **Process**
   - Treat Part-Studio insertion as a mandatory gate for example batches, not an optional extra;
     static analysis demonstrably does not imply validity.
   - Lint any concatenated/multi-feature module as its own unit before committing it (the
     `WIDTH_BOUNDS` collision was found by reading, not by the linter).

## 12. Reproduction appendix

All probes were run from the repository root with `target/release/fscript`; recreate them from the
embedded snippets in F1–F7, then:

```bash
cargo build --release --locked          # fscript 0.1.0
./target/release/fscript lint <probe>.fs --std onshape-std-library-mirror --max-warnings 0
./target/release/fscript rules --json | python3 -m json.tool
```

Cloud-side checks in F3 and F5 used the existing harness against the verification document
(`tools/onshape/driver.mjs`, session in `tools/onshape/session.json`), setting the uncommitted
buffer and restoring the committed source afterwards; both restores ended with `nowEqual: true`.

Cloud artifacts from the round (for traceability): Feature Studio 2 = `b4faf8eb95dc713de6d3174b`;
Part Studios 1–5 = `5c4827037dfdd49592efe95a`, `64dfd0171711e14f2301632a`,
`017d851bb208fc911a8a6bf5`, `98496d4b8940d331d7568341`, `a6ad5382361b2e09648fd4c1`.

## 13. Follow-up CLI regression tests

The [integration tests](../crates/fscript/tests/example_round.rs) run the built `fscript` binary and read its exit status and reports. Six tests run by default. Eleven opt-in probes assert the behavior that would resolve a defect or modeling gap, including the proposed F4 severity change. On revision `4ad05f5` all eleven probes failed their assertions. Run the full comparison from the repository root with

```bash
cargo test -p fscript --test example_round -- --include-ignored
```

These results describe the local CLI. The operation tests load the std mirror and use a small [two-copy rib pattern](../crates/fscript/tests/example_round/patterned_union.fs). The bounds and duplicate tests use `--no-std` to isolate the analyzer. A separate run of all eight F3 combinations with the 2960 std mirror returned the same shape severities and exit codes. The input-reporting tests supply their own two-module std copy with header 2960. This round did not repeat the cloud measurements.

| Finding | Controlled variation | Result on the current binary |
|---|---|---|
| F1, patterned bodies | Start with a tools-only union of the base, seed and both copies. Change only the boolean scope, only the queried pattern ID, or only the number of instance names. | Each mutation gives zero diagnostics. The ID mutation queries `copy` where the producer used `copies`. The array mutation supplies one name for two transforms, violating the std contract before geometry enters the picture. Both the original union and a scoped subtraction are clean controls. |
| F2, shared entry | Use the same malformed entry for two parameters, once directly and once through an alias. Separately, wrap an inline argument in parentheses. | The shared entry has two errors naming distinct parameters and one extra value-only info. Both errors receive the same SARIF fingerprint. Parentheses alone add the value-only info to the inline form. A malformed exported spec used only as a value still merits its own info. |
| F3, dialog context | Cross inline/named, raw/tagged map, and presence/absence of the feature's `"Feature Type Name"` annotation. Keep the parameter annotation and map entries fixed. | In an annotated dialog all four forms produce a shape error at the second range and a feature summary. Without the feature annotation, both tagged forms give an info and both raw forms give no finding. Spelling alone does not reproduce the exit-status difference in §5. In particular, the abbreviated F2 snippet omits the feature annotation present in the original two-constant probe. |
| F4, duplicate resolution | Put one good and one bad initializer under the same name before a single dialog. Reverse their order. | Bad then good gives a parameter error on the **first** declaration, exit 1, and no feature-failure summary. Good then bad gives no parameter error, exit 0, and only a value-level shape info on the second declaration alongside the duplicate notice. Bounds checking therefore disagrees with the last-wins behavior described in §6 in both directions. |
| F4, strict gate | Compare identical and differing literal defaults in one module under `--max-warnings 0`. Also lint two modules declaring the same name in one batch. | Both single-module collisions give info and exit 0. The proposed warning for changed defaults remains a policy expectation. The separate-module control is clean. |
| F5, input and output formats | Combine a missing path, invalid UTF-8, and an over-limit file, then add one readable file. Also request SARIF for a mixed run containing a real diagnostic. | With all inputs skipped, text claims no std was found. Adding the readable file makes JSON report the configured std and version alongside all three input errors. SARIF retains the readable file's diagnostic but omits the missing path entirely, although the process exits 1. |
| F5, option parsing | Pass a readable file followed by a final `--std` with no directory argument. | The CLI exits 0. The test expects usage-error exit 2. |

The syntax-recovery control puts example 04's consecutive annotations immediately before a second dialog with an independent bounds defect. Both commands locate the second annotation. Only `lint` reports the later dialog's bounds error and feature summary, and it counts one recovered file.

## 14. Batch 2 (same day): five more examples

Section 13 covers the CLI-level regression work. This section records the second modeling round,
which reused the same procedure plus two batch-1 lessons applied up front: lint the merged module
as its own unit, and make no validity claim without Part-Studio insertion. Files are
`examples/example-06-*.fs` … `example-10-*.fs`, using different operations on purpose — circular
`opPattern`, extrude + `opDraft` + `opShell`, `opSweep`, `opLoft`, and `mirrorAcross` +
`opPattern`. They were committed as **Feature Studio 3** (`e4fac1fb2b70ac7bb6abc417`,
byte-identical to `examples/all-examples-2.fs`), one instance each in Part Studios 6–10.

### Finding F6 — the linter does not compare against imported Standard Library symbols

Example 07 declared a top-level constant named `LENGTH_BOUNDS`; `onshape/std/valueBounds.fs`
already exports that exact name.

| Gate | Result |
|---|---|
| `fscript lint --std onshape-std-library-mirror --max-warnings 0` | **0 errors, 0 warnings, 0 info**, exit 0 |
| Onshape static analysis of the module | **`error 250:7 Duplicate top level symbol name 'LENGTH_BOUNDS'`** (+ `Unused declaration`, `Multiple declarations`) |

Onshape rejects the entire module, so nothing in it can be inserted until the name changes. The
linter's `duplicate-top-level` rule compares declarations only *within* the file and never consults
the imported symbol table, so a redeclaration of a Standard Library export is invisible to it.
Same rule family as F4, but materially worse: there the duplicate was intra-module and Onshape
stayed silent; here it crosses the import boundary and Onshape refuses to compile. After renaming
to `ENCLOSURE_LENGTH_BOUNDS`, all ten examples' top-level names were checked against the 1243
exported symbols in `crates/fs-analysis/data/std_index.json`; this was the only collision. That
audit is now worth running before committing any multi-feature module.

### Finding F7 — recurring runtime defect: targeting a tools-only `UNION` by its own operation id

Four of the five features — 06, 08, 09, 10 — failed identically at first insertion: `Parts (0)`,
the dialog's confirm button disabled, and the Part Studio monitor reporting

```
@opBoolean: CANNOT_RESOLVE_ENTITIES
    onshape/std/geomOperations.fs (const opBoolean)
    Feature Studio 3 (const <feature>)
```

All four wrote `"targets" : qCreatedBy(<union operation id>, EntityType.BODY)` after a tools-only
`UNION`. The `opBoolean` documentation explains why that resolves to nothing:

> When several bodies merge, the identity of the tool that appears earliest in the query is
> preserved (`geomOperations.fs`)

The merged body is still the *first tool's*; the union operation owns no body of its own. Pointing
the targets at the surviving identities — `flangeId` (06), `id + "band"` (08), `id + "base"` (09),
`extrudeId` (10) — fixed all four, and each then regenerated into exactly one part. Neither the
linter nor Onshape's static analysis flagged any of them. This is F1's blind spot as a concrete,
highly repeatable trap, and it produced five of the eight defects found across both batches
(counting example 05's fuse). A cheap audit for "`qCreatedBy` on an `opBoolean` id" is now part of
the batch procedure.

### What the batch-1 lessons bought

- **Merged-module lint worked.** The batch-2 concatenation contained two duplicate constants
  (`HOLE_DIAMETER_BOUNDS`, `HOLE_INSET_BOUNDS`, with different initializers); linting the merged
  module reported both as `info[duplicate-top-level]` before anything was committed. In batch 1 the
  equivalent collision was found only by reading the files.
- **Runtime insertion stayed decisive.** Four of five features were functionally broken despite a
  clean linter *and* a clean OnShape static analysis of the committed bytes. Across both batches
  the static gates did not predict one defect; every defect was found by compiling, inserting, or
  visually diffing the delivered module.

Batch-2 cloud artifacts: Feature Studio 3 = `e4fac1fb2b70ac7bb6abc417`; Part Studios 6–10 =
`d958130f246790dc5f981b88`, `80890c684e9c465f4a42722f`, `7c5392b1a4a30786dc2eab94`,
`59ecb37bdede15bf0418bca6`, `6de69457908dae1fba7fe67d`.

## 15. Batch 3: cross-section strokes with independent depths

Five more examples (11–15) built to a different brief: draw the cross-section in the world XY
plane, then extrude each stroke vertically along +Z by **its own** depth. The shapes are the letter
families requested — T (1 crossbar + 1 web), capital Pi (1 crossbar + 2 webs), a three-web variant,
H (2 uprights + 1 crossbar), and a ladder (2 rails + N rungs). Each carries an optional chamfer on
the free ends of its strokes. Files: `examples/example-11-*.fs` … `example-15-*.fs`, committed as
**Feature Studio 4** (`68b4590a0cd98b62816a700c`, byte-identical to `examples/all-examples-3.fs`),
one instance each in Part Studios 11–15.

### Outcome: zero defects

| Gate | Result |
|---|---|
| Linter, per file | 0 errors / 0 warnings / 0 info, exit 0 — clean on the first write for all five; no diagnostic was ever emitted |
| Merged-module lint | 0/0/0 after renaming the colliding constants (below) |
| Std-export audit (1243 symbols) | no collisions |
| `qCreatedBy`-on-boolean-id audit | no violations |
| Onshape static analysis | no notices for Feature Studio 4 |
| Regeneration | `Parts (1)`, feature present, no errors for all five |

This is the first batch of the three where no runtime or static defect surfaced.

### Why it went clean

1. **The two known traps were in the briefs.** Every agent was told that a tools-only `UNION` keeps
   the first tool's identity (so never target or query a boolean's own id) and that top-level
   constants must not shadow Standard Library exports. All five complied; the audits confirmed it.
2. **The construction avoids the trap surface.** Cross-section strokes are axis-aligned boxes, so
   each stroke is one `fCuboid` and the merge is a single tools-only `opBoolean`. There are no
   sketches to clean up and no reason to query anything after the union — which is exactly the
   operation that produced five of the eight earlier defects.

### Residual observation

The batch generated six colliding constant *names* across files (`CROSSBAR_WIDTH_BOUNDS`,
`CROSSBAR_THICKNESS_BOUNDS`, `CROSSBAR_DEPTH_BOUNDS`, `WEB_LENGTH_BOUNDS`, `WEB_THICKNESS_BOUNDS`,
`END_CHAMFER_BOUNDS`) purely because the shape families share vocabulary. Linting the merged module
reported each as `info[duplicate-top-level]` before commit — the batch-1 lesson worked — and the
rename was mechanical (14 substitutions in the combined copy only). Two consequences are worth
carrying forward:

- Concatenating same-vocabulary features is where silent last-wins overrides breed; a per-example
  name prefix in any multi-feature module is cheaper than a post-hoc rename pass.
- Info severity again understates the effect: identical initializer text would be harmless, but
  these constants had different values, so merging without the rename would have quietly changed
  three examples' dialog bounds (F4's point, now observed at scale).

Batch-3 cloud artifacts: Feature Studio 4 = `68b4590a0cd98b62816a700c`; Part Studios 11–15 =
`b0b209655ddff1949ba7962a`, `b70e78af06066d5a66531492`, `a886f6661d30638014315b2d`,
`e7a2aaee37d52b92e63dc85b`, `b0ddc6fd7a9710c42920970b`.

## 16. CLI regressions from examples 06–15

The [batch 2 and 3 tests](../crates/fscript/tests/example_round/batches_2_3.rs) read the ten delivered examples and both merged modules. All twelve inputs pass `check` and strict `lint` with empty diagnostic lists. The tests restore individual defects in temporary copies.

On `4ad05f5`, eight controls passed and eight opt-in assertions failed in both debug and release with the 2960 std mirror. Running the complete new group against the local 3132 std snapshot produced the same eight passes and eight failures. These are local CLI measurements. The cloud evidence for the enclosure collision and the four failed cuts comes from §14.

| Probe | Current behavior |
|---|---|
| Imported names (F6) | Restoring the enclosure's private `LENGTH_BOUNDS` declaration via `common.fs` produces zero findings. A direct `valueBounds.fs` import plus a local exported `LENGTH_BOUNDS` is also clean, as is a local constant named after the imported `EntityType` enum. A namespace-qualified import, a narrow import that omits the name, and a function-local declaration all pass their controls. |
| Version-pinned Feature Studio import | Two mapped versions differ only in whether they export `WIDTH_BOUNDS`. A bare reference resolves only for the public version, confirming that the CLI reads the selected exports. Add a local declaration and that public version also passes with zero findings. |
| Post-union cuts (F7) | Replacing the surviving creator with the union ID makes all four historically failing targets pass lint again. The cases cover a stored query in the flange, direct target expressions in the clip and gusset, and a named ID in the mirrored bracket. |
| Post-union transform | In the T-section, construct a body query before the union and pass it to `opTransform` afterwards. Choosing the first tool's creator or an alias of the union ID gives identical clean output. A separate feature in the same module can legitimately use the child name `"union"` for a cuboid and transform that body. |
| Draft options (07) | Removing the empty `inferReferenceOptions` maps from the enclosure's two surface drafts restores two infos. For an inferred reference-entity draft, the linter warns that both `referenceEntityDraftOptions` and `partingLineSides` are missing even when the latter is present inside `inferReferenceOptions`. Moving it to the outer map clears that warning. The 3132 std caller uses separate manual and inferred paths. With inference disabled, the missing manual options array correctly draws a warning. |
| Naively merged sections (F4) | Lint identifies all 14 later declarations across six names at the correct identifier offsets. Four repeats in the Pi section have equivalent values with different formatting. Ten later declarations change a range or a unit default, including the comb's web thickness where only the inch default changes from 0.315 to 0.31. All 14 get info and the strict gate exits 0. The opt-in assertion exercises §6's proposed severity policy. |

Run just this group, including the eight outstanding probes, with

```bash
cargo test -p fscript --test example_round batches_2_3 -- --include-ignored
```
