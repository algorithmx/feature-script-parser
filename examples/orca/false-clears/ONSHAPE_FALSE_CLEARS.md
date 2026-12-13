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
   live-verification harness, not a lint rule. Section 7 maps each case to a concrete change.
5. **Re-verified (section 6).** Every recorded Onshape verdict was reproduced live on 2026-12-12:
   the 12 regeneration failures twice (A5 three times), B1 twice on a reconstructed source, and
   every screenshot was checked against its record. A1–A5 are **still** linter false negatives
   today; B1 and B2 are now reported by the linter.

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
  Live Onshape names the imported declaration at `onshape/std/valueBounds.fs 265:14`
  (re-verification, 2026-12-12), one line above the mirror's `valueBounds.fs:266`.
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
  10 `de644f7f4e9b1c85e44d571e3e4d3de91404178f2a94ba37370cd9806a40e4ad`
  (computed from the file at `9cdef11`; the three recorded hashes still match the files at that
  commit).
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
  (`rules.rs:322`), implemented in `crates/fs-analysis/src/operations.rs`.
- **Residual gap:** dynamic and helper-produced ids are deliberately left unknown; the ORCA
  integration report still lists “tools-only UNION attribution for loft helpers” as an
  unresolved verification gap. See §7 P0-2.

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

## 6. Independent re-verification (2026-12-12)

A re-verification pass re-checked every case of section 3 first-hand, against the files on disk and
against live Onshape, without relying on the sessions' notes, captures or transcripts. **Verdict:
every recorded Onshape verdict is real and repeatable** (B1 and B2 on reconstructed sources). The
12 regeneration failures, A1–A5 and the four B2 features, were reproduced live twice, A5 three
times, with the same message, position, stack rows and dialog state. B1's static error was
reproduced live twice on a reconstructed source. The current linter is still silent on A1–A5, so
those five remain linter false negatives; B1 and B2 are no longer all-clears. Three details of the
records needed correcting (6.9).

"Independent" means independent of the original sessions' interpretation. Passes 1 and 2 are two
runs of one procedure by one agent in one document, six hours apart: they show that the result is
*repeatable*, not that two examiners agree. The evidence is in `examples/orca/false-clears/`
under `reverification/`. The Onshape records and the screenshots are not committed: they show the
account name of the session and name the verification document, so they stay in the working copy
that produced them. The bundle's README says what is in git.

### 6.1 Method

| Step | What was done | Evidence in `reverification/` |
|---|---|---|
| 1. Current linter | `fscript check` and `fscript lint --std onshape-std-library-mirror --max-warnings 0` on the five exact-byte A snapshots (`cases/<case>/source-orca-fingers.fs`) and on reconstructed pre-fix B1 and B2 sources; `target/release/fscript` 0.1.0 at `9cdef11` | `local-linter-rerun.txt` |
| 2. Linter without the two rules | the tree before the commit that introduced `duplicate-imported-top-level` and `invalid-operation-body-query` (`4ad05f5`, parent of `e4337b9`), built in a throwaway target directory | `local-linter-prerule.txt` |
| 3. Live Onshape, pass 1 (09:32–10:09 UTC) | per case: source committed to Feature Studio 6 of the verification document, buffer read back through the REST API, compile, one fresh Part Studio, the recorded feature inserted through Search tools, DOM state and screenshot | `<case>-onshape-static.json`, `<case>-onshape-regeneration.json` |
| 4. Live Onshape, pass 2 (15:16–15:25 UTC) | the same with new Part Studios, plus the notices panel scrolled to the case's Part Studio before each screenshot | `<case>-pass2-onshape-static.json`, `<case>-pass2-onshape-regeneration.json` |
| 5. Compared and viewed | the two passes field by field (`tools/compare_passes.py`); every screenshot viewed (`tools/compare_visual.py`, `tools/zoom_crops.py`) | `pass-comparison.txt`, `visual-check.txt`, `visual-readings.json` |

In both passes and for all nine regeneration cases the sha256 recorded before the commit, the
sha256 of the file on disk and the sha256 read back from Feature Studio 6 after the commit are
equal; the compile settled with the buffer equal and zero Feature Studio notices.

Pass 2 exists because of one defect of pass 1's pictures: the notices panel lists its sets by
element name, so the set of a fresh Part Studio is below the visible part. Pass 1's regeneration
pictures show the failing dialog but not the notice text; pass 2 scrolled the panel first. Pass 2
also opened a healthy feature for A3 and photographed its dialog, OK enabled, as a control.

### 6.2 The linter today

| Input | `fscript check` | `fscript lint`, current build | `fscript lint`, build before the two rules |
|---|---|---|---|
| A1–A5 exact-byte snapshots | exit 0 | 0 errors, 0 warnings, 0 info, exit 0 | not run |
| B1 reconstructed source | exit 0 | `error[duplicate-imported-top-level]` at 21:7, exit 1 | 0 errors, 0 warnings, 0 info, exit 0 |
| B2-06, 08, 09, 10 reconstructed sources | exit 0 | `warning[invalid-operation-body-query]` at 216:27, 213:29, 214:29, 201:29; exit 1 each | 0 errors, 0 warnings, 0 info, exit 0 |

- **A1–A5 are still false all-clears of the linter.** `check` and `lint` pass today on the very
  bytes that fail in Onshape. "Fixed" in the case index refers to the sources; the linter gaps are
  open and are the subject of section 7.
- **B1 and B2 are no longer all-clears:** the current linter reports both.
- A linter built without the two rules gives the recorded all-clear on B1 and B2. That shows the
  record is consistent with the code, nothing more: it does not authenticate the runs of
  2026-12-10, and a linter without the rule is silent on any code of that shape.
- None of this touches point 1 of the executive summary: the differential scorecards measure
  static analysis, and A1–A5 pass Onshape's static analysis as well as the linter's.

### 6.3 Live Onshape

`tools/compare_passes.py`: **9 cases, 12 failing insertions; every compared field is the same in
both passes for 9 of 9 cases; pass 2 saw the expected message for 12 of 12 insertions.** The
compared fields are, per case, the three sha256 values, bytes, header version, compile outcome and
both static records and, per failing insertion, message, line and column, severity, icon class and
title, stack rows (Part Studio number replaced), dialog title, OK disabled, OK class and Parts count.

| Case | Feature inserted | Message, position (as recorded) | Part Studio, pass 1 → pass 2 | Verdict |
|---|---|---|---|---|
| A1 | ORCA Index Proximal Body | `Can not add number and ValueWithUnits (map).` at `169:9` | 28 → 38 | Confirmed |
| A2 | ORCA Thumb Metacarpal Body | `@opLoft: LOFT_INVALID` at `1134:12` | 29 → 39 | Confirmed |
| A2 | ORCA Thumb Trapezial Body | `@opLoft: LOFT_DIRECTION_ERROR` at `1134:12` | 29 → 39 | Confirmed |
| A2 | ORCA Thumb Distal Body | `@opLoft: LOFT_INVALID` at `1134:12` | 29 → 39 | Confirmed |
| A2 | ORCA Thumb Distal Skin | `@opLoft: LOFT_FAILED` at `1134:12` | 29 → 39 | Confirmed |
| A3 | ORCA Thumb Metacarpal Body | `@opLoft: LOFT_INVALID` at `1134:12` | 30 → 40 | Confirmed |
| A4 | ORCA Thumb Trapezial Body | `@opLoft: LOFT_FAILED` at `1134:12` | 31 → 41 | Confirmed |
| A5 | ORCA Thumb Trapezial Body | `@opBoolean: BOOLEAN_NON_MANIFOLD_RESULT` at `154:12` | 32 → 42 | Confirmed |
| B2-06 | Bolted Flange | `@opBoolean: CANNOT_RESOLVE_ENTITIES` at `154:12` | 33 → 34 | Confirmed, reconstructed source |
| B2-08 | P-Clip Hose Clamp Band | `@opBoolean: CANNOT_RESOLVE_ENTITIES` at `154:12` | 25 → 35 | Confirmed, reconstructed source |
| B2-09 | Lofted Gusseted Bracket | `@opBoolean: CANNOT_RESOLVE_ENTITIES` at `154:12` | 26 → 36 | Confirmed, reconstructed source |
| B2-10 | Mirrored Bracket | `@opBoolean: CANNOT_RESOLVE_ENTITIES` at `154:12` | 27 → 37 | Confirmed, reconstructed source |
| B1 | none (Feature Studio only) | `Duplicate top level symbol name 'LENGTH_BOUNDS'`, live at `21:7` | Feature Studio 6, uncommitted buffer | Confirmed, reconstructed source |

In every regeneration row the feature dialog stayed open with OK disabled and `Parts (0)`.

Per case:

- **A1.** The error is thrown at run time by `operator+` in `onshape/std/vector.fs` (`169:9`),
  reached from `INDEX_extrudeXZ` (`330:5`) and `INDEX_extrude` (`314:19`). Onshape's static
  analysis accepts the same bytes (`reverification/A1-onshape-static.json`: settled, zero notices).
- **A2–A4.** All fail inside `THUMB_loft` (`opLoft`, `1134:12`), reached from the feature's
  definition. The sources are not broken as a whole: in pass 1 each of the A3, A4 and A5 snapshots
  also accepted `ORCA Thumb Trapezial Body`, `ORCA Thumb Distal Body` and `ORCA Thumb Distal Skin`
  (`Parts (1)`, `(2)`, `(3)`), and the A3 control of pass 2 shows a healthy dialog with OK enabled.
- **A5.** `opBoolean` (`154:12`) in `THUMB_subtractBodies` (`3516:5`) returns a non-manifold result.
- **B2.** Four features, one mechanism. Every live stack is `opBoolean`, then the feature's own
  constant (`220:9` `boltedFlange`, `211:9` `pClipBand`, `209:9` `loftedGussetBracket`, `196:9`
  `mirroredBracket`), then `defineFeature`. The reruns inserted the four features from per-file
  reconstructed sources in Feature Studio 6; the original observation was the merged module in
  Feature Studio 3.
- **B1.** The reconstruction reverts the rename in the post-fix file, which puts the constant on
  line 21: the live position is `21:7` against the recorded `250:7`, with the same message. Live
  Onshape names the imported declaration at `onshape/std/valueBounds.fs 265:14`; the repository's
  mirror, library 2960 against the live 3132, has it on line 266. The two accompanying markers,
  `Unused declaration: LENGTH_BOUNDS` and `Multiple declarations for LENGTH_BOUNDS.`, were seen as
  well.
- **Severity.** Onshape files every regeneration failure but A1 as `info`, icon title `Modeling
  information`; A1 is `warning`, `Runtime warning`. What makes them failures is the dialog: OK
  disabled and `Parts (0)`.

### 6.4 Pass 3: a third run of B1 and A5

After the pictures had been checked, B1 and A5 were run once more through the repository's own
harness (`tools/onshape/driver.mjs`), in the browser and with nothing created in the document:

- **B1:** the reconstructed source set as the uncommitted buffer of Feature Studio 6 gave the same
  three notices at the same positions (`reverification/B1-pass3-onshape-static.json`); the buffer
  was put back and equals the committed source again.
- **A5:** `ORCA Thumb Trapezial Body` inserted into the existing, empty Part Studio 42 gave the
  same notice, text for text as in pass 2. A second control, `ORCA Thumb Distal Body` from the same
  source, had OK enabled, `Parts (1)` and no notice. Both dialogs were cancelled
  (`reverification/A5-pass3-onshape-regeneration.json`, `reverification/screenshots/A5-pass3-*.png`).

### 6.5 What the live stacks add to the quoted blocks

`reverification/tools/compare_visual.py` sets every notice quoted in the verbatim blocks of
section 3 against the live records: 9 quoted notices (the B2 block stands for four), each equal to
a live notice of pass 1 and of pass 2, same message and the quoted rows in the same order with the
same line and column, studio numbers replaced.

- Rows the live stacks have and the quoted blocks do not:
  - the `defineFeature` row, `61:17 onshape/std/feature.fs (defineFeature)`, in the A2 stacks (the
    A3–A5 blocks quote it);
  - the bare closing row `Part Studio N` of every stack;
  - for B2, the position `154:12` and the four `const` rows behind the `<feature>` placeholder.
- Rows that were not seen again: the two probe rows of A4, `3718:7 … (const orcaTrapProbeCavity)`
  and the probe's Part Studio row. They came from a temporary feature of the original session that
  the re-verification did not re-create.

### 6.6 The screenshots

- 63 pictures, 58 of passes 1 and 2 and 5 of pass 3, were each viewed in full by the agent's image
  vision. `reverification/visual-check.txt` has one line per picture: 63 agree with their record,
  none contradicts it.
- For the 15 pictures that show a notice, what was read off the picture is typed in
  `reverification/visual-readings.json`; `reverification/tools/compare_visual.py` shows it equals
  the record stored next to the picture, character for character.
- What the pictures show that the records do not say: a failing dialog has a red title and its OK
  button at opacity 0.2 (`disabled`), and the Features header a red "!" badge; the healthy controls
  have a dark title and a solid green OK.
- One difference between pictures is explained. The OK button of the pass-1 pictures `A1`, `B2-08`,
  `B2-09` and `B2-10` `-regeneration.png` has a lighter tint than in the others. It is the hover
  colour of the disabled button: with the pointer moved onto the OK of the failing A5 dialog in
  pass 3, the page reported the colour change `rgb(0, 148, 0)` → `rgb(116, 206, 58)` and back
  (`hoverExperiment` in `reverification/A5-pass3-onshape-regeneration.json`), and the hovered
  picture has that tint to the decimal. Nothing about the failure differs in those four pictures.
- Limits of this check: one viewer, an agent and not a person; three selected field values were
  misread at full size and corrected from zooms, and field values are not part of the verdict. The
  two OCR readings kept in `reverification/` (`screenshot-check.*`, `ocr-second-opinion.*`) were
  not relied on.

### 6.7 Limits

- B1 and B2 ran on **reconstructed sources**, because the original bytes were never preserved. A
  reconstruction is the post-fix file with one documented fix reverted;
  `reverification/tools/reconstruct_prefix.py` asserts each substitution count.
- B2 as originally observed was the merged module `examples/all-examples-2.fs` in Feature Studio 3;
  the reruns used per-file sources in Feature Studio 6.
- The sessions' own Part Studios 17–23 and captures (`runs/onshape/captures/*.json`) were not
  re-read. What was verified is that the same source bytes fail the same way today.
- The final delivered module and the rejected items of section 4 were not re-run.
- Passes 1 and 2 used the same capture code, login and document; pass 3 repeated B1 and A5 only.

### 6.8 State left in the Onshape document `fs-linter-verification`

- Passes 1 and 2 created Part Studios 25–42, nine each; pass 3 reused Part Studio 42 and created
  nothing. Part Studios 25 and 26 no longer existed when pass 3 first read the document.
- According to the records no failing feature was committed. Every Part Studio ended empty
  (`Features (4)`, `Parts (0)`) except the pass-1 studios of A3, A4 and A5 (30, 31, 32), which
  held the three healthy features accepted as probes (`Features (7)`, `Parts (3)`).
- **Cleanup, 2026-12-13, at the owner's request.** The 16 Part Studios the passes had left, 27–42,
  were deleted: one request per element through the repository's harness, each id checked against
  the records before and against the element list after. The document went from 46 to 30 elements,
  and the 30 left are exactly the others: Part Studios 1–24 and Feature Studios 1–6. Onshape's
  Trash page does not list the deleted studios; treat them as gone.
- Feature Studio 6, the scratch studio of the passes, is kept. It holds the A5 snapshot
  (`4dbd7a20…`, unchanged by the cleanup) and is marked as having uncommitted edits (an asterisk in
  the element strip), a leftover of the B1 buffer checks; its buffer equals the committed source.
  Feature Studios 1 and 2 carried the same marker before pass 3.

### 6.9 Corrections made to this report

- B2, "Why the linter missed it": `boolean-union-tools` is registered at
  `crates/fs-analysis/src/rules.rs:322`, not at `:318`.
- B2, per-file post-fix shas: the sha256 of example 10 was missing and is now recorded.
- B1, collision path: added where live Onshape places the imported declaration
  (`onshape/std/valueBounds.fs 265:14`).
- Executive summary and bottom line: now say that A1–A5 remain linter false negatives.

---

## 7. Linter / syntax-checker boost: gap → concrete proposal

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

## 8. Bottom line

- **Static Onshape error missed by the linter: one** (B1, imported `LENGTH_BOUNDS`), now fixed
  by `duplicate-imported-top-level`.
- **All other confirmed cases passed Onshape static analysis too.** They are regeneration/
  runtime/kernel failures: B2 (four example files), A1 (unit-mixing), A2–A5 (loft profiles,
  winding, island, non-manifold boolean). For these, the local linter and Onshape static
  analysis *agreed*; only a live Part Studio regeneration disagreed.
- **Re-verified on 2026-12-12 (section 6).** Every case was reproduced live: A1–A5 and B2 twice,
  A5 three times, B1 and B2 on reconstructed sources; every screenshot was checked against its
  record. Of the seven cases, A1–A5 are still linter false negatives today; B1 and B2 are
  reported by the current linter.
- The linter is not “missing syntax errors” in general; the differential evidence says the
  opposite. The real exposure is (a) a small set of statically knowable contracts it does not
  yet model (B1’s family, operation provenance, literal unit mixing), and (b) a class of
  geometric/kernel failures that no static checker can own. The boost should spend effort on
  (a) and on making (b) visible through the cloud harness rather than through lint output.
