# Onshape check results (document fs-linter-verification, Feature Studio 1, Part Studio 1)

Method: UTF-8 file server, line-by-line paste with Shift+Home, commit, notices panel, Part Studio insert via alt+C search, cancel/delete afterwards. Monitor Part Studio 1 was ON.

## 01–09 (re-run 2026-12-06 22:1x–22:26 CST)

Recovery attempted 2026-12-06 22:17 CST from transcript `sand-subagent-d4b94067-6d74-8edd-87bc-3f99a5cc40f1` (the computer-use agent that pasted checks 01–15). ReadTranscript and SearchTranscripts both returned: no session, agent, or subagent readable from this executor session has that id. No local copy of the 01–09 notices, PROBE lines, or agent commentary was found on disk. The only leftover `/tmp/computer-use/` screenshots are from the 09b–15 restart (22:11–22:12 CST, Asia/Shanghai) and show only check 15. What still survives from the earlier write-up: 01–09 were all run in that session; check 09 was expected to hit linter errors `bound-spec-shape` / `typecheck-failed`. No per-check markers, feature-offer, runtime notices, or verdicts can be recovered here. Re-run 01–09, or read that transcript from a session that is allowed to open it (the FeatureScript main chat that launched the agent).

### 01 setAttribute name optional (3132)
- Header prediction: linter info missing-definition-field on `name`; expect no editor markers; "ZZ chk01" regenerates; PROBE 01.setPlain / 01.setTyped / 01.getTyped / 01.getPlain / 01.setNamed / 01.getNamed.
- Observed (re-run 2026-12-06): Editor markers: none (no red/yellow; commit clean). Feature "ZZ chk01" offered: yes; regenerated OK, no runtime error notice ("Result: Regeneration complete").
  PROBE 01.setPlain (no name) => ok
  PROBE 01.setTyped (no name) => ok
  PROBE 01.getTyped (pattern, no name) => 1
  PROBE 01.getPlain (pattern, no name) => 1
  PROBE 01.setNamed (control) => ok
  PROBE 01.getNamed (control) => 1
  Feature deleted afterwards; Part Studio 1 back to default.
- Verdict: CONFIRMS (name is optional for plain and typed attributes; no editor markers).

### 02 feature precondition var/assign (3132)
- Header prediction: linter warning predicate-declaration (A), predicate-side-effect (B), info precondition-unrecognized-statement. Observe markers and whether "ZZ chk02a/b" are offered.
- Observed (re-run 2026-12-06, FeatureScript notices panel; committed OK):
  - WARNING (yellow) 11:14 "Nonconforming feature function 'chk02a': precondition analysis failed"
  - INFO 13:5 "Variable local set but not used"
  - WARNING (yellow) 14:9 "Unexpected statement type (variable declaration)"
  - WARNING (yellow) 22:14 "Nonconforming feature function 'chk02b': precondition analysis failed"
  - WARNING (yellow) 25:9 "Unexpected statement type (assignment)"
  No red errors. "ZZ chk02a var" / "ZZ chk02b assign": NOT offered (Alt+C search "ZZ chk02" and "ZZ" -> "No items match your search"), so no regeneration / PROBE output.
- Verdict: MIXED. Severity matches (warnings for var-decl and assignment in feature precondition, plus an info), but both features are silently hidden from the feature list ("Nonconforming feature function ... precondition analysis failed"), so the "features work -> relax to info" branch does NOT hold.

### 03 function precondition const and C-for (3132)
- Header prediction: linter warning predicate-declaration (A,B), predicate-side-effect (B). Observe markers on [A]/[B] and PROBE 03.*.
- Observed (re-run 2026-12-06): Editor markers: none (FeatureScript notices empty after commit; no red/yellow). "ZZ chk03" offered: yes; regenerated with one yellow WARNING at runtime:
  "Precondition of sumAllowed failed (isIn(entry.key, allowed))" at 25:9 (sumAllowed) <- 53:55 (const chk03) / 35:19 (probe) / 53:9 (const chk03) <- onshape/std/feature.fs (defineFeature) 61:17; "Result: Regeneration complete".
  PROBE 03.fnPre ok => 3
  PROBE 03.fnPre bad key => THROWS  (exception text: "Execution error")
  PROBE 03.cfor ok => true
  PROBE 03.cfor bad => false
  Feature cancelled afterwards (Part Studio 1 default).
- Verdict: CONTRADICTS the linter's warnings: Onshape accepts const and C-style-for (var i / i += 1) in function preconditions and predicates with no marker, and they execute correctly (the function precondition is enforced at runtime).

### 04 return undefined typed (3132)
- Header prediction: linter warning return-type-mismatch on [A][B][C]; expect no editor markers; record exact PROBE 04.* exception text.
- Observed (re-run 2026-12-06): Editor markers: none (no gutter marks/underlines in Feature Studio; nothing in notices before insertion). "ZZ chk04" offered: yes. Regeneration complete; four yellow WARNING runtime notices, each "Function with a return type returned undefined." at 12:38 (retMapUndef) [A], 13:37 (retMapBare) [B], 14:36 (retPtUndef) [C], 16:41 (retNumUndef) [D builtin] (called from probe 22:19, const chk04 39–43, feature.fs defineFeature 61:17).
  PROBE 04.mapUndef => THROWS / Execution error
  PROBE 04.mapBare => THROWS / Execution error
  PROBE 04.ptUndef => THROWS / Execution error
  PROBE 04.ptOk (control) => Pt : { "x" : 1 }
  PROBE 04.numUndef => THROWS / Execution error
  The thrown exception prints only "Execution error"; the message text is in the warning notice. Feature deleted afterwards.
- Verdict: CONFIRMS (no static markers; explicit `return undefined;` and bare `return;` fail at runtime with "Function with a return type returned undefined." for custom and builtin types — consistent with the linter's return-type-mismatch warning being a true positive).

### 05 std call overload mismatch (3132)
- Header prediction: linter error call-argument-type on [A][B][C]. Observe marker colour/text and PROBE 05.* exception text.
- Observed (re-run 2026-12-06): Editor markers: none (FeatureScript notices empty after commit, no gutter marks). "ZZ chk05" offered: yes. Regeneration complete; three yellow WARNING runtime notices:
  - 31:65 "No matching function for regenError(ErrorStringEnum (string), string)" [A]
  - 33:73 "Call connectedComponents(Context, Query (map), EntityType (string)) does not match connectedComponents(..., ..., AdjacencyType)" [B]
  - 34:56 "Call transpose(map) does not match transpose(Matrix)" [C]
  PROBE 05.regenError(enum,string) => THROWS / Execution error
  PROBE 05.regenError(enum,array) control => { "faultyParameters" : [ "edges" ] , "message" : ErrorStringEnum : "POINTS_COINCIDENT" }
  PROBE 05.connectedComponents(EntityType) => THROWS / Execution error
  PROBE 05.transpose(map) => THROWS / Execution error
  Feature deleted afterwards.
- Verdict: MIXED (no static editor markers, so the linter's `error` is stronger than Onshape's static check; but all three are real runtime failures — warning notice + THROWS — so call-argument-type is a true positive, severity warning at runtime rather than error).

### 06 version-gated undeclared parameter (3132)
- Header prediction: linter warning undeclared-definition-parameter on [A][B]; expect no editor markers; "ZZ chk06" regenerates; PROBE 06.* shows undefined.
- Observed (re-run 2026-12-06): Editor markers: none (notices empty after commit; no gutter marks on [A] line 32 / [B] line 34). "ZZ chk06" offered: yes; regenerated OK ("Result: Regeneration complete"), no runtime notice.
  PROBE 06.undeclared read => undefined
  (old-version branch not taken, so no "PROBE 06.old path"). Feature cancelled afterwards.
- Verdict: CONFIRMS (undeclared definition field reads in body are silently accepted -> linter undeclared-definition-parameter is noise).

### 07 unexported unannotated feature and dead code (3132)
- Header prediction: linter warning feature-not-exported [A], unreachable-code [B][C]. Observe markers and whether "ZZ chk07" works when calling the private helper.
- Observed (re-run 2026-12-06): Editor markers: none (notices empty after commit; no marker on [A] line 9 private `helperFeature`, nor on [B] line 23 / [C] line 38 dead code). "ZZ chk07" offered: yes; regenerated OK, no runtime notice.
  PROBE 07.helper ran
  PROBE 07.deadAfterIfElse => 1
  PROBE 07.deadAfterThrow => [ -1 ]
  (Part Studio 1 was back to 4 default features afterwards.)
- Verdict: CONTRADICTS (Onshape reports nothing for the private un-annotated defineFeature helper or for unreachable code after throw / exhaustive if-else; helper is callable) -> feature-not-exported (for no-annotation features) and unreachable-code are linter-only conventions.

### 08 std symbols and undocumented arity (3132)
- Header prediction (doc-index / --no-std): linter error unknown-identifier on [A1]–[A4]; nothing on [B]. Expect no Onshape markers on [A1]–[A4]; [B] may be a static arity marker or only a runtime PROBE 08.arity failure.
- Observed (re-run 2026-12-06): Editor markers: ONE yellow WARNING at 37:47 "Function getCurrentVersion with 2 argument(s) not found" ([B], static, reported under "Feature Studio 1"). NO markers on [A1]–[A4] (ErrorStringEnum, FeatureScriptVersionNumber, TOLERANCE, makeQuery all resolve). "ZZ chk08" offered: yes; regenerated; runtime yellow WARNING 37:40 "Function getCurrentVersion with 2 argument(s) not found" (probe 15:19, const chk08 37:9, feature.fs defineFeature 61:17).
  PROBE 08.ErrorStringEnum => POINTS_COINCIDENT
  PROBE 08.FeatureScriptVersionNumber => V1998_HELIX_UI_UPGRADE
  PROBE 08.TOLERANCE => 1e-8
  PROBE 08.makeQuery => Query : { "entityType" : EntityType : "BODY" , "historyType" : "CREATION" , "operationId" : Id : [ "FnK7K9HMdpfw2pS_0" ] , "queryType" : "CREATED_BY" }
  PROBE 08.getCurrentVersion ok => V3132_COSMETIC_ENUM_DEFAULT_ALWAYS_VISIBLE
  PROBE 08.arity => THROWS / Execution error
  Feature deleted afterwards.
- Verdict: CONFIRMS for [A] (clean in Onshape, so doc-only unknown-identifier errors are false positives that must be downgraded/extended). CONTRADICTS the "nothing on [B]" part: Onshape statically flags the wrong arity of getCurrentVersion (warning 37:47) and it throws at runtime, so std-source signatures would catch a real error.

### 09 legacy min/max bound spec (3132)
- Header prediction: linter error bound-spec-shape (keys "min"/"max", "entries after the first") + warning typecheck-failed on [A] and [B]. Observe editor markers and PROBE 09.* (does the `as` cast throw? does isInteger accept?).
- Observed (re-run 2026-12-06, header 3132; committed OK): three yellow WARNINGs, no red errors:
  - 26:36 "definition.count: min and max no longer allowed (see valueBounds.fs documentation)" [A]
  - 30:14 "Nonconforming feature function 'chk09': precondition analysis failed"
  - 34:9 "definition.count: Expected a range"
  (no marker on [B] AngleBoundSpec line 27). "ZZ chk09" NOT offered in Part Studio 1 (Alt+C search -> no match), so no PROBE 09.* output (runtime cast/isInteger behaviour not observable).
- Verdict: MIXED. Onshape flags the legacy min/max bound spec statically at 3132 (message "min and max no longer allowed"), but as warnings, not errors; it adds a precondition-analysis failure that hides the feature; nothing on [B] and no "entries after the first" marker. Companion 09b (header 347) accepted it silently, so a version-aware downgrade is supported.

## 09b (header 347)
- Markers: none. Feature "ZZ chk09b" offered; regenerated OK. println: `PROBE 09b.ran count=4`.
- Verdict: CONFIRMS that old header accepts legacy min/max bound spec silently.

## 10 enum trailing comma (3132)
- Markers: none (no red/yellow, notices table empty).
- Feature "ZZ chk10" offered, OK. Output:
  - `PROBE 10.Plain10.TWO => TWO`
  - `PROBE 10.Annotated10.SECOND => SECOND`
  - `PROBE 10.Control10.TWO => TWO`
- Verdict: CONTRADICTS linter (enum-trailing-comma error): Onshape accepts trailing commas.

## 11 removed std API (3132)
Notices (yellow warnings unless noted), Feature Studio 1:
- 24:14 "Nonconforming feature function 'chk11': precondition analysis failed"
- 28:32 "definition.endBound: Enum used as parameter type must be exported"
- 29:36 "Invalid enum access: BoundingType.SYMMETRIC"
- 36:53 "Invalid enum access: BoundingType.SYMMETRIC"
- 37:54 "Variable SecondDirectionBoundingType not found."
- 38:60 "Function setProperty with 4 argument(s) not found"
- 39:69 "Function clusterVertexQueries with 3 argument(s) not found"
- RED 40:41 "Cannot use flip as map key because there is a variable or constant with that name.  Use (flip) or 'flip' to disambiguate." — a test-file artifact in the default-map `{ endBound : ..., flip : false }`, not an intended probe.
- Feature "ZZ chk11" NOT offered in Part Studio search ("No items match your search") because of the red error. No PROBE output.
- Verdict: CONFIRMS that all four removed APIs are flagged at 3132 (as warnings; linter predicted unknown-enum-member/unknown-identifier/call-arity errors). MIXED on severity; enum-member [A], unknown id [B], arity [C][D] all flagged. Extra red error (flip) not predicted.

## 11b (header 1420)
- Markers (yellow): 26:61 "Function setProperty with 4 argument(s) not found"; 27:70 "Function clusterVertexQueries with 3 argument(s) not found". Nothing on BoundingType.SYMMETRIC or SecondDirectionBoundingType.
- Feature "ZZ chk11b" offered, status OK (not red). Runtime: warnings (info+warning pairs) repeating the two "not found" messages.
- PROBE lines:
  - `PROBE 11b.setProperty 4 args => THROWS` (+ "Execution error")
  - `PROBE 11b.clusterVertexQueries 3 args => THROWS` (+ "Execution error")
  - `PROBE 11b.SecondDirectionBoundingType => BLIND`
  - `PROBE 11b.BoundingType.SYMMETRIC => SYMMETRIC`
- Verdict: MIXED. Old header makes the enum/type names valid (version-aware downgrade justified for those), but the two arity errors remain even at 1420 and throw at runtime.

## 12 precondition condition forms (3132)
- Markers: none; notices empty.
- Feature "ZZ chk12" offered, OK, no runtime notices. Dialog: Mode dropdown (A default), Precision 0.001, checkboxes "Only A" and "Via predicate" shown for Mode A; switching to B hides those and shows only "Computed key". So the enum condition, predicate-call condition and computed-key condition all work; pipe-form isReal works (Precision field shown).
- Verdict: CONTRADICTS the linter's info markers (all forms valid in Onshape).

## 13 @-builtins (3132)
- Markers: none.
- Feature "ZZ chk13" offered, OK.
  - `PROBE 13.@size => 3`
  - `PROBE 13.@resize => [ 1 , 0 , 0 ]`
  - `PROBE 13.@floor => 2`
- Verdict: CONTRADICTS linter warning builtin-identifier (works, no marker).

## 14 skConstraint extra fields (3132)
- Markers: none.
- Feature "ZZ chk14" offered but status RED/failed at runtime: yellow-triangle notice "Precondition of newSketchOnPlane failed (value.sketchPlane is Plane)" at sketch.fs 258:5 ← Feature Studio 1 15:22 (const chk14). The sketch plane query `qCreatedBy(makeId("Top"), EntityType.FACE)` is a Query, not a Plane, so execution never reached the skConstraint lines. No "PROBE 14.sketch solved".
- Verdict: MIXED/inconclusive for runtime (test-file bug at line 15); CONFIRMS statically that no unknown-definition-field marker appears (linter warning contradicted).

## 15 lowercase type / plane(plane(cs)) (3132)
- Marker (yellow): 33:57 "Expected type declaration vector." (with trace to onshape/std/vector.fs 32:17). None on plane(plane(cs)) line 24.
- Feature "ZZ chk15" offered, not red; runtime warning "Call plane(Plane (map)) does not match plane(CoordSystem)" (24:12 localPlane ← 34:58 chk15 ← probe 12:19).
- PROBE lines:
  - `PROBE 15.var is vector => Vector : [ ValueWithUnits : { "unit" : UnitSpec : { "meter" : 1 } , "value" : 0 } , ValueWithUnits : { "unit" : UnitSpec : { "meter" : 1 } , "value" : 0.025400000000000002 } ]`
  - `PROBE 15.plane(plane(cs)) => THROWS` then `Execution error`
  - `PROBE 15.plane(cs) control => Plane : { "normal" : Vector : [ 0 , 0 , 1 ] , "origin" : Vector : [ ValueWithUnits ... 0 m, 0 m, 0 m ] , "x" : Vector : [ 1 , 0 , 0 ] }`
- Verdict: MIXED. [A] is only a yellow warning (not error) and runs; [B] is not a static error but throws at runtime.

## End state
Part Studio 1: only default features (ZZ chk15 1 deleted). Feature Studio 1 holds check 15, committed. Monitor Part Studio 1 left on.
