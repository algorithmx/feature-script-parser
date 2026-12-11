# Advanced FeatureScript examples

## Contents

- Pattern-Aware Boss
- Delegated Linear Pattern
- Independent Fillets with Partial Failure
- Manipulator-Driven Extrude

Use each example separately below the target Feature Studio's generated imports. Preserve its version header. The linear-pattern example requires the high-level `linearPattern` feature, available through `geometry.fs` or a deliberate module import. These are source-checked patterns and still require live Onshape verification.

## Pattern-Aware Boss

Use for reference-driven placement that also behaves correctly when the custom feature is included in a feature pattern. The feature creates a new solid boss at one sketch vertex, with optional direction reversal. It does not merge the boss into another body.

```featurescript
annotation { "Feature Type Name" : "Pattern-Aware Boss" }
export const patternAwareBoss = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Placement point", "Filter" : EntityType.VERTEX && SketchObject.YES, "MaxNumberOfPicks" : 1 }
        definition.placementPoint is Query;

        annotation { "Name" : "Diameter" }
        isLength(definition.diameter, LENGTH_BOUNDS);

        annotation { "Name" : "Height" }
        isLength(definition.height, LENGTH_BOUNDS);

        annotation { "Name" : "Opposite direction", "UIHint" : UIHint.OPPOSITE_DIRECTION }
        definition.oppositeDirection is boolean;
    }
    {
        if (evaluateQueryCount(context, definition.placementPoint) != 1)
        {
            throw regenError("Select exactly one sketch vertex.", ["placementPoint"]);
        }

        const ownerPlane = try silent(evOwnerSketchPlane(context, { "entity" : definition.placementPoint }));
        if (ownerPlane == undefined)
        {
            throw regenError("The placement vertex must belong to a sketch.", ["placementPoint"]);
        }

        const remainingTransform = getRemainderPatternTransform(context, {
                "references" : definition.placementPoint
        });
        const origin = evVertexPoint(context, { "vertex" : definition.placementPoint });
        const direction = definition.oppositeDirection ? -ownerPlane.normal : ownerPlane.normal;
        const bossPlane = plane(origin, direction);
        const sketchId = id + "profile";

        const sketch = newSketchOnPlane(context, sketchId, { "sketchPlane" : bossPlane });
        skCircle(sketch, "circle", {
                "center" : vector(0, 0) * meter,
                "radius" : definition.diameter / 2
        });
        skSolve(sketch);

        opExtrude(context, id + "boss", {
                "entities" : qSketchRegion(sketchId),
                "direction" : direction,
                "endBound" : BoundingType.BLIND,
                "endDepth" : definition.height
        });

        opDeleteBodies(context, id + "deleteProfile", {
                "entities" : qCreatedBy(sketchId, EntityType.BODY)
        });

        // Apply only the pattern transform not already present in the placement reference.
        transformResultIfNecessary(context, id, remainingTransform);
    }, { "oppositeDirection" : false });
```

Test the feature outside a pattern, inside one pattern, inside nested patterns, and with the placement vertex included in versus excluded from the patterned feature set. Extend it with `processNewBodyIfNeeded` if New/Add/Remove/Intersect behavior is required.

## Delegated Linear Pattern

Use when the Standard Library's linear-pattern orchestration is the desired behavior. This wrapper exposes a smaller interface, delegates direction handling and transform generation, and propagates subfeature status to the parent.

```featurescript
annotation { "Feature Type Name" : "Delegated Linear Pattern" }
export const delegatedLinearPattern = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Parts to pattern", "Filter" : EntityType.BODY && BodyType.SOLID && SketchObject.NO }
        definition.parts is Query;

        annotation { "Name" : "Direction", "Filter" : QueryFilterCompound.ALLOWS_DIRECTION, "MaxNumberOfPicks" : 1 }
        definition.direction is Query;

        annotation { "Name" : "Spacing" }
        isLength(definition.spacing, NONNEGATIVE_ZERO_INCLUSIVE_LENGTH_BOUNDS);

        annotation { "Name" : "Instance count" }
        isInteger(definition.instanceCount, { (unitless) : [1, 2, 2500] } as IntegerBoundSpec);

        annotation { "Name" : "Opposite direction", "UIHint" : UIHint.OPPOSITE_DIRECTION }
        definition.oppositeDirection is boolean;
    }
    {
        if (isQueryEmpty(context, definition.parts))
        {
            throw regenError("Select at least one part to pattern.", ["parts"]);
        }

        callSubfeatureAndProcessStatus(id, linearPattern, context, id + "linearPattern", {
                "patternType" : PatternType.PART,
                "entities" : definition.parts,
                "directionOne" : definition.direction,
                "distance" : definition.spacing,
                "instanceCount" : definition.instanceCount,
                "oppositeDirection" : definition.oppositeDirection,
                "operationType" : NewBodyOperationType.NEW
        });
    }, { "oppositeDirection" : false });
```

Do not reproduce `linearPattern.fs` merely to change the dialog. Move to `applyPattern` only when custom transform generation, feature reapplication, or instance semantics cannot be expressed through the high-level feature.

## Independent Fillets with Partial Failure

Use only when partial success is acceptable. `forEachEntity` gives each result an entity-linked ID, helping downstream references survive selection changes. The feature succeeds with a warning when some edges fail and throws when every edge fails.

```featurescript
annotation { "Feature Type Name" : "Independent Fillets" }
export const independentFillets = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Edges", "Filter" : EntityType.EDGE }
        definition.edges is Query;

        annotation { "Name" : "Radius" }
        isLength(definition.radius, BLEND_BOUNDS);
    }
    {
        const totalCount = evaluateQueryCount(context, definition.edges);
        if (totalCount == 0)
        {
            throw regenError("Select at least one edge.", ["edges"]);
        }

        const failedCount = new box(0);
        const failedEdges = new box(qNothing());
        forEachEntity(context, id + "fillet", definition.edges, function(edge is Query, entityId is Id)
        {
            try
            {
                opFillet(context, entityId + "operation", {
                        "entities" : edge,
                        "radius" : definition.radius
                });
            }
            catch
            {
                failedCount[] += 1;
                failedEdges[] = qUnion(failedEdges[], edge);
            }
        });

        if (failedCount[] == totalCount)
        {
            throw regenError("Failed to fillet every selected edge.", failedEdges[]);
        }
        if (failedCount[] > 0)
        {
            setErrorEntities(context, id, { "entities" : failedEdges[] });
            reportFeatureWarning(context, id,
                    "Failed to fillet " ~ failedCount[] ~ " of " ~ totalCount ~ " selected edges.", ["edges"]);
        }
    });
```

Choose an atomic feature instead when every fillet is required. Test one success, one failure, mixed success/failure, total failure, selection removal, and downstream references to an individual fillet.

## Manipulator-Driven Extrude

Use for graphical depth control that updates the same definition fields as the dialog. Adapted from the compact example in Standard Library `manipulator.fs`.

```featurescript
annotation { "Feature Type Name" : "Draggable Extrude", "Manipulator Change Function" : "draggableExtrudeManipulatorChange" }
export const draggableExtrude = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Faces to extrude", "Filter" : EntityType.FACE }
        definition.faces is Query;

        annotation { "Name" : "Depth" }
        isLength(definition.depth, LENGTH_BOUNDS);

        annotation { "Name" : "Opposite direction", "UIHint" : UIHint.OPPOSITE_DIRECTION }
        definition.shouldFlip is boolean;
    }
    {
        if (isQueryEmpty(context, definition.faces))
        {
            throw regenError("Select at least one face to extrude.", ["faces"]);
        }

        const extrudePlane = evFaceTangentPlane(context, {
                "face" : definition.faces,
                "parameter" : vector(0.5, 0.5)
        });
        const depthManipulator = linearManipulator({
                "base" : extrudePlane.origin,
                "direction" : extrudePlane.normal,
                "offset" : definition.shouldFlip ? definition.depth : -definition.depth,
                "primaryParameterId" : "depth"
        });
        addManipulators(context, id, { "depth" : depthManipulator });

        opExtrude(context, id + "extrude", {
                "entities" : definition.faces,
                "direction" : definition.shouldFlip ? extrudePlane.normal : -extrudePlane.normal,
                "endBound" : BoundingType.BLIND,
                "endDepth" : definition.depth
        });
    }, { "shouldFlip" : false });

export function draggableExtrudeManipulatorChange(context is Context, definition is map, newManipulators is map) returns map
{
    const newDepth is ValueWithUnits = newManipulators.depth.offset;
    definition.depth = abs(newDepth);
    definition.shouldFlip = newDepth > 0;
    return definition;
}
```

Test dialog entry and dragging independently, including direction flips and repeated edits. Keep the callback free of persistent context mutations; its role is to update and return the definition.
