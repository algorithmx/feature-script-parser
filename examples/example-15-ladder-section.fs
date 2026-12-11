FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

/*
 * Parametric ladder section.
 *
 * The cross-section is drawn in the world XY plane and every stroke is extruded
 * along +Z from the base plane z = 0 by its own depth. Two vertical rails run
 * the full rail height along Y; `rungCount` horizontal rungs span between them
 * along X and are distributed evenly along Y. Rail depth and rung depth are
 * independent, which is the point of the example. The strokes are chamfered at
 * their end faces (optional) and fused with one tools-only union.
 */

const LADDER_RAIL_HEIGHT_BOUNDS = {
        (meter) : [0.04, 0.2, 0.6],
        (millimeter) : 200,
        (inch) : 8
} as LengthBoundSpec;

const LADDER_RAIL_THICKNESS_BOUNDS = {
        (meter) : [0.002, 0.01, 0.04],
        (millimeter) : 10,
        (inch) : 0.4
} as LengthBoundSpec;

const LADDER_RAIL_DEPTH_BOUNDS = {
        (meter) : [0.002, 0.02, 0.1],
        (millimeter) : 20,
        (inch) : 0.8
} as LengthBoundSpec;

const LADDER_RUNG_THICKNESS_BOUNDS = {
        (meter) : [0.002, 0.008, 0.03],
        (millimeter) : 8,
        (inch) : 0.3
} as LengthBoundSpec;

const LADDER_RUNG_DEPTH_BOUNDS = {
        (meter) : [0.002, 0.012, 0.08],
        (millimeter) : 12,
        (inch) : 0.5
} as LengthBoundSpec;

const LADDER_RUNG_COUNT_BOUNDS = {
        (unitless) : [1, 5, 20]
} as IntegerBoundSpec;

const LADDER_RUNG_INSET_BOUNDS = {
        (meter) : [0.005, 0.015, 0.1],
        (millimeter) : 15,
        (inch) : 0.6
} as LengthBoundSpec;

const LADDER_END_CHAMFER_BOUNDS = {
        (meter) : [0, 0.001, 0.005],
        (millimeter) : 1,
        (inch) : 0.04
} as LengthBoundSpec;

annotation { "Feature Type Name" : "Ladder Section",
             "Feature Type Description" : "Two vertical rails joined by evenly spaced horizontal rungs, each stroke extruded by its own depth and fused into one body." }
export const ladderSection = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Rail height" }
        isLength(definition.railHeight, LADDER_RAIL_HEIGHT_BOUNDS);

        annotation { "Name" : "Rail thickness" }
        isLength(definition.railThickness, LADDER_RAIL_THICKNESS_BOUNDS);

        annotation { "Name" : "Rail depth" }
        isLength(definition.railDepth, LADDER_RAIL_DEPTH_BOUNDS);

        annotation { "Name" : "Rung thickness" }
        isLength(definition.rungThickness, LADDER_RUNG_THICKNESS_BOUNDS);

        annotation { "Name" : "Rung depth" }
        isLength(definition.rungDepth, LADDER_RUNG_DEPTH_BOUNDS);

        annotation { "Name" : "Rung count" }
        isInteger(definition.rungCount, LADDER_RUNG_COUNT_BOUNDS);

        annotation { "Name" : "Rung inset" }
        isLength(definition.rungInset, LADDER_RUNG_INSET_BOUNDS);

        annotation { "Name" : "End chamfer" }
        isLength(definition.endChamfer, LADDER_END_CHAMFER_BOUNDS);
    }
    {
        const railHeight = definition.railHeight;
        const railThickness = definition.railThickness;
        const railDepth = definition.railDepth;
        const rungThickness = definition.rungThickness;
        const rungDepth = definition.rungDepth;
        const rungCount = definition.rungCount;
        const rungInset = definition.rungInset;
        const endChamfer = definition.endChamfer;
        if (railHeight <= 0 * meter)
        {
            throw regenError("Rail height must be greater than zero.", ["railHeight"]);
        }
        if (railThickness <= 0 * meter)
        {
            throw regenError("Rail thickness must be greater than zero.", ["railThickness"]);
        }
        if (railDepth <= 0 * meter)
        {
            throw regenError("Rail depth must be greater than zero.", ["railDepth"]);
        }
        if (rungThickness <= 0 * meter)
        {
            throw regenError("Rung thickness must be greater than zero.", ["rungThickness"]);
        }
        if (rungDepth <= 0 * meter)
        {
            throw regenError("Rung depth must be greater than zero.", ["rungDepth"]);
        }
        if (rungCount < 1)
        {
            throw regenError("Rung count must be at least one.", ["rungCount"]);
        }

        // The rungs occupy the span between the two inset margins. A positive
        // span leaves room for the rungs; the inset must also clear half the rung
        // thickness so the first and last rungs stay inside the rail ends. A
        // single rung is centred instead, so it only needs to fit the rail height.
        const rungSpan = railHeight - 2 * rungInset;
        var rungPitch = 0 * meter;
        if (rungCount > 1)
        {
            if (rungSpan <= 0 * meter)
            {
                throw regenError("Rung inset must be less than half the rail height.", ["rungInset", "railHeight"]);
            }
            if (rungInset <= rungThickness / 2)
            {
                throw regenError("Rung inset must exceed half the rung thickness so the end rungs stay inside the rail ends.", ["rungInset", "rungThickness"]);
            }
            rungPitch = rungSpan / (rungCount - 1);
            if (rungPitch <= rungThickness)
            {
                throw regenError("Rung thickness must leave a positive gap between neighbouring rungs.", ["rungThickness", "rungCount", "rungInset", "railHeight"]);
            }
        }
        else if (rungThickness >= railHeight)
        {
            throw regenError("Rung thickness must be smaller than the rail height so a single rung fits between the rail ends.", ["rungThickness", "railHeight"]);
        }

        // An equal-offsets chamfer around a rectangular end face needs a width
        // below half the shorter side of that face. Check the smallest face.
        if (endChamfer > 0 * meter)
        {
            const smallestEndFace = min([railThickness, railDepth, rungThickness, rungDepth]);
            if (endChamfer >= smallestEndFace / 2)
            {
                throw regenError("End chamfer must be less than half the smallest stroke end face.", ["endChamfer", "railThickness", "railDepth", "rungThickness", "rungDepth"]);
            }
        }

        const remainingTransform = getRemainderPatternTransform(context, { "references" : qNothing() });

        // Build the stroke list: left rail, right rail, then one rung per index.
        // The rungs are exactly railHeight long, so the rails sit at the rung ends
        // and the overall cross-section width is railHeight + 2 * railThickness.
        var strokeSpecs = [];
        strokeSpecs = append(strokeSpecs, {
                "corner1" : vector(0 * meter, 0 * meter, 0 * meter),
                "corner2" : vector(railThickness, railHeight, railDepth),
                "endPlanes" : [plane(vector(0 * meter, 0 * meter, 0 * meter), Y_DIRECTION),
                               plane(vector(0 * meter, railHeight, 0 * meter), Y_DIRECTION)]
        });
        strokeSpecs = append(strokeSpecs, {
                "corner1" : vector(railThickness + railHeight, 0 * meter, 0 * meter),
                "corner2" : vector(railHeight + 2 * railThickness, railHeight, railDepth),
                "endPlanes" : [plane(vector(0 * meter, 0 * meter, 0 * meter), Y_DIRECTION),
                               plane(vector(0 * meter, railHeight, 0 * meter), Y_DIRECTION)]
        });
        for (var i = 0; i < rungCount; i += 1)
        {
            // A single rung sits at the midpoint of the inset span, i.e. at half
            // the rail height; otherwise the rungs are evenly spaced across it.
            const rungCenterY = rungInset + (rungCount > 1 ? i * rungPitch : rungSpan / 2);
            strokeSpecs = append(strokeSpecs, {
                    "corner1" : vector(railThickness, rungCenterY - rungThickness / 2, 0 * meter),
                    "corner2" : vector(railThickness + railHeight, rungCenterY + rungThickness / 2, rungDepth),
                    "endPlanes" : [plane(vector(railThickness, 0 * meter, 0 * meter), X_DIRECTION),
                                   plane(vector(railThickness + railHeight, 0 * meter, 0 * meter), X_DIRECTION)]
            });
        }

        // Create every stroke with its own hierarchical id, chamfer its end faces
        // before the union, and collect the new bodies for the single fuse.
        var strokeQueries = [];
        for (var s = 0; s < size(strokeSpecs); s += 1)
        {
            const spec = strokeSpecs[s];
            const strokeId = id + ("stroke" ~ s);
            fCuboid(context, strokeId, {
                    "corner1" : spec.corner1,
                    "corner2" : spec.corner2
            });
            strokeQueries = append(strokeQueries, qCreatedBy(strokeId, EntityType.BODY));

            if (endChamfer > 0 * meter)
            {
                const endEdges = qUnion([
                        qCoincidesWithPlane(qCreatedBy(strokeId, EntityType.EDGE), spec.endPlanes[0]),
                        qCoincidesWithPlane(qCreatedBy(strokeId, EntityType.EDGE), spec.endPlanes[1])
                ]);
                opChamfer(context, strokeId + "Ends", {
                        "entities" : endEdges,
                        "chamferType" : ChamferType.EQUAL_OFFSETS,
                        "width" : endChamfer
                });
            }
        }

        // Tools-only union: every stroke is a tool, so the bodies merge instead
        // of being consumed against a target. Do not query qCreatedBy on this
        // operation id afterwards; a tools-only union keeps the first tool's
        // identity and owns no body of its own.
        opBoolean(context, id + "union", {
                "tools" : qUnion(strokeQueries),
                "operationType" : BooleanOperationType.UNION
        });

        transformResultIfNecessary(context, id, remainingTransform);
    });
