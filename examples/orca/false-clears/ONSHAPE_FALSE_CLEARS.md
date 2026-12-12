# Recorded linter/syntax-checker false all-clears vs the Onshape cloud

**Date:** 2026-12-12
**Sessions examined:**

| Session | Title | Window | Messages |
|---|---|---|---|
| `sess_263e5cbc-8a00-4ad8-afbb-5353c641a29b` | STEP 模型转 feature script 并记录 linter 日志 | 2026-12-11 07:23 → 09:45 | 391 |
| `sess_92326874-c2d5-4e40-a0ee-288da3d19352` | STEP 模型转 feature script 并记录 linter 日志(2) (fork/continuation) | 2026-12-11 07:23 → 2026-12-12 14:26 | 852 |

**Question:** where did the local syntax checker / linter (`fscript check`, `fscript lint`,
`tools/gate.sh`) give an all-clear that the real Onshape cloud contradicted?

**Terminology.** A *false all-clear* here means: byte-identical FeatureScript source, local
`check`/`lint` exit 0 with zero findings, while Onshape reported an error, warning, notice or
regeneration failure. In strict logic this is a linter false negative; the session logs describe
the same set as “syntax errors OnShape cloud catches but linter missed”. Both framings are used
below, and every case states which Onshape phase actually objected.

---

## 1. Executive summary

1. **Static syntax/semantic calibration is strong.** The repository’s differential scorecards
   (`tests/onshape/differential/`) report **0 Onshape-only findings** across 90 deliberate
   mutants and 49 third-party Feature Studios, and the ORCA module’s own static analysis agreed
   with the linter. The first session’s explicit conclusion — “Onshape reporting a syntax error
   the linter missed: 0” — is correct for static analysis and still stands.
2. **Every confirmed false all-clear is one of three kinds:**
   - **B1 — a static semantic gap:** redeclaring an imported Standard Library symbol
     (`LENGTH_BOUNDS`). Onshape static analysis rejected the whole module; the linter was silent.
     This is the closest thing to a “syntax checker false positive” and it is now remediated.
   - **B2 / A* — operation/body provenance and unit/kernel behaviour at regeneration:** the
     linter and Onshape *static* analysis were both clean; the failure appeared only when a Part
     Studio regenerated. These are runtime/geometric-kernel divergences, not static ones.
3. **The continuation session (923…) found five live cloud-only defects** in the ORCA
   all-fingers module, all after clean local gates: one unit-mixing type error, four
   `opLoft`/profile failures, and one non-manifold boolean.
4. **Consequence for the planned boost.** Static rule work can close the imported-symbol gap
   (done), the literal operation-provenance gap (partly done), and the literal unit-mixing gap
   (feasible). Loft-profile geometry is partly checkable for literal tables. Boolean manifold
   topology and general kernel behaviour are **not statically decidable**; those need a stronger
   live-verification harness, not a lint rule. Section 6 maps each case to a concrete change.

### Case index

| ID | Class | Source | Local verdict | Onshape verdict | Status |
|---|---|---|---|---|---|
| B1 | imported-symbol collision | `examples/example-07-drafted-enclosure.fs` | `lint` 0/0/0, exit 0 | static `error 250:7 Duplicate top level symbol name 'LENGTH_BOUNDS'` | fixed; new rule `duplicate-imported-top-level` |
| B2 | tools-only `UNION` id targeted | examples 06, 08, 09, 10 | `lint` 0/0/0, exit 0 | regeneration `@opBoolean: CANNOT_RESOLVE_ENTITIES`, `Parts (0)` | fixed; new rule `invalid-operation-body-query` |
| A1 | unitless zero mixed with `Length` in `vector(...)` | `examples/orca/orca-fingers.fs` @ `c50b2080…` | `check`+`lint` exit 0, 0/0/0; Onshape static also clean | regeneration `Can not add number and ValueWithUnits (map)` | fixed (`0 * millimeter`) |
| A2 | invalid loft profiles / winding | `orca-fingers.fs` @ `9f0cea96…` | `check`+`lint` exit 0, 0/0/0 | regeneration 4× `@opLoft: LOFT_INVALID / LOFT_DIRECTION_ERROR / LOFT_FAILED` | fixed (winding + single loft + spacing) |
| A3 | persistent metacarpal loft | `orca-fingers.fs` @ `14c46c08…` | `check`+`lint` exit 0, 0/0/0 | regeneration `@opLoft: LOFT_INVALID` at Part Studio 19 | fixed by single multi-section loft |
| A4 | disconnected cavity island | `orca-fingers.fs` @ `4af4371b…` | `check`+`lint` exit 0, 0/0/0 | regeneration `@opLoft: LOFT_FAILED` at Part Studio 21 | fixed by dropping z=9 island |
| A5 | non-manifold boolean | `orca-fingers.fs` @ `4dbd7a20…` | `check`+`lint` exit 0, 0/0/0 | regeneration `@opBoolean: BOOLEAN_NON_MANIFOLD_RESULT` at Part Studio 21/22 | fixed by solid measured-section fallback |

Final delivered `examples/orca/orca-fingers.fs`: sha256
`ef4c1cdd9976d3c9ee0d56962fa243fcc14a059004397da91f184743ea3f992f`, 181,715 bytes, header
`FeatureScript 3132;`. It passes `check`/`lint` and regenerated in Part Studio 23 with an empty
notice group (`examples/notes/orca-onshape-verification.md` §6.2).

---

## 2. Sources, extraction and verification method

> **Persisted evidence.** The transcripts and every artifact quoted below are copied into
> `examples/orca/false-clears/` (this file now lives there too). See that bundle’s
> `README.md` for the layout and `MANIFEST.sha256` for byte-level verification.

- Session messages and tool parts were read from the ZCode CLI database
  (`~/.zcode/cli/db/db.sqlite`, tables `message` and `part`) and exported to readable
  transcripts at `/tmp/fs_sessions/sess_263e5cbc-….txt` and
  `/tmp/fs_sessions/sess_92326874-….txt`. All `[TOOL]` inputs/outputs are preserved up to a
  200 kB per-block cap; the transcript files carry `...[TRUNC]` markers where that cap bit.
- Two independent read-only audits were run in parallel, one per session, then every cited
  artifact was re-checked against the repository: linter-log input snapshots and their
  recomputable sha256 values, `runs/onshape/captures/*.json`, `examples/notes/*`, and
  `docs/EXAMPLE_ROUND_FINDINGS.md`.
- Every sha256 quoted below was recomputed from the snapshot on disk, not copied from prose.
- Caveats:
  - The first session ends 2026-12-11 09:45; the continuation adds the ORCA fingers work and
    contains the same early messages under different message ids. Message refs after 09:45 are
    from the continuation transcript.
  - The pre-fix bytes of the example-round cases (B1/B2) were not preserved by the old
    `run_lint.py` harness (shared `_inputs/` folder). Their snippets below are quoted from the
    contemporaneous notes/docs, and the fixed files are byte-verified.
  - Onshape “notices” in a Part Studio monitor can be stale: pre-existing instances keep older
    Feature Studio revisions. Each case below was confirmed on a fresh Part Studio or by a
    stack line that matches the quoted snapshot exactly.

---

## 3. Case register

### B1 — local constant redeclares an imported Standard Library symbol

**This is the static false all-clear.**

- **When:** original observation 2026-12-10; surfaced in session 263 when it read
  `docs/EXAMPLE_ROUND_FINDINGS.md` (MSG 0299) and the per-example note.
- **File:** `examples/example-07-drafted-enclosure.fs`, header `FeatureScript 3132;`,
  `import(path : "onshape/std/common.fs", version : "3132.0");`. Delivered sha256
  `de0fffb0dd77635996557e027ec1ab1cd3739ba9c1cc003a8bc9f862c5a52d98`.
- **Pre-fix declaration (bytes not preserved; quoted from the note):**

  ```featurescript
  const LENGTH_BOUNDS = { ... } as LengthBoundSpec;
  ```

  Collision path: `onshape-std-library-mirror/common.fs:32-33` re-exports `units.fs` and
  `valueBounds.fs`; `onshape-std-library-mirror/valueBounds.fs:266` exports `LENGTH_BOUNDS`.
- **Local verdict:**

  ```text
  $ ./target/release/fscript lint examples/example-07-drafted-enclosure.fs \
        --std onshape-std-library-mirror --max-warnings 0
  std library: onshape-std-library-mirror (FeatureScript 2960)
  1 file(s): 0 error(s), 0 warning(s), 0 info
  EXIT=0
  ```

  JSON gate: `"diagnostics": []`, `"file_errors": []`, `"truncated_files": []`.
- **Onshape response (verbatim, `examples/notes/example-07-drafted-enclosure.md:175-179`):**

  > Onshape rejected the whole module with `error 250:7 Duplicate top level symbol name
  > 'LENGTH_BOUNDS'`, because `onshape/std/valueBounds.fs` already exports that name; the linter
  > makes no comparison against imported Standard Library symbols and stayed silent (0/0/0).

  The note also records accompanying `Unused declaration` and `Multiple declarations` markers.
- **Fixed form** (`examples/example-07-drafted-enclosure.fs:19-21`):

  ```featurescript
  // Named ENCLOSURE_-prefixed: the Standard Library's valueBounds.fs already exports a
  // top-level LENGTH_BOUNDS, and Onshape rejects a module that redeclares an imported symbol.
  const ENCLOSURE_LENGTH_BOUNDS =
  ```
- **Why the linter missed it:** `duplicate-top-level` compared declarations only within the
  file; its universe was never the imported symbol table. Root cause RC-9 in
  `docs/EXAMPLE_ROUND_ROOT_CAUSES.md` §E.
- **Remediation:** new rule `duplicate-imported-top-level` (error, structure;
  `crates/fs-analysis/src/rules.rs:233`, `docs/RULES.md:102`), plus a 1243-symbol audit of all
  ten examples’ top-level names (`crates/fs-analysis/data/std_index.json`).
- **Residual gap:** the rule covers a *local top-level constant* colliding with a *visible
  unqualified imported export*. Overloadable functions/operators, feature definitions and
  enum/type declarations are excluded, matching the existing Onshape fixtures where those were
  silent. Extending coverage should be evidence-led, not speculative.

---

### B2 — `qCreatedBy` targets a tools-only `UNION` operation id

Four features (examples 06, 08, 09, 10) shared one defect.

- **When:** original observations 2026-12-10; surfaced in session 263 from
  `docs/EXAMPLE_ROUND_FINDINGS.md` §F7.
- **Files:** merged module `examples/all-examples-2.fs`, Feature Studio 3
  (`e4fac1fb2b70ac7bb6abc417`), post-fix sha256
  `e9d82fa88e00e3cd65b4b0884712f1618aae8a479960dc2d3189eabe71d71011`. Per-file post-fix
  shas: 06 `8df79f448f60b0c751f18deb429c0e85201d97a8e6cb36c0a0e514b5baba5878`,
  08 `71574a9e3ff41c9b93bbcf5b649120142e32ff0df3b4e80209ef964ce1b8c69b`,
  09 `4e427bae10d1d323119660164b34e2d50ab776db04670c296af28d31a1754293`,
  10 not separately recorded.
- **Pre-fix target expressions (reconstructed from the notes; bytes not preserved):**
  - 06: bolt cut targeted `qCreatedBy(id + "fuse")`
  - 08: bolt-hole cut targeted `qCreatedBy(id + "merge")`
  - 09: hole cut targeted `qCreatedBy(id + "fuse")`
  - 10: target list included `qCreatedBy(fusedId, EntityType.BODY)`
- **Local verdict:** each note records, e.g.

  ```text
  $ ./target/release/fscript lint examples/example-06-bolted-flange.fs \
        --std onshape-std-library-mirror --max-warnings 0
  std library: onshape-std-library-mirror (FeatureScript 2960)
  1 file(s): 0 error(s), 0 warning(s), 0 info
  EXIT=0
  ```

- **Onshape response (verbatim, `docs/EXAMPLE_ROUND_FINDINGS.md` §F7):**

  ```text
  @opBoolean: CANNOT_RESOLVE_ENTITIES
      onshape/std/geomOperations.fs (const opBoolean)
      Feature Studio 3 (const <feature>)
  ```

  First insertion gave `Parts (0)` and the dialog’s confirm button stayed disabled. Static
  analysis of Feature Studio 3 showed **no notices**.
- **Mechanism:** a tools-only `UNION` preserves the identity of the tool that appears earliest
  in its query (`geomOperations.fs`), so the union operation owns no body of its own. Pointing
  `targets` at the union id resolves to nothing at run time.
- **Fixed forms (byte-verified):**

  ```featurescript
  // example-06-bolted-flange.fs:214-216
  // qCreatedBy(id + "fuse") resolved to nothing at run time and Onshape threw
  // "@opBoolean: CANNOT_RESOLVE_ENTITIES" (observed 2026-12-10).
  const fusedBody = qCreatedBy(flangeId, EntityType.BODY);
  ```

  ```featurescript
  // example-08-p-clip.fs:209-213
  // qCreatedBy(id + "merge") resolved to nothing and Onshape threw
  // "@opBoolean: CANNOT_RESOLVE_ENTITIES" at run time (observed 2026-12-10).
  opBoolean(context, id + "boltHole", {
          "tools" : qCreatedBy(holeToolId, EntityType.BODY),
          "targets" : qCreatedBy(id + "band", EntityType.BODY),
  ```

  ```featurescript
  // example-09-lofted-gusset.fs:207-214
  // id. qCreatedBy(id + "fuse") resolved to nothing and Onshape threw
  // "@opBoolean: CANNOT_RESOLVE_ENTITIES" at run time (observed 2026-12-10).
  opBoolean(context, id + "holes", {
          "targets" : qCreatedBy(id + "base", EntityType.BODY),
  ```

  ```featurescript
  // example-10-mirrored-bracket.fs:193-201
  // qCreatedBy(fusedId) resolves to nothing. ...
  "targets" : qCreatedBy(extrudeId, EntityType.BODY),
  ```
- **Why the linter missed it:** no operation-result / body-consumption model existed. Now
  partially covered by `invalid-operation-body-query` (warning, flow;
  `crates/fs-analysis/src/rules.rs:324`, `docs/RULES.md:140`) and `boolean-union-tools`
  (`rules.rs:318`), implemented in `crates/fs-analysis/src/operations.rs`.
- **Residual gap:** dynamic and helper-produced ids are deliberately left unknown; the ORCA
  integration report still lists “tools-only UNION attribution for loft helpers” as an
  unresolved verification gap. See §6 P0-2.

---

### A1 — unitless zero mixed with `Length` inside `vector(...)`

**Live regeneration failure observed in session 923.**

- **When:** MSG 0665, 2026-12-12 12:19:11; interpretation MSG 0668.
- **File:** `examples/orca/orca-fingers.fs`, sha256
  `c50b2080606a752f16720ceca12a48ad84836f719315d9588f222a2bab847545`, 185,201 bytes,
  header `FeatureScript 3132;`. Exact bytes:
  `examples/orca/linter-logs/123-all-fingers-completion/input-orca-fingers.fs`.
  Same defect present in the middle and pinky helpers.
- **Exact pre-fix code** (`123-all-fingers-completion/input-orca-fingers.fs:308-339`):

  ```featurescript
  function INDEX_extrude(context is Context, solidId is Id, offset is Vector,
          origin is Vector, sketchNormal is Vector, xDirection is Vector,
          extrudeDirection is Vector, points is array, depth is ValueWithUnits)
  {
      const profileId = solidId + "profile";
      INDEX_sketch(context, profileId,
              plane(origin + offset, sketchNormal, xDirection), points);
      ...
  }

  /* XZ sketches use a -Y plane normal so local sketch Y is world +Z. */
  function INDEX_extrudeXZ(context is Context, solidId is Id, offset is Vector,
          y0 is ValueWithUnits, y1 is ValueWithUnits, points is array)
  {
      INDEX_extrude(context, solidId, offset, vector(0, y0, 0),            // line 330
              -Y_DIRECTION, X_DIRECTION, Y_DIRECTION, points, y1 - y0);
  }

  function INDEX_extrudeXY(context is Context, solidId is Id, offset is Vector,
          z0 is ValueWithUnits, z1 is ValueWithUnits, points is array)
  {
      INDEX_extrude(context, solidId, offset, vector(0, 0, z0),            // line 337
              Z_DIRECTION, X_DIRECTION, Z_DIRECTION, points, z1 - z0);
  }
  ```

- **Local verdict:**

  ```text
  run 121-all-fingers-polish-check  exit 0   1 files, 1 ok, 0 failed
  run 122-all-fingers-polish-lint   exit 0
  std library: onshape-std-library-mirror (FeatureScript 2960)
  1 file(s): 0 error(s), 0 warning(s), 0 info
  run 123-all-fingers-completion    exit 0   1 file(s): 0 error(s), 0 warning(s), 0 info
  ```

- **Onshape static analysis:** clean. Capture
  `runs/onshape/captures/orca-fingers-static.json` for the same sha `c50b2080…`:
  `completion: "settled"`, `bufEqual: true`, all `sets[*].notices` empty.
- **Onshape regeneration response (verbatim DOM rows, Part Studio 17, MSG 0665):**

  ```text
  Can not add number and ValueWithUnits (map).
  169:9 onshape/std/vector.fs (operator+)
  314:19 Feature Studio 5 (INDEX_extrude)
  330:5 Feature Studio 5 (INDEX_extrudeXZ)
  438:9 Feature Studio 5 (const orcaIndexProximalBody)
  61:17 onshape/std/feature.fs (defineFeature)
  Part Studio 17 (ORCA Index Proximal Body 1)
  ```

  `Parts (0)`. Agent’s note: *“Our linter missed this runtime type issue? This is exactly cloud
  verification value.”*
- **Fix** (byte-verified in final `examples/orca/orca-fingers.fs:330,337`):

  ```featurescript
  INDEX_extrude(context, solidId, offset, vector(0 * millimeter, y0, 0 * millimeter),
  INDEX_extrude(context, solidId, offset, vector(0 * millimeter, 0 * millimeter, z0),
  ```

- **Why the linter missed it:** no unit/quantity inference over expressions. The linter does not
  evaluate `vector(...)`, and Onshape’s own static pass accepts the text; the failure is thrown
  by the runtime `operator+`. Integration report key `runtime_fix.detected_by`: “Onshape
  regeneration … not by the static linter.”

---

### A2 — four thumb loft features fail on the live kernel

**Live regeneration failures observed in session 923 (Part Studio 18).**

- **When:** MSG 0699, 2026-12-12 12:29:44; root-cause analysis MSG 0714–0716.
- **File:** `examples/orca/orca-fingers.fs`, sha256
  `9f0cea96e5abba2e941751f42e74354ca582fedfbc4c027e5fb5969840d69c32`, 185,331 bytes. Exact
  bytes: `examples/orca/linter-logs/131-all-fingers-runtimefix-lint/input-orca-fingers.fs`.
  Standalone thumb tables: `120-thumb-lint/input-orca-thumb-finger.fs` (sha `357a83f5…`).
- **Local verdict:**

  ```text
  run 130-all-fingers-runtimefix-check  exit 0   1 files, 1 ok, 0 failed
  run 131-all-fingers-runtimefix-lint   exit 0   1 file(s): 0 error(s), 0 warning(s), 0 info
  ```
- **Onshape regeneration responses (verbatim, Part Studio 18, MSG 0699):**

  ```text
  @opLoft: LOFT_INVALID
  1134:12 onshape/std/geomOperations.fs (const opLoft)
  3450:9 Feature Studio 5 (THUMB_loft)
  3529:24 Feature Studio 5 (const orcaThumbMetacarpalBody)
  Part Studio 18 (ORCA Thumb Metacarpal Body 1)

  @opLoft: LOFT_DIRECTION_ERROR
  1134:12 onshape/std/geomOperations.fs (const opLoft)
  3450:9 Feature Studio 5 (THUMB_loft)
  3585:26 Feature Studio 5 (const orcaThumbTrapezialBody)
  Part Studio 18 (ORCA Thumb Trapezial Body 1)

  @opLoft: LOFT_INVALID
  1134:12 onshape/std/geomOperations.fs (const opLoft)
  3450:9 Feature Studio 5 (THUMB_loft)
  3612:24 Feature Studio 5 (const orcaThumbDistalBody)
  Part Studio 18 (ORCA Thumb Distal Body 1)

  @opLoft: LOFT_FAILED
  1134:12 onshape/std/geomOperations.fs (const opLoft)
  3450:9 Feature Studio 5 (THUMB_loft)
  3672:25 Feature Studio 5 (const orcaThumbDistalSkin)
  Part Studio 18 (ORCA Thumb Distal Skin 1)
  ```

  `Parts (13)`.
- **Offending construction** (`131-…-input-orca-fingers.fs:3433-3475`): `THUMB_loft` built
  pairwise two-section ruled spans and then unioned them, re-sketched shared sections twice:

  ```featurescript
  for (var i = 0; i < size(checked) - 1; i += 1)
  {
      ...
      THUMB_sketchSection(context, startId, offset, checked[i], normal, xDirection);
      THUMB_sketchSection(context, endId, offset, checked[i + 1], normal, xDirection);
      const solidId = spanId + "loft";
      opLoft(context, solidId, {                       // line 3450
              "profileSubqueries" : [
                  qSketchRegion(startId, true),
                  qSketchRegion(endId, true)
              ],
              "bodyType" : ToolBodyType.SOLID
      });
      ...
  }
  THUMB_unionBodies(context, loftId + "spanUnion", spanIds);
  return spanIds[0];
  ```

  Measured-table audit found two self-intersecting sections and winding-sign flips:
  `THUMB_TRAPEZIAL_CAVITY` at `"position" : 9.000000`
  (`131-…-input-orca-fingers.fs:2806-2812`):

  ```featurescript
  vector(8.310000, -10.140000), vector(7.940000, -10.140000), vector(8.940000, -9.140000),
  vector(8.940000, 9.140000), vector(7.940000, 10.140000), vector(8.310000, 10.140000),
  vector(7.310000, 9.140000), vector(7.310000, -9.140000)
  ```

  and `THUMB_DISTAL_SKIN_CAVITY` at `"position" : 27.500000`; plus winding changes in
  `THUMB_DISTAL_BODY_SECTIONS` / `THUMB_DISTAL_SKIN_SECTIONS`.
- **Why the linter missed it:** no geometric kernel, no profile validation. The OpenCASCADE
  mirror passed (OCCT auto-aligns; Onshape does not). `integration-report.json`
  `thumb_single_loft.verification`: “Local OCCT bisection … found no failing combination;
  Onshape-specific loft validation requires live regeneration.”
- **Fix:** normalize every section table to counter-clockwise angular order about its centroid
  (preserving vertices), switch `THUMB_loft` to one multi-section `opLoft`, and filter
  near-coincident stations (`THUMB_MIN_SECTION_SPACING_MM = 0.5`).

---

### A3 — winding-normalized metacarpal still fails

- **When:** MSG 0734, 2026-12-12 13:08:12; interpretation “Still LOFT_INVALID. Winding fix not
  enough.”
- **File:** `orca-fingers.fs`, sha256
  `14c46c08655ba66f2feb517b0df73c8b4546c5707b320296b2cf85b4807cbf94`, 185,159 bytes. Exact
  bytes: `examples/orca/linter-logs/135-all-fingers-thumbfix-lint/input-orca-fingers.fs`.
- **Local verdict:** runs `134-check` / `135-lint`, exit 0, `0/0/0`.
- **Onshape response (verbatim, Part Studio 19, MSG 0734):**

  ```text
  @opLoft: LOFT_INVALID
  1134:12 onshape/std/geomOperations.fs (const opLoft)
  3446:9 Feature Studio 5 (THUMB_loft)
  3521:24 Feature Studio 5 (const orcaThumbMetacarpalBody)
  61:17 onshape/std/feature.fs (defineFeature)
  Part Studio 19 (ORCA Thumb Metacarpal Body 1)
  ```

- **Why:** the pairwise-span chain itself was the remaining cause, not profile winding.
  Switching to a single multi-section `opLoft` (as in A2’s final fix) cleared it.
- **Evidence note:** the notice stack line `3446:9` matches this snapshot’s `opLoft` call; an
  identical-looking notice on `Part Studio 19` was later confirmed stale for a newer revision
  whose `opLoft` is at `3467`.

---

### A4 — trapezial cavity island

- **When:** MSG 0774, 2026-12-12 13:38:34; probe confirmation MSG 0777; root cause MSG 0779.
- **File:** `orca-fingers.fs`, sha256
  `4af4371b6630b30bf8b468981e004bf02d092ca3c4de2b25216bd171d3f82a39`, 186,164 bytes. Exact
  bytes: `examples/orca/linter-logs/143-all-fingers-spacing-lint/input-orca-fingers.fs`.
- **Local verdict:** runs `143-all-fingers-spacing-lint` and `146/147-final-clean-module`,
  exit 0, `0/0/0`.
- **Onshape response (verbatim, Part Studio 21, MSG 0774):**

  ```text
  @opLoft: LOFT_FAILED
  1134:12 onshape/std/geomOperations.fs (const opLoft)
  3485:5 Feature Studio 5 (THUMB_loft)
  3607:26 Feature Studio 5 (const orcaThumbTrapezialBody)
  61:17 onshape/std/feature.fs (defineFeature)
  Part Studio 21 (ORCA Thumb Trapezial Body 1)
  ```

  Probe confirmation (temporary `orcaTrapProbeCavity`, Part Studio 21):

  ```text
  @opLoft: LOFT_FAILED
  3485:5 Feature Studio 5 (THUMB_loft)
  3718:7 Feature Studio 5 (const orcaTrapProbeCavity)
  Part Studio 21 (ORCA Trap Probe Cavity 1)
  ```
- **Exact offending table** (`143-…-input-orca-fingers.fs:2775-2816`): the last
  `THUMB_TRAPEZIAL_CAVITY` section is a disconnected island; it jumps from the previous
  section’s x-range to `x ≈ 7.31–8.94` at `z = 9`, so the loft profile crosses itself.
- **Why:** no section-table geometry validation. Fixed by removing the z=9 island; later
  superseded by the prism change and finally the solid fallback.

---

### A5 — non-manifold boolean in the trapezial hollow/stalk construction

- **When:** MSG 0795–0800, 2026-12-12 13:49:58–13:51:06.
- **File:** `orca-fingers.fs`, sha256
  `4dbd7a207df389d502891ce5b36c23f4a030e4a702785eab8bcc69c39088f690`, 185,822 bytes. Exact
  bytes: `examples/orca/linter-logs/153-all-fingers-cavity-lint/input-orca-fingers.fs`.
- **Local verdict:** runs `153-all-fingers-cavity-lint` (and `152-check`), exit 0, `0/0/0`.
- **Onshape response (verbatim, Part Studio 21, MSG 0796):**

  ```text
  @opBoolean: BOOLEAN_NON_MANIFOLD_RESULT
  154:12 onshape/std/geomOperations.fs (const opBoolean)
  3516:5 Feature Studio 5 (THUMB_subtractBodies)
  3600:9 Feature Studio 5 (const orcaThumbTrapezialBody)
  61:17 onshape/std/feature.fs (defineFeature)
  Part Studio 21 (ORCA Thumb Trapezial Body 1)
  ```
- **Exact pre-fix code** (`153-…-input-orca-fingers.fs:3505-3521, 3594-3601`):

  ```featurescript
  function THUMB_subtractBodies(context is Context, cutId is Id, targetId is Id, toolIds is array)
  {
      ...
      opBoolean(context, cutId + "boolean", {        // line 3516
              "tools" : qUnion(tools),
              "targets" : qCreatedBy(targetId, EntityType.BODY),
              "operationType" : BooleanOperationType.SUBTRACTION
      });
  }
  ```

  ```featurescript
  const cavityId = THUMB_loft(context, id + "cavity", offset, cavitySections, Z_DIRECTION, X_DIRECTION);
  THUMB_subtractBodies(context, id + "hollow", bodyId, [cavityId]);   // line 3600
  ```
- **Why:** no boolean-topology reasoning. OCCT produced one valid solid; Onshape returned a
  non-manifold result. Final delivered feature is one `THUMB_loft` over
  `THUMB_TRAPEZIAL_SECTIONS` with no cavity/stalks (`thumb_trapezial_solid` in the integration
  report).

---

## 4. Rejected / non-divergent items

These were examined and deliberately **not** counted as linter false all-clears:

1. **Positive controls.** `runs/onshape/control-broken.fs` (`const` → `case`) is flagged by
   both sides (`extraneous input 'case' expecting {… TOP_SEMI}` vs
   `error[syntax-error]: expected a declaration, found identifier 'case'`). The examples-round
   missing-`TOP_SEMI` control likewise fails both. They validate the read path.
2. **Stale Part Studio notices.** `BOOLEAN_NON_MANIFOLD_RESULT` and `PATTERN_SELECT_PARTS`
   lingered in Part Studios 18/21/23 from older instances. In particular a newer revision
   `67933920…` shows the older `3516:5` stack line although its own `opBoolean` is at `3481`;
   the final revision `ef4c1cdd…` regenerated in a fresh Part Studio 23 with an empty notice
   group. These are monitor staleness, not divergences.
3. **Probe artifacts.** `No matching function for …::orcaTrapProbeBody(Context, Id (array), map)`
   came from temporary probe features removed from the studio; the declared signature is
   `id is Id`, so the message reflects removed probe revisions, not delivered code.
4. **Reverse direction (linter stricter).** Of 82 observable mutants: 72 both, 10 linter-only,
   **0 Onshape-only**. Of 49 corpus studios: 0 Onshape-only notices. Documented
   “beyond Onshape static” rules (`bound-spec-unit-dimension`, `bound-spec-integer`,
   `return-type-mismatch`, …) are intentional linter-stricter checks.
5. **Linter-only index warnings.** `unused-declaration` / syntax warnings on module revisions
   (`index-*`, `task1-lock-*` runs) had no same-bytes Onshape comparison; not false all-clears.
6. **Core/examples static agreement.** `orca-hand-core.json` (`1a0edd5f…`),
   `orca-hand-core-r2.json` (`58496da8…`), `orca-current-visual-debug.json`,
   `orca-part-studio-16-regeneration.json` (`90eeffaa…`, 0 static notices, 6 parts, 0 runtime
   errors) and `examples-2026-12-10.json` (ex01–ex05, all clean) agree between linter and
   Onshape.

---

## 5. Exact-byte and capture index

Linter-log snapshots (all under `examples/orca/linter-logs/`):

| Run dir | sha256 (16) | Bytes | Used for |
|---|---|---:|---|
| `123-all-fingers-completion/input-orca-fingers.fs` | `c50b2080606a752f` | 185,201 | A1 |
| `131-all-fingers-runtimefix-lint/input-orca-fingers.fs` | `9f0cea96e5abba2e` | 185,331 | A2 |
| `135-all-fingers-thumbfix-lint/input-orca-fingers.fs` | `14c46c08655ba66f` | 185,159 | A3 |
| `143-all-fingers-spacing-lint/input-orca-fingers.fs` | `4af4371b6630b30b` | 186,164 | A4 |
| `153-all-fingers-cavity-lint/input-orca-fingers.fs` | `4dbd7a207df389d5` | 185,822 | A5 |
| `161-all-fingers-solid-lint/input-orca-fingers.fs` | `ef4c1cdd9976d3c9` | 181,715 | final (equals delivered file) |
| `120-thumb-lint/input-orca-thumb-finger.fs` | `357a83f5…` | 83,955 | thumb tables |

Onshape captures under `runs/onshape/captures/`: `orca-fingers-static.json` (A1 static, zero
notices), `orca-control-broken.json`, `orca-hand-core.json`, `orca-hand-core-r2.json`,
`orca-current-visual-debug.json`, `orca-part-studio-16-regeneration.json`,
`examples-2026-12-10.json`, `p2b-mutants.json`, `p2b-items.json`.

Notes/docs: `examples/notes/orca-onshape-verification.md` (§2 early “zero static divergence”,
§6.2 fingers), `examples/orca/fingers/integration-report.json` (`runtime_fix`,
`thumb_loft_normalization`, `thumb_single_loft`, `thumb_section_spacing`,
`thumb_cavity_island_removal`, `thumb_trapezial_cavity_prism`, `thumb_trapezial_solid`,
`verification_gaps`), `examples/notes/example-0{6,7,8,9}-*.md`,
`examples/notes/example-10-mirrored-bracket.md`,
`docs/EXAMPLE_ROUND_FINDINGS.md` (F6, F7), `docs/EXAMPLE_ROUND_ROOT_CAUSES.md` (RC-9, RC-10),
`docs/EXAMPLE_ROUND_DYNAMIC_SUPPRESSION_REVIEW.md`.

---

## 6. Linter / syntax-checker boost: gap → concrete proposal

The evidence supports a split strategy: close the statically decidable gaps, and stop pretending
kernel behaviour can be linted.

### P0 — statically decidable, high value

1. **Imported-symbol collision coverage (B1).** `duplicate-imported-top-level` exists. Add the
   example-07 source as a permanent fixture; verify behaviour for qualified imports, re-exports
   through `common.fs`, and the enum/type/function cases that Onshape fixtures show as silent.
   Keep the rule scoped to what Onshape actually rejects.
2. **Operation/body provenance residuals (B2, and the ORCA `verification_gaps` entry).**
   `invalid-operation-body-query` and `boolean-union-tools` exist in
   `crates/fs-analysis/src/operations.rs`. Close the known residual classes:
   helper-produced ids (`THUMB_unionBodies`-style opaque helpers), conditional producers, and
   pattern-transform ids. Add examples 06/08/09/10 plus the ORCA loft helpers as regression
   fixtures, and re-run the diagnostic-suppression audit in
   `docs/EXAMPLE_ROUND_DYNAMIC_SUPPRESSION_REVIEW.md` to prove no over-suppression returns.
3. **Expression unit consistency for literals (A1).** New check: a `vector(...)` constructor (or
   a `+`/`-` expression) that mixes unitless numeric literals with `ValueWithUnits` operands.
   Onshape static accepts it and regeneration throws, so it is “beyond Onshape static” in the
   same sense as `bound-spec-unit-dimension`; severity should reflect a guaranteed regeneration
   throw (error, or warning with the established beyond-static wording). Add the index/middle/
   pinky helper as the fixture. The rule must not fire on whole-vector scaling such as
   `vector(0, -8.5) * millimeter`, which is legal.

### P1 — feasible but needs care

4. **Literal loft-section table validation (A2–A4).** For fully literal section tables, a guard
   can compute polygon simplicity, signed-area consistency, angular start order, minimum
   station spacing and island detection. Evidence from A2/A4 shows exactly these defects. Keep
   it conservative (literal data only, vertex-set-preserving checks) and default it to warning/
   info until calibrated, because measured tables are approximations by design.
5. **Boolean topology (A5).** Not statically decidable. Do **not** add a rule. Instead require a
   live-regeneration gate for any feature that performs subtraction/union of lofted or helper-
   produced bodies, and teach the harness to separate static notices from regeneration runtime
   errors.

### P1 — harness and process

6. **Capture discipline.** Every cloud run should store `sha256`, `header_version`, phase
   (`static` vs `regeneration`), fresh-vs-reused Part Studio, and the full notice stack, as
   `orca-fingers-static.json` and `orca-part-studio-16-regeneration.json` already do. Add
   stale-notice filtering (compare stack line numbers and element ids to the snapshot).
7. **Regression matrix.** Add all A1–A5 sources and B1/B2 pre-fix reconstructions to
   `tests/onshape/cases/` and `crates/fs-lint/tests/`, then re-run the mutant and corpus
   differentials. Track “Onshape-only findings” as a first-class metric; it is currently 0 for
   static and should stay 0, while the regeneration set gains these five cases.

### What not to do

- Do not lower or suppress existing checks to make these cases quiet; the fixes above are new
  targeted analyses, and the example sources were changed for real geometric reasons.
- Do not claim parity with the Onshape kernel. The linter’s honest boundary is: static grammar,
  semantics, std signatures, literal data validation, and operation provenance. Kernel
  behaviour (loft acceptance, boolean manifoldness, unit arithmetic at run time) belongs to the
  live verification stage.

---

## 7. Bottom line

- **Static Onshape error missed by the linter: one** (B1, imported `LENGTH_BOUNDS`), now fixed
  by `duplicate-imported-top-level`.
- **All other confirmed cases passed Onshape static analysis too.** They are regeneration/
  runtime/kernel failures: B2 (four example files), A1 (unit-mixing), A2–A5 (loft profiles,
  winding, island, non-manifold boolean). For these, the local linter and Onshape static
  analysis *agreed*; only a live Part Studio regeneration disagreed.
- The linter is not “missing syntax errors” in general; the differential evidence says the
  opposite. The real exposure is (a) a small set of statically knowable contracts it does not
  yet model (B1’s family, operation provenance, literal unit mixing), and (b) a class of
  geometric/kernel failures that no static checker can own. The boost should spend effort on
  (a) and on making (b) visible through the cloud harness rather than through lint output.
