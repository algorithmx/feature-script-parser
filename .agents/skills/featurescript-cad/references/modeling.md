# FeatureScript modeling, queries, and operations

## Contents

- Regeneration model
- Hierarchical IDs
- Queries and evaluations
- Sketches and primitives
- Operations and booleans
- Temporary geometry
- Transforms and patterns
- Robustness and performance
- Source lookup

## Regeneration model

Treat a Part Studio as a build function and each feature-tree entry as a call in that function. Regeneration reruns the feature against the current upstream `Context`, not just against the inputs present when the dialog was accepted.

Use the right abstraction:

| Prefix or form | Purpose |
|---|---|
| `q*` | Describe topological selection without resolving it |
| `ev*` | Measure or derive values from entities in a `Context` |
| `op*` | Mutate a `Context` through one kernel operation |
| `f*` primitive | Create a simple solid with encapsulated sketch/operation logic |
| `defineFeature` | Wrap UI, defaults, status handling, and regeneration orchestration |

Keep `Vector`, `Plane`, `Line`, `CoordSystem`, and `Transform` geometry values distinct from vertices, faces, edges, and bodies stored in the `Context`.

## Hierarchical IDs

Create every operation or subfeature ID below the feature's supplied `id`:

```featurescript
const sketchId = id + "profile";
const extrudeId = id + "extrude";
opExtrude(context, extrudeId, definitionMap);
const createdBodies = qCreatedBy(extrudeId, EntityType.BODY);
```

Make each ID unique and make its parent describe a contiguous region of creation history. In a loop, introduce the iteration component before the operation names:

```featurescript
for (var i = 0; i < count; i += 1)
{
    const instanceId = id + i;
    opExtrude(context, instanceId + "extrude", extrudeDefinition);
    opChamfer(context, instanceId + "chamfer", chamferDefinition);
}
```

Avoid reusing a parent such as `id + "extrude"` for separated operations in successive iterations; that creates a non-contiguous history. An unnested unique ID such as `id + ("extrude" ~ i)` is also valid.

Use only letters, digits, `_`, `+`, `-`, and `/` in ID components. Use `unstableIdComponent` only when a component is inherently unstable, such as an index into an evaluated query with arbitrary ordering. Do not use unstable IDs to conceal otherwise deterministic design.

## Queries and evaluations

Pass `Query` values directly to operations and evaluations. Resolve them only when the code needs counts, per-entity control flow, sorting, or array-like processing:

```featurescript
const planarFaces = qGeometry(qEverything(EntityType.FACE), GeometryType.PLANE);
if (isQueryEmpty(context, planarFaces))
{
    throw regenError("No planar faces are available.");
}

const count = evaluateQueryCount(context, planarFaces);
const faces = evaluateQuery(context, planarFaces); // Array of transient single-entity queries
```

Prefer `isQueryEmpty` or `evaluateQueryCount` over evaluating an entire array merely to inspect emptiness or count.

Build selection from composable queries:

| Intent | Pattern |
|---|---|
| Created by an operation | `qCreatedBy(operationId, EntityType.BODY)` |
| All solid bodies | `qBodyType(qEverything(EntityType.BODY), BodyType.SOLID)` |
| Owned edges | `qOwnedByBody(bodyQuery, EntityType.EDGE)` |
| Adjacent faces | `qAdjacent(seed, AdjacencyType.EDGE, EntityType.FACE)` |
| Planar faces only | `qGeometry(faceQuery, GeometryType.PLANE)` |
| Union | `qUnion([queryA, queryB])` |
| Intersection | `qIntersection(queryA, queryB)` |
| Exclusion | `qSubtraction(queryA, queryB)` |
| Sketch regions | `qSketchRegion(sketchId)` |

Prefer historical `qCreatedBy` selection for geometry produced inside the feature. Add state-based geometric and adjacency filters when design intent requires them. Avoid selecting the global `qEverything` when a narrower owner or creation query expresses the intent.

Do not rely on resolved query order for geometric identity; it is deterministic but arbitrary. Use geometric criteria, `qClosestTo`, `qLargest`, `qSmallest`, or an explicit sort when a particular entity is required. Re-evaluate after topology-changing operations instead of assuming old indices remain meaningful.

Validate single-entity inputs explicitly. Many operations silently use the first resolved entity when a field requires one, and a previous single selection can resolve to multiple entities after an upstream edit:

```featurescript
if (evaluateQueryCount(context, definition.slotPath) != 1)
{
    throw regenError("Select exactly one slot path.", ["slotPath"]);
}
```

Use `evVertexPoint`, `evOwnerSketchPlane`, `evPlane`, `evAxis`, `evBox3d`, `evDistance`, and related evaluations only with the input fields documented by the target Standard Library version.

## Sketches and primitives

Create sketches with a fully controlled coordinate system, compute coordinates analytically, solve, and select the intended regions:

```featurescript
const sketchId = id + "profile";
const sketch = newSketchOnPlane(context, sketchId, {
        "sketchPlane" : plane(WORLD_ORIGIN, Z_DIRECTION)
});
skCircle(sketch, "circle", {
        "center" : vector(0, 0) * meter,
        "radius" : definition.radius
});
skSolve(sketch);
```

Use `worldToPlane(sketchPlane, worldPoint)` to position sketch geometry from a 3D reference. Do not assume that the plane's default axes match the desired global X and Y axes; supply an explicit `Plane` or `CoordSystem` when orientation matters.

Understand `qSketchRegion(sketchId, true)`: `true` filters out regions fully contained in other sketch regions. For an outer hexagon and concentric inner circle, this leaves the ring rather than also extruding the inner disk. Use `false` or the one-argument overload when all enclosed regions are wanted.

Use primitives when they capture the whole solid cleanly:

```featurescript
fCuboid(context, id + "block", {
        "corner1" : vector(0, 0, 0) * meter,
        "corner2" : vector(width, depth, height)
});

fCylinder(context, id + "pin", {
        "bottomCenter" : vector(0, 0, 0) * meter,
        "topCenter" : vector(0, 0, 1) * height,
        "radius" : definition.radius
});
```

Check every vector's dimensions: positions and center points need length units, while direction vectors are unitless.

## Operations and booleans

Pass operations a `Context`, unique child `Id`, and definition map. Verify required fields for the selected enum branch. For example, `opExtrude` requires `endDepth` only for a blind end and requires bound entities for applicable up-to bounds:

```featurescript
opExtrude(context, id + "extrude", {
        "entities" : qSketchRegion(id + "profile", true),
        "direction" : Z_DIRECTION,
        "endBound" : BoundingType.BLIND,
        "endDepth" : definition.thickness
});
```

Do not leave irrelevant blind depths or bound entities in a copied definition merely because an autocomplete snippet included them. Omit fields not required by the chosen bounds unless the target documentation marks them optional and useful.

Scope boolean targets and tools explicitly:

```featurescript
opBoolean(context, id + "subtract", {
        "tools" : qCreatedBy(id + "tool", EntityType.BODY),
        "targets" : definition.partToCut,
        "operationType" : BooleanOperationType.SUBTRACTION
});
```

Remember that tools are consumed by default. Set `"keepTools" : true` only when subsequent operations still need them. Use `UNION`, `SUBTRACTION`, `INTERSECTION`, or another documented operation that matches the design intent; do not emulate a boolean by deleting target bodies.

Prefer one batched operation over many kernel calls when the geometry and history semantics allow it. Use per-instance loops only when each instance needs different parameters, queries, error handling, or IDs.

## Temporary geometry

Track every body created by intermediate sketches, sheets, and tools. Delete only what remains after the final operation:

```featurescript
opDeleteBodies(context, id + "deleteSketch", {
        "entities" : qCreatedBy(id + "profile", EntityType.BODY)
});
```

Do not delete tools already consumed by a boolean. When thickening an intermediate sheet before a cut, follow the operation sequence carefully: thicken, delete the remaining sheet if it still exists, then subtract the thickened tool. Keep deletion queries tied to the precise creating ID so they cannot remove user geometry.

## Transforms and patterns

Decide explicitly whether the custom feature must support Onshape feature patterns. Patterning is not automatically correct for arbitrary custom features.

For simple result-transformable geometry whose placement depends on references, compute the remainder transform before any operations, create the geometry, and transform newly created results before merging them into the destination. For up-to-next bounds, paths, nested patterns, or other operation-specific behavior, follow [advanced-architecture.md](advanced-architecture.md) and the closest Standard Library feature instead of assuming result transformation is correct:

```featurescript
const remainingTransform = getRemainderPatternTransform(context, {
        "references" : definition.placementPoint
});
// Create geometry from evaluated placement references here.
transformResultIfNecessary(context, id, remainingTransform);
// Perform explicitly scoped booleans or later operations here.
```

When implementing an actual multi-instance pattern, populate the pattern type, transforms, instance names, and seed fields required by `applyPattern`, and pass the remainder transform. Follow a current Standard Library pattern implementation rather than inventing the definition map.

Use `unstableIdComponent` for IDs derived from arbitrary evaluated-query indices when pattern/query robustness requires wildcard matching. Keep deterministic instance names wherever possible.

## Robustness and performance

- Calculate analytic geometry before invoking kernel operations.
- Narrow queries early, but avoid repeated global evaluation inside loops.
- Use tolerant geometric comparisons rather than exact floating-point equality.
- Keep context mutation out of editing-logic and manipulator callbacks; those contexts roll back after the callback.
- Preserve enough subfeature structure to make errors and queries understandable, but do not create wrapper layers with no benefit.
- Profile representative Part Studios before optimizing. Compare total regeneration time and call counts rather than relying on intuition.
- Test multiple instances of the feature; duplicate or non-contiguous IDs often appear only on the second instance or second loop iteration.

## Source lookup

Verify operation fields and query behavior against:

- [Modeling guide](https://cad.onshape.com/FsDoc/modeling.html)
- [Standard Library documentation](https://cad.onshape.com/FsDoc/library.html), especially `context.fs`, `query.fs`, `evaluate.fs`, `geomOperations.fs`, `sketch.fs`, `primitives.fs`, `feature.fs`, and `patternUtils.fs`
- [Standard Library source](https://cad.onshape.com/documents/12312312345abcabcabcdeff)
- [MIT-licensed Standard Library mirror](https://github.com/javawizard/onshape-std-library-mirror) for convenient text search; confirm discrepancies against Onshape's current source
- [Official slot tutorial](https://cad.onshape.com/FsDoc/tutorials/create-a-slot-feature.html) for an operation-chain example
