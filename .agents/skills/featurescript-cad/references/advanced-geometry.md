# Advanced geometry and operation selection

## Contents

- Choose the operation level
- Loft
- Sweep and path-based modeling
- Revolve, shell, blends, and direct editing
- Curves and surfaces
- Transforms and coordinate systems
- Patterns and copied geometry
- Evaluation-driven validation
- Specialized domains

## Choose the operation level

| Modeling intent | Start with | Escalate when necessary |
|---|---|---|
| Box, cylinder, simple solid | `fCuboid`, `fCylinder` | Custom sketch and `opExtrude` for nonprimitive profiles |
| Blind or bounded extrusion | `opExtrude` | `extrude` for draft, offsets, merge scope, manipulators, or complex bounds |
| Revolved profile | `opRevolve` | `revolve` for standard post-processing and interface behavior |
| Connected-path sweep | `opSweep` | `sweep` for twist, scaling, profile normalization, thin walls, or merge scope |
| Ordered profiles | `opLoft` | `loft` for array UI, guides, continuity, alignment, or merge scope |
| New-body New/Add/Remove/Intersect | `processNewBodyIfNeeded` | Explicit boolean helper for custom grouping or error policy |
| Linear/circular copies | `linearPattern`, `circularPattern` | `applyPattern` or `opPattern` for custom transforms and instance semantics |
| Fillets/chamfers | `opFillet`, `opChamfer` | Corresponding high-level feature for complex selection, sheet metal, or status behavior |
| Surface modeling | `opLoft`, `opSweep`, `opBoundarySurface`, `opFillSurface` | High-level surface feature for continuity, trimming, and joining |
| Direct face editing | `opOffsetFace`, `opMoveFace`, `opReplaceFace`, `opDeleteFace` | High-level direct-editing feature for defillet/reapply and healing orchestration |
| Sheet metal | Relevant high-level sheet-metal feature | Specialized helpers only after tracing active-model and formed/flat behavior |

Read the low-level operation contract even when delegating. A high-level feature may normalize, rename, add, or remove fields before calling it.

## Loft

Use an ordered `profileSubqueries` array. For a solid loft, use sheet bodies, faces, or vertices; for a surface loft, use the documented wire/sheet/face/edge/vertex combinations:

```featurescript
opLoft(context, id + "loft", {
        "profileSubqueries" : [definition.startProfile, definition.endProfile],
        "bodyType" : ToolBodyType.SOLID
});
```

Add guides only when they enforce intended shape control. Each guide should intersect every profile once. Use `derivativeInfo` with zero-based `profileIndex` for start/end tangent or curvature constraints, and supply adjacent faces when matching existing continuity.

Use `connections` when automatic profile alignment can twist or mismatch sections. Keep `connectionEdges` synchronized with `connectionEdgeParameters`, and keep `connectionsArcLengthParameterization` consistent with related evaluations.

Use the high-level `loft` feature when the task includes ordered array UI, end-condition enums, guide continuity, section spines, profile trimming, or boolean merge behavior. Inspect `loft.fs` for the mapping from those UI fields to `opLoft`.

Test profile order, reversed orientation, vertex-to-face transitions, guide intersections, twist, self-intersection, and continuity at both ends.

## Sweep and path-based modeling

Use `opSweep` directly for a simple sweep with a connected path:

```featurescript
opSweep(context, id + "sweep", {
        "profiles" : definition.profile,
        "path" : definition.path
});
```

Ensure path edges form one connected intended path even though their query order may be arbitrary. Control profile orientation deliberately: `keepProfileOrientation` preserves the original orientation, while the default rotates the profile to remain normal to the path. Use `profileControl` and its associated lock queries for the richer documented modes rather than combining conflicting orientation fields.

Use the high-level `sweep` feature for twist by turns/angle/pitch, scaling, lock faces/direction, thin walls, trimming, construction filtering, path normalization, and post-creation booleans. Inspect `sweep.fs`; its own documentation recommends direct `opSweep` for simple cases.

Use `path.fs` when path frames, tangent continuity, or path-parameter calculations are required. Distinguish path parameterization from geometric arc length and keep the chosen convention consistent across evaluations and operations.

## Revolve, shell, blends, and direct editing

For `opRevolve`, verify axis origin/direction, profile position, forward/back angles, and full-revolve semantics in the current source. Do not assume a zero angle means a full revolution.

For `opShell`, provide the faces to shell or solid bodies to hollow and a signed thickness. Positive thickness shells outward and negative thickness shells inward. Test offset direction and small internal radii.

For fillets and chamfers, distinguish edge selection, face-based selection, propagation, cross-section, and blend bounds. Use `BLEND_BOUNDS` only as a dialog constraint; it does not prove that a radius is feasible for the current topology.

For direct editing, check whether the operation offsets, translates, rotates, replaces, or deletes faces and whether adjacent geometry must be healed. Use high-level move/replace/delete-face orchestration for defillet/reapply and topology repair rather than chaining low-level edits speculatively.

## Curves and surfaces

Keep geometry values separate from context entities:

- Construct `Line`, `Circle`, `Plane`, `CoordSystem`, `BSplineCurve`, and related values mathematically.
- Query or evaluate edges, wires, faces, and sheet bodies in the `Context`.
- Convert with documented operations such as `opCreateBSplineCurve`, `opCreateBSplineSurface`, `opExtractWires`, or `opExtractSurface` only when the contract requires it.

Use `opBoundarySurface` for ordered boundary profiles and `opFillSurface` for bounded fill problems; inspect continuity and side-guide requirements in source. Do not replace every difficult surface with a loft: choose the operation whose boundary and continuity contract matches the design.

Use `showIsocurves` and `debug` temporarily to inspect surface parameterization and shape. Validate surface quality visually and with the appropriate curve/surface evaluations; successful regeneration alone does not prove acceptable continuity.

## Transforms and coordinate systems

Construct transforms from matrices and length translations, or from a translation vector directly:

```featurescript
const offset = vector(25, 0, 0) * millimeter;
const move = transform(offset);
const movedPoint = move * definition.startPoint;
```

Use `rotationAround(line(origin, direction), angle)` for rotations and `inverse(transform)` for the reverse mapping. Remember that `Transform.linear` acts on directions while `Transform.translation` is a length displacement; preserve units accordingly.

Use `planeToWorld3D` and `worldToPlane3D` for plane transforms, `planeToWorld` and `worldToPlane` for points, and `toWorld` for `CoordSystem` values. Make multiplication order explicit and test a known point, direction, and origin before applying a transform to production geometry.

Use `opTransform` to move existing bodies and `opPattern` to create transformed copies. Avoid implementing rotations as independent trigonometric point formulas when a transform expresses the operation more clearly.

## Patterns and copied geometry

For direct body/face copies, provide one distinct nonempty instance name per transform:

```featurescript
const copies = [
        transform(vector(20, 0, 0) * millimeter),
        transform(vector(40, 0, 0) * millimeter)
];
opPattern(context, id + "copies", {
        "entities" : definition.parts,
        "transforms" : copies,
        "instanceNames" : ["x1", "x2"]
});
```

Keep instance names within the documented letters/digits/`+`/`-`/`/`/`_` set. Use deterministic names tied to design intent rather than array position when downstream references depend on them.

Use `applyPattern` when part, face, or feature semantics, seed bodies, booleans, and remainder transforms must cooperate. Use high-level `linearPattern` or `circularPattern` when direction extraction, counts, centering, skipped instances, and merge scope are already the desired behavior.

## Evaluation-driven validation

Use evaluations to enforce geometric contracts before expensive operations:

- `evDistance` for minimum separation and closest-side information
- `evCollision` for tool/target clash records
- `evBox3d` for coarse extents and placement
- `evLength`, `evArea`, and `evVolume` for dimensional and result checks
- `evFaceTangentPlane`, `evEdgeTangentLine`, and `evAxis` for local frames and directions

A collision result can inform diagnostics, but do not use it as a universal prediction of boolean success or manufacturing interference. Inspect clash types and owner queries in the current documentation.

Validate both preconditions and outcomes where a silent no-op would be unacceptable. For example, compare expected body counts, require nonzero result volume, or check that a cutting tool intersects its intended target before the operation.

## Specialized domains

Respect mesh and mixed-modeling boundaries. Check `AllowMeshGeometry` and related query filters in the UI, and use Standard Library helpers such as `verifyNoMesh` when an operation cannot consume mesh geometry. Do not assume every solid kernel operation supports every mesh-containing body.

Treat sheet metal as a specialized domain. Follow `sheetMetalStart.fs` and the relevant feature for active-model attributes, bend data, formed/flat synchronization, registrations, and sheet-metal-specific booleans. Do not synthesize those invariants from generic solid operations.

For derived Part Studios and assemblies, keep `Context`, import versions, and query tracking explicit. Use `opMergeContexts` only with a deliberate derived-geometry contract and remap required queries through `trackThroughMerge`.

## Source map

Use the [Standard Library source workflow](stdlib-source-guide.md) and inspect `geomOperations.fs`, the matching high-level feature, and `boolean.fs`/`patternUtils.fs` as needed. Verify final definitions in the target Feature Studio and inspect actual regenerated geometry.
