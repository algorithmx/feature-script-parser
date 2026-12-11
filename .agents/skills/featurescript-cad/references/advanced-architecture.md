# Advanced feature architecture

## Contents

- Layer complex features
- Reuse subfeatures and preserve status
- Standardize body post-processing
- Process entities independently
- Make patterns correct
- Build interactive behavior safely
- Preserve compatibility
- Attach semantic metadata
- Use derived contexts deliberately

## Layer complex features

Separate the implementation into five conceptual layers, even when they remain in one Feature Studio:

1. **Dialog schema:** preconditions, enums, arrays, lookup tables, defaults, and conditional visibility.
2. **Pure derivation:** dimensions, coordinate systems, transforms, table lookup, and geometric calculations without `Context` mutation.
3. **Reference resolution:** runtime query validation and `ev*` evaluations.
4. **Geometry construction:** operations and subfeatures with hierarchical IDs.
5. **Post-processing:** pattern transformation, booleans, cleanup, attributes, manipulators, and status reporting.

Pass a child `Id` into each modeling helper. Return computed maps or geometry values from pure helpers rather than hiding unrelated operations inside them. Keep operation-definition maps explicit near the call when that improves auditability.

Do not create a helper for every line. Extract a helper when it clarifies design intent, prevents meaningful duplication, isolates a fragile operation, or enables reconstruction for error geometry.

## Reuse subfeatures and preserve status

Delegate to a high-level Standard Library feature when its direction handling, pattern logic, merge scope, or UI-independent orchestration matches the requirement. Use `callSubfeatureAndProcessStatus` instead of a bare call when its info, warning, error entities, or return value should appear on the custom parent feature:

```featurescript
callSubfeatureAndProcessStatus(id, booleanBodies, context, id + "boolean", {
        "tools" : qCreatedBy(id + "tool", EntityType.BODY),
        "targets" : definition.targets,
        "operationType" : BooleanOperationType.SUBTRACTION
});
```

Preserve the function's return value when the subfeature returns data. Remap parameter names with the options overload when a subfeature error should highlight the parent feature's dialog field. Do not wrap the call in a broad catch merely to continue after failed geometry.

Use a direct `op*` call when the extra feature orchestration is unnecessary. Use a plain helper function for internal logic that does not need its own dialog or feature status lifecycle.

## Standardize body post-processing

Use `booleanStepTypePredicate(definition)` and `booleanStepScopePredicate(definition)` to reproduce standard New/Add/Remove/Intersect UI for a body-creating feature. Use `processNewBodyIfNeeded` after creating the result bodies to obtain standard scope and error handling instead of reinventing it.

Provide a `reconstructOp` callback that rebuilds only the intended tool geometry under the supplied error ID. The callback is used to create temporary error geometry when boolean processing has nontrivial status:

```featurescript
const toolDefinition = {
        "entities" : qSketchRegion(id + "profile", true),
        "direction" : Z_DIRECTION,
        "endBound" : BoundingType.BLIND,
        "endDepth" : definition.depth
};
opExtrude(context, id + "tool", toolDefinition);

processNewBodyIfNeeded(context, id, definition, function(errorId is Id)
{
    opExtrude(context, errorId + "tool", toolDefinition);
});
```

Initialize `operationType` and any optional scope fields deliberately in the feature defaults. Note that `booleanStepScopePredicate` exposes its scope controls only when `defaultScope` is defined; inspect the current Standard Library feature's initialization or editing logic instead of assuming the predicate alone creates every control.

Do not call `processNewBodyIfNeeded` for direct editing operations that did not create new bodies. Use an explicit `opBoolean` or `booleanBodies` call when custom tool/target grouping is the design intent.

## Process entities independently

Use `forEachEntity` when each selected entity needs its own operation and downstream references should remain attached to the same generated result after selections change. Its callback supplies an entity-linked unstable ID rather than a simple array index:

```featurescript
forEachEntity(context, id + "detail", definition.edges, function(edge is Query, entityId is Id)
{
    opFillet(context, entityId + "fillet", {
            "entities" : edge,
            "radius" : definition.radius
    });
});
```

Rename the callback's `id` argument to `entityId` or `innerId` when the outer feature `id` is also needed. Use a `box` only to accumulate results from callbacks, because captured outer variables cannot be modified directly.

Choose between three failure policies explicitly:

- **Atomic:** let the first failure propagate and roll back the whole feature.
- **Best effort:** catch each expected operation failure, continue, and warn with the failed entities highlighted.
- **Required minimum:** continue until a required success count is met, then throw `regenError` if it cannot be met.

Do not use best-effort behavior when silently skipping geometry would violate a safety, fit, or manufacturing requirement.

## Make patterns correct

Include every geometric dependency in the `references` query passed to `getRemainderPatternTransform`. Use `qUnion` when placement, direction, profile, path, and target references are separate. Compute the remainder before operations and apply it at the operation-appropriate point.

Do not assume result transformation is always correct. Onshape's own `feature.fs` distinguishes cases: a sweep may transform its result before a boolean, while an extrude with up-to-next behavior may need to transform the profile before `opExtrude`. Follow the closest Standard Library feature for equivalent bound behavior.

Distinguish three pattern implementations:

- **Delegate:** call `linearPattern`, `circularPattern`, or `mirror` when their interface fits.
- **Body/face copies:** construct matching `transforms` and distinct `instanceNames`, then use `applyPattern` or `opPattern` with the required remainder and seed behavior.
- **Feature reapplication:** provide the appropriate `FeatureList`, instance data, and remainder handling; follow `applyPattern` and the high-level pattern feature rather than manually invoking a feature in a loop.

Use `opPattern` for direct copies when no high-level pattern UI or boolean orchestration is needed. It preserves originals and accepts non-rigid transforms; use `opTransform` instead when moving existing bodies without copying.

Test nested patterns and cases where only some references are patterned. An identity remainder outside a pattern does not prove correctness inside one.

## Build interactive behavior safely

Treat manipulators and editing logic as alternate ways to update the definition, not as alternate modeling engines:

- Add manipulators during regeneration with `addManipulators` and stable manipulator keys.
- Construct them with typed helpers such as `linearManipulator`, `angularManipulator`, or `triadManipulator`.
- Update only the intended definition fields in the manipulator-change callback and return the definition.
- Use `primaryParameterId` to connect a manipulator with its dialog parameter where appropriate.
- Use editing logic for defaults and dependent-field synchronization, not to overwrite deliberate user edits.
- Expect callback `Context` changes to roll back. Perform persistent geometry changes only in the main feature body.

Test dialog edits, drags in both directions, zero crossings, minimum/maximum offsets, and regeneration after the callback. Keep the same geometric result regardless of whether a parameter changed through the dialog or manipulator.

## Preserve compatibility

Treat published feature definitions as persisted data:

- Keep the exported feature constant and existing parameter keys stable.
- Add new optional behavior with defaults that reproduce the old geometry.
- Hide obsolete enum values with `annotation { "Hidden" : true }` instead of removing them when old definitions may reference them.
- Keep manipulator keys and editing-logic callback names stable.
- Preserve operation IDs used by downstream historical queries. Introduce new child IDs for new stages rather than renumbering existing stages.
- Use `isAtVersionOrLater` only for a deliberate, tested version-specific behavior branch.
- Version imported Feature Studios deliberately and use namespaces to avoid symbol collisions in larger projects.

Run old saved definitions after every interface change. A new feature that works in a clean Part Studio can still break every existing instance.

## Attach semantic metadata

Use named attributes when downstream features should find or consume semantic entities rather than repeat geometric selection heuristics:

```featurescript
setAttribute(context, {
        "entities" : qCreatedBy(id + "boss", EntityType.BODY),
        "name" : "myCompany.mountingBoss",
        "attribute" : { "diameter" : definition.diameter, "role" : "primary" }
});
```

Retrieve a single value with `getAttribute`, multiple values with `getAttributes`, or select marked entities with `qHasAttribute`, `qHasAttributeWithValue`, and `qHasAttributeWithValueMatching`.

Namespace attribute names. Expect attributes to propagate through splits and patterns; merged entities may retain attributes from multiple inputs, with primary-entity precedence for name collisions. Use variables for data not associated with topological entities.

## Use derived contexts deliberately

Use imports and Part Studio build functions for derived geometry rather than duplicating modeling logic. `opMergeContexts` brings another context into the current one, renders the source context unusable, and can remap tracked queries through `trackThroughMerge`.

Do not create extra contexts for ordinary feature composition or speculative parallelism. Use them for a clear derived-modeling contract, then test query tracking, units, version compatibility, and body identity through the merge.
