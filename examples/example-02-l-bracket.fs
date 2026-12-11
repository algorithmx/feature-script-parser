FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// Parametric L-bracket with mounting holes.
//
// The L profile is drawn in the world XY plane and extruded along +Z by
// legWidth. The horizontal leg runs along +X, the vertical leg runs along +Y,
// and each leg is `thickness` wide in the profile plane. Two through-holes are
// drilled across the thickness of each leg, and the reentrant corner where the
// legs meet is filleted. A small derived fillet is applied to the outer
// vertical (Z-parallel) edges.

const HORIZONTAL_LEG_LENGTH_BOUNDS = {
    (millimeter) : [20, 100, 500],
    (inch) : 4
} as LengthBoundSpec;

const VERTICAL_LEG_LENGTH_BOUNDS = {
    (millimeter) : [20, 80, 500],
    (inch) : 3
} as LengthBoundSpec;

const LEG_WIDTH_BOUNDS = {
    (millimeter) : [5, 25, 200],
    (inch) : 1
} as LengthBoundSpec;

const THICKNESS_BOUNDS = {
    (millimeter) : [2, 12, 50],
    (inch) : 0.5
} as LengthBoundSpec;

const HOLE_DIAMETER_BOUNDS = {
    (millimeter) : [1, 5, 30],
    (inch) : 0.25
} as LengthBoundSpec;

const HOLE_EDGE_INSET_BOUNDS = {
    (millimeter) : [0.5, 3, 20],
    (inch) : 0.1
} as LengthBoundSpec;

const INNER_FILLET_RADIUS_BOUNDS = {
    (millimeter) : [0.5, 5, 25],
    (inch) : 0.2
} as LengthBoundSpec;

annotation { "Feature Type Name" : "L-Bracket with Mounting Holes", "Feature Type Description" : "Angle bracket with two mounting holes per leg and an inner corner fillet." }
export const lBracket = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Horizontal leg length" }
        isLength(definition.horizontalLegLength, HORIZONTAL_LEG_LENGTH_BOUNDS);

        annotation { "Name" : "Vertical leg length" }
        isLength(definition.verticalLegLength, VERTICAL_LEG_LENGTH_BOUNDS);

        annotation { "Name" : "Leg width" }
        isLength(definition.legWidth, LEG_WIDTH_BOUNDS);

        annotation { "Name" : "Thickness" }
        isLength(definition.thickness, THICKNESS_BOUNDS);

        annotation { "Name" : "Hole diameter" }
        isLength(definition.holeDiameter, HOLE_DIAMETER_BOUNDS);

        annotation { "Name" : "Hole edge inset" }
        isLength(definition.holeEdgeInset, HOLE_EDGE_INSET_BOUNDS);

        annotation { "Name" : "Inner fillet radius" }
        isLength(definition.innerFilletRadius, INNER_FILLET_RADIUS_BOUNDS);
    }
    {
        const horizontalLegLength = definition.horizontalLegLength;
        const verticalLegLength = definition.verticalLegLength;
        const legWidth = definition.legWidth;
        const thickness = definition.thickness;
        const holeDiameter = definition.holeDiameter;
        const holeEdgeInset = definition.holeEdgeInset;
        const innerFilletRadius = definition.innerFilletRadius;

        const holeRadius = holeDiameter / 2;
        const halfLegWidth = legWidth / 2;
        const drillClearance = holeEdgeInset;
        const outerFilletRadius = min([innerFilletRadius / 2, thickness / 2, holeEdgeInset / 2]);

        // Preconditions: the legs must leave room for the corner fillet and the
        // two holes drilled across each leg.
        if (horizontalLegLength <= thickness)
        {
            throw regenError("Horizontal leg length must be greater than the leg thickness.", ["horizontalLegLength", "thickness"]);
        }
        if (verticalLegLength <= thickness)
        {
            throw regenError("Vertical leg length must be greater than the leg thickness.", ["verticalLegLength", "thickness"]);
        }
        if (holeDiameter + 2 * holeEdgeInset > thickness)
        {
            throw regenError("Hole diameter plus twice the edge inset must fit inside the leg thickness.", ["holeDiameter", "holeEdgeInset", "thickness"]);
        }
        if (innerFilletRadius > min(horizontalLegLength - thickness, verticalLegLength - thickness) / 2)
        {
            throw regenError("Inner fillet radius must fit inside the legs.", ["innerFilletRadius", "horizontalLegLength", "verticalLegLength", "thickness"]);
        }
        if (2 * holeDiameter + 2 * holeEdgeInset + innerFilletRadius > horizontalLegLength - thickness)
        {
            throw regenError("The two horizontal holes must fit between the inner fillet and the free end.", ["holeDiameter", "holeEdgeInset", "innerFilletRadius", "horizontalLegLength", "thickness"]);
        }
        if (2 * holeDiameter + 2 * holeEdgeInset + innerFilletRadius > verticalLegLength - thickness)
        {
            throw regenError("The two vertical holes must fit between the inner fillet and the free end.", ["holeDiameter", "holeEdgeInset", "innerFilletRadius", "verticalLegLength", "thickness"]);
        }

        // L profile in the world XY plane, closed on itself.
        const profilePoints = [
            vector(0 * meter, 0 * meter),
            vector(horizontalLegLength, 0 * meter),
            vector(horizontalLegLength, thickness),
            vector(thickness, thickness),
            vector(thickness, verticalLegLength),
            vector(0 * meter, verticalLegLength),
            vector(0 * meter, 0 * meter)
        ];

        const sketchId = id + "profile";
        const sketch = newSketchOnPlane(context, sketchId, {
                "sketchPlane" : XY_PLANE
        });
        skPolyline(sketch, "lProfile", {
                "points" : profilePoints
        });
        skSolve(sketch);

        opExtrude(context, id + "extrude", {
                "entities" : qSketchRegion(sketchId, true),
                "direction" : Z_DIRECTION,
                "endBound" : BoundingType.BLIND,
                "endDepth" : legWidth
        });

        opDeleteBodies(context, id + "deleteProfile", {
                "entities" : qCreatedBy(sketchId, EntityType.BODY)
        });

        const bracketBody = qCreatedBy(id + "extrude", EntityType.BODY);
        const verticalEdges = qParallelEdges(qOwnedByBody(bracketBody, EntityType.EDGE), Z_DIRECTION);
        const innerCornerEdges = qEdgeConvexityTypeFilter(verticalEdges, EdgeConvexityType.CONCAVE);
        const outerCornerEdges = qEdgeConvexityTypeFilter(verticalEdges, EdgeConvexityType.CONVEX);

        opFillet(context, id + "innerFillet", {
                "entities" : innerCornerEdges,
                "radius" : innerFilletRadius
        });

        opFillet(context, id + "outerFillet", {
                "entities" : outerCornerEdges,
                "radius" : outerFilletRadius
        });

        // The near hole starts one edge inset beyond the inner fillet so the
        // drill stays clear of it; the far hole sits one edge inset from the
        // free end of the leg.
        const horizontalHoleNearX = thickness + innerFilletRadius + holeEdgeInset + holeRadius;
        const horizontalHoleFarX = horizontalLegLength - holeEdgeInset - holeRadius;
        const verticalHoleNearY = thickness + innerFilletRadius + holeEdgeInset + holeRadius;
        const verticalHoleFarY = verticalLegLength - holeEdgeInset - holeRadius;

        fCylinder(context, id + "holeHorizontalNear", {
                "bottomCenter" : vector(horizontalHoleNearX, -drillClearance, halfLegWidth),
                "topCenter" : vector(horizontalHoleNearX, thickness + drillClearance, halfLegWidth),
                "radius" : holeRadius
        });
        fCylinder(context, id + "holeHorizontalFar", {
                "bottomCenter" : vector(horizontalHoleFarX, -drillClearance, halfLegWidth),
                "topCenter" : vector(horizontalHoleFarX, thickness + drillClearance, halfLegWidth),
                "radius" : holeRadius
        });
        fCylinder(context, id + "holeVerticalNear", {
                "bottomCenter" : vector(-drillClearance, verticalHoleNearY, halfLegWidth),
                "topCenter" : vector(thickness + drillClearance, verticalHoleNearY, halfLegWidth),
                "radius" : holeRadius
        });
        fCylinder(context, id + "holeVerticalFar", {
                "bottomCenter" : vector(-drillClearance, verticalHoleFarY, halfLegWidth),
                "topCenter" : vector(thickness + drillClearance, verticalHoleFarY, halfLegWidth),
                "radius" : holeRadius
        });

        opBoolean(context, id + "holes", {
                "tools" : qUnion([
                        qCreatedBy(id + "holeHorizontalNear", EntityType.BODY),
                        qCreatedBy(id + "holeHorizontalFar", EntityType.BODY),
                        qCreatedBy(id + "holeVerticalNear", EntityType.BODY),
                        qCreatedBy(id + "holeVerticalFar", EntityType.BODY)
                ]),
                "targets" : bracketBody,
                "operationType" : BooleanOperationType.SUBTRACTION
        });
    });
