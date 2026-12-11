# Standard Library source workflow

## Contents

- Source precedence
- Mirror setup and lookup
- API archaeology
- Module map
- Case studies
- Copying and version discipline

## Source precedence

Resolve uncertainty in this order:

1. Target Feature Studio version, static analysis, autocomplete, and hover documentation
2. Onshape's current [Standard Library documentation](https://cad.onshape.com/FsDoc/library.html) and [source document](https://cad.onshape.com/documents/12312312345abcabcabcdeff)
3. A current checkout of the [MIT-licensed Standard Library mirror](https://github.com/javawizard/onshape-std-library-mirror)
4. Bundled examples and other community code

Use the mirror to understand actual behavior, not merely names. Read the operation's documentation comment, its high-level feature caller, and any helper that transforms the definition map. Confirm discrepancies against the target Feature Studio before delivering code.

## Mirror setup and lookup

A Standard Library checkout is expected at `../FS2CAD/onshape-std-library-mirror`,
relative to this workspace; `stdlib_lookup.py` finds it automatically. To read a
different copy, pass `--std-root <dir>` or set `$FS_STD_DIR` / `$FS_STD_CORPUS`.

To clone or update a mirror yourself:

```bash
git clone --depth 1 https://github.com/javawizard/onshape-std-library-mirror.git
git -C onshape-std-library-mirror log -1 --format='%H %cs %s'
```

Find exported symbols by name or discover candidates by substring:

```bash
python3 scripts/stdlib_lookup.py opLoft opSweep qCreatedBy
python3 scripts/stdlib_lookup.py --module geomOperations.fs opPattern
python3 scripts/stdlib_lookup.py --search remainderpattern
```

Read the cited file directly when the lookup output is truncated or when control flow matters. Do not dump entire source files into the conversation; inspect only documentation, signatures, relevant helpers, and the specific operation sequence.

## API archaeology

For every unfamiliar advanced operation:

1. Look up the low-level operation in `geomOperations.fs` or the relevant module.
2. Extract required fields, branch-dependent `@requiredif` rules, optional fields, return values, and enum types.
3. Inspect the high-level feature with the corresponding name—for example, `loft.fs` for `opLoft`—to learn input normalization and error handling.
4. Trace definition-map transformations before the operation. Do not assume the UI field names match the low-level operation fields.
5. Identify post-processing: booleans, cleanup, status propagation, manipulators, attributes, and pattern transforms.
6. Check whether helpers or fields are marked `@internal`. Prefer public APIs; accept explicit compatibility risk if an internal API is unavoidable.
7. Implement the minimum branch required by the modeling contract, then verify against the target Feature Studio.

Treat `@eg` and `@autocomplete` in source comments as documentation, not as proof that every optional combination is valid for the current model.

## Module map

| Need | Inspect |
|---|---|
| Feature lifecycle and pattern context | `feature.fs`, `context.fs` |
| Query construction and evaluation | `query.fs`, `evaluate.fs`, `topologyUtils.fs` |
| Kernel operations | `geomOperations.fs` |
| Errors and subfeature status | `error.fs`, `feature.fs` |
| Sketch construction | `sketch.fs`, `surfaceGeometry.fs` |
| Simple solids | `primitives.fs` |
| Extrusion and draft orchestration | `extrude.fs`, `draft.fs` |
| Boolean scope and new-body processing | `boolean.fs`, `tool.fs`, `booleanHeuristics.fs` |
| Revolve, loft, and sweep | `revolve.fs`, `loft.fs`, `sweep.fs`, `path.fs` |
| Blends and local detail | `fillet.fs`, `chamfer.fs`, `faceBlend.fs`, `shell.fs`, `thicken.fs` |
| Direct editing | `moveFace.fs`, `replaceFace.fs`, `deleteFace.fs`, `offsetSurface.fs` |
| Patterns and mirrors | `pattern.fs`, `patternUtils.fs`, `linearPattern.fs`, `circularPattern.fs`, `mirror.fs` |
| Curves and surfaces | `curveGeometry.fs`, `surfaceGeometry.fs`, `bsurf.fs`, `fillSurface.fs`, `bridgingCurve.fs` |
| Transforms and coordinates | `transform.fs`, `matrix.fs`, `coordSystem.fs`, `surfaceGeometry.fs` |
| Entity metadata | `attributes.fs`, `properties.fs` |
| Dialog manipulators | `manipulator.fs`, `uispec.html` in the official guide |
| Imports and derived geometry | `derive.fs`, `importDerived.fs`, `instantiator.fs`, `tabReferences.fs` |
| Sheet metal | `sheetMetalStart.fs`, `sheetMetalTab.fs`, `sheetMetalFlange.fs`, `sheetMetalLoft.fs`, `sheetMetalPattern.fs` |

Use `common.fs` when it exposes everything required. Use `geometry.fs` or deliberate module imports for high-level features such as `linearPattern`, `loft`, and `sweep`. Remember that importing a module makes symbols available to the current module; exported UI types and cross-module interfaces may require `export import`, as documented by the relevant Standard Library predicate.

## Case studies

### `feature.fs`

Study `defineFeature` for lifecycle and rollback, `callSubfeatureAndProcessStatus` for diagnostics, `forEachEntity` for stable per-entity IDs, and `getRemainderPatternTransform` for feature-pattern behavior.

### `extrude.fs`

Study the separation of UI inputs from the low-level `opExtrude` map: direction adjustment, start offsets, draft, remainder transforms, manipulators, and `processNewBodyIfNeeded`. Do not copy the whole feature for a simple blind extrusion.

### `boolean.fs`

Study `booleanStepTypePredicate`, `booleanStepScopePredicate`, `processNewBodyIfNeeded`, tool/target construction, error geometry, and status propagation. Use these when a body-creating feature needs standard New/Add/Remove/Intersect behavior.

### `loft.fs` and `sweep.fs`

Study ordered array parameters, profile normalization, guide/path handling, continuity options, mesh checks, version guards, and post-creation booleans. Prefer `opSweep` for a simple sweep, as its own source recommends; use the high-level feature when its orchestration is needed.

### `linearPattern.fs`

Study direction evaluation, transform generation, matching `instanceNames`, skipped instances, seed handling, `applyPattern`, and merge-scope behavior. Delegate to `linearPattern` rather than reproducing this logic when its interface fits.

### `fillet.fs` and `chamfer.fs`

Study blend-specific selection, error translation, sheet-metal interactions, and version-dependent behavior. Do not infer these details from `opFillet` alone when building a production blend feature.

### `sheetMetal*.fs`

Treat sheet metal as a separate modeling domain with active-model attributes, formed/flat representations, and specialized registrations. Follow the relevant Standard Library feature rather than applying generic solid-only assumptions.

## Copying and version discipline

Never paste the mirror's `✨` version placeholder into user code. Keep substantial copied MIT-licensed source with its license notice; prefer adapting the minimum pattern instead of copying entire features.

Record the mirror commit used for research when exact behavior matters, but do not present that commit as the target Onshape version. Verify the final code in the target Feature Studio. Use `isAtVersionOrLater` only for an intentional compatibility branch with a known `FeatureScriptVersionNumber` value and tests for both behavior paths; do not copy version guards without understanding them.
