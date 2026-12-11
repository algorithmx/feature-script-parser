# FeatureScript implementation examples

## Contents

- Quick Cube
- Metric Hex Nut
- Fillet Everything
- Through Slot

Use each example as a separate insertion snippet below the Feature Studio's generated imports. Preserve the generated version header. These examples are checked against official documentation and Standard Library patterns; they still require compilation and regeneration in the target Onshape version.

## Quick Cube

Use for the smallest complete dialog-to-solid workflow. Adapted from CAD Junkie's FeatureScript 101 Quick Cube lesson.

```featurescript
annotation { "Feature Type Name" : "Quick Cube" }
export const quickCube = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Cube size" }
        isLength(definition.cubeSize, LENGTH_BOUNDS);
    }
    {
        fCuboid(context, id + "cube", {
                "corner1" : vector(0, 0, 0) * meter,
                "corner2" : vector(1, 1, 1) * definition.cubeSize
        });
    });
```

Prefer this primitive over manually creating a rectangle sketch and extruding it unless additional behavior is required.

## Metric Hex Nut

Use for an enum-driven standard part, analytic sketch geometry, nested sketch-region selection, extrusion, and cleanup. This combines CAD Junkie's basic nut and dropdown lessons and stores quantities with units directly in the table.

The sample dimensions below come from the introductory course's simplified ISO 4032-style example. Verify them against the applicable standard and supplier before manufacturing. The bore is plain: no thread, chamfer, or tolerance model is created.

```featurescript
export enum NutSize
{
    annotation { "Name" : "M3" }
    M3,
    annotation { "Name" : "M4" }
    M4,
    annotation { "Name" : "M5" }
    M5,
    annotation { "Name" : "M6" }
    M6,
    annotation { "Name" : "M8" }
    M8
}

const NUT_DIMENSIONS = {
        NutSize.M3 : { "holeDiameter" : 3 * millimeter, "acrossFlats" : 5.5 * millimeter, "thickness" : 2.4 * millimeter },
        NutSize.M4 : { "holeDiameter" : 4 * millimeter, "acrossFlats" : 7 * millimeter, "thickness" : 3.2 * millimeter },
        NutSize.M5 : { "holeDiameter" : 5 * millimeter, "acrossFlats" : 8 * millimeter, "thickness" : 4.7 * millimeter },
        NutSize.M6 : { "holeDiameter" : 6 * millimeter, "acrossFlats" : 10 * millimeter, "thickness" : 5.2 * millimeter },
        NutSize.M8 : { "holeDiameter" : 8 * millimeter, "acrossFlats" : 13 * millimeter, "thickness" : 6.8 * millimeter }
};

annotation { "Feature Type Name" : "Metric Hex Nut" }
export const metricHexNut = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Size", "Default" : "M5" }
        definition.size is NutSize;
    }
    {
        const dimensions = NUT_DIMENSIONS[definition.size];
        const sketchId = id + "profile";
        const sketch = newSketchOnPlane(context, sketchId, {
                "sketchPlane" : plane(WORLD_ORIGIN, Z_DIRECTION)
        });

        // A regular hexagon's circumradius is its across-flats size / sqrt(3).
        skRegularPolygon(sketch, "hexagon", {
                "center" : vector(0, 0) * meter,
                "firstVertex" : vector(dimensions.acrossFlats / sqrt(3), 0 * meter),
                "sides" : 6
        });
        skCircle(sketch, "bore", {
                "center" : vector(0, 0) * meter,
                "radius" : dimensions.holeDiameter / 2
        });
        skSolve(sketch);

        // Exclude the enclosed bore disk and extrude only the outer ring.
        opExtrude(context, id + "extrude", {
                "entities" : qSketchRegion(sketchId, true),
                "direction" : Z_DIRECTION,
                "endBound" : BoundingType.BLIND,
                "endDepth" : dimensions.thickness
        });

        opDeleteBodies(context, id + "deleteProfile", {
                "entities" : qCreatedBy(sketchId, EntityType.BODY)
        });
    });
```

Extend the interface deliberately: add placement, chamfers, thread representation, and boolean merge behavior as separate tested changes rather than complicating the first working version.

## Fillet Everything

Use for declarative query-driven selection that does not store explicit edge references. Adapted from Onshape's feature-type documentation.

```featurescript
annotation { "Feature Type Name" : "Fillet Everything" }
export const filletEverything = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Fillet radius" }
        isLength(definition.filletRadius, BLEND_BOUNDS);
    }
    {
        opFillet(context, id + "fillet", {
                "entities" : qBodyType(qEverything(EntityType.EDGE), BodyType.SOLID),
                "radius" : definition.filletRadius
        });
    });
```

Do not interpret query robustness as a guarantee that every radius is geometrically feasible. Test upstream changes and expect the kernel to reject impossible blends.

## Through Slot

Use for a multi-operation cutting feature: extrude a sketch edge into a sheet, thicken it into a tool, remove the intermediate sheet, and subtract the tool. Adapted from Onshape's official slot tutorial with explicit runtime input checks.

```featurescript
annotation { "Feature Type Name" : "Through Slot" }
export const throughSlot = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Slot path", "Filter" : EntityType.EDGE && SketchObject.YES, "MaxNumberOfPicks" : 1 }
        definition.slotPath is Query;

        annotation { "Name" : "Part to cut", "Filter" : EntityType.BODY && BodyType.SOLID, "MaxNumberOfPicks" : 1 }
        definition.partToCut is Query;

        annotation { "Name" : "Width" }
        isLength(definition.width, LENGTH_BOUNDS);
    }
    {
        if (evaluateQueryCount(context, definition.slotPath) != 1)
        {
            throw regenError("Select exactly one slot path.", ["slotPath"]);
        }
        if (evaluateQueryCount(context, definition.partToCut) != 1)
        {
            throw regenError("Select exactly one solid part to cut.", ["partToCut"]);
        }

        const ownerPlane = try silent(evOwnerSketchPlane(context, { "entity" : definition.slotPath }));
        if (ownerPlane == undefined)
        {
            throw regenError("The slot path must belong to a sketch.", ["slotPath"]);
        }

        const sheetId = id + "sheet";
        const toolId = id + "tool";
        opExtrude(context, sheetId, {
                "entities" : definition.slotPath,
                "direction" : ownerPlane.normal,
                "endBound" : BoundingType.THROUGH_ALL,
                "startBound" : BoundingType.THROUGH_ALL
        });

        opThicken(context, toolId, {
                "entities" : qCreatedBy(sheetId, EntityType.BODY),
                "thickness1" : definition.width / 2,
                "thickness2" : definition.width / 2
        });

        opDeleteBodies(context, id + "deleteSheet", {
                "entities" : qCreatedBy(sheetId, EntityType.BODY)
        });

        opBoolean(context, id + "subtract", {
                "tools" : qCreatedBy(toolId, EntityType.BODY),
                "targets" : definition.partToCut,
                "operationType" : BooleanOperationType.SUBTRACTION
        });
    });
```

Test paths on the top, bottom, middle, and outside of the target part. Add a no-op warning or error if a valid slot tool does not intersect the selected target and the intended contract requires material removal.
