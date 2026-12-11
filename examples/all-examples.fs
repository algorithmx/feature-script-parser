FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// ========================================================================
// Example 01 — example-01-hex-bolt.fs
// ========================================================================
// Dialog bounds. The first unit entry sets the minimum, default and maximum;
// the later entries only override the default shown for that unit.
const SHANK_DIAMETER_BOUNDS =
{
    (meter) : [0.001, 0.008, 0.05],
    (millimeter) : 8,
    (inch) : 0.315
} as LengthBoundSpec;

const SHANK_LENGTH_BOUNDS =
{
    (meter) : [0.001, 0.025, 0.2],
    (millimeter) : 25,
    (inch) : 1.0
} as LengthBoundSpec;

const HEAD_SIZE_ACROSS_FLATS_BOUNDS =
{
    (meter) : [0.003, 0.013, 0.1],
    (millimeter) : 13,
    (inch) : 0.5
} as LengthBoundSpec;

const HEAD_HEIGHT_BOUNDS =
{
    (meter) : [0.001, 0.006, 0.05],
    (millimeter) : 6,
    (inch) : 0.25
} as LengthBoundSpec;

const HEAD_CHAMFER_BOUNDS =
{
    (meter) : [0.0002, 0.001, 0.01],
    (millimeter) : 1,
    (inch) : 0.04
} as LengthBoundSpec;

annotation { "Feature Type Name" : "Hex Head Bolt" }
export const hexBolt = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Shank diameter" }
        isLength(definition.shankDiameter, SHANK_DIAMETER_BOUNDS);

        annotation { "Name" : "Shank length" }
        isLength(definition.shankLength, SHANK_LENGTH_BOUNDS);

        annotation { "Name" : "Head size across flats" }
        isLength(definition.headSizeAcrossFlats, HEAD_SIZE_ACROSS_FLATS_BOUNDS);

        annotation { "Name" : "Head height" }
        isLength(definition.headHeight, HEAD_HEIGHT_BOUNDS);

        annotation { "Name" : "Head chamfer" }
        isLength(definition.headChamfer, HEAD_CHAMFER_BOUNDS);
    }
    {
        if (definition.shankDiameter <= 0 * millimeter ||
            definition.shankLength <= 0 * millimeter ||
            definition.headSizeAcrossFlats <= 0 * millimeter ||
            definition.headHeight <= 0 * millimeter ||
            definition.headChamfer <= 0 * millimeter)
        {
            throw regenError("All lengths must be greater than zero.",
                    ["shankDiameter", "shankLength", "headSizeAcrossFlats", "headHeight", "headChamfer"]);
        }

        // The hexagon's inscribed circle must contain the shank cross-section.
        if (definition.headSizeAcrossFlats <= definition.shankDiameter)
        {
            throw regenError("Head size across flats must be greater than the shank diameter.",
                    ["headSizeAcrossFlats", "shankDiameter"]);
        }

        // Keep the chamfer clear of the head's mid-height and of the hexagon center.
        if (definition.headChamfer >= definition.headHeight / 2)
        {
            throw regenError("Head chamfer must be less than half the head height.",
                    ["headChamfer", "headHeight"]);
        }
        if (definition.headChamfer >= definition.headSizeAcrossFlats / 2)
        {
            throw regenError("Head chamfer must be less than half the head size across flats.",
                    ["headChamfer", "headSizeAcrossFlats"]);
        }

        // A regular hexagon's circumradius is its across-flats size divided by sqrt(3).
        const hexagonCircumradius = definition.headSizeAcrossFlats / sqrt(3);
        const headTop = definition.shankLength + definition.headHeight;

        // Cylindrical shank, from the origin up to the underside of the head.
        fCylinder(context, id + "shank", {
                "bottomCenter" : vector(0, 0, 0) * meter,
                "topCenter" : vector(0, 0, 1) * definition.shankLength,
                "radius" : definition.shankDiameter / 2
        });

        // Hexagonal head profile on the plane where the shank ends.
        const headProfileId = id + "headProfile";
        const headSketch = newSketchOnPlane(context, headProfileId, {
                "sketchPlane" : plane(vector(0, 0, 1) * definition.shankLength, Z_DIRECTION)
        });
        skRegularPolygon(headSketch, "hexagon", {
                "center" : vector(0, 0) * meter,
                "firstVertex" : vector(hexagonCircumradius, 0 * meter),
                "sides" : 6
        });
        skSolve(headSketch);

        const headExtrudeId = id + "head";
        opExtrude(context, headExtrudeId, {
                "entities" : qSketchRegion(headProfileId, true),
                "direction" : Z_DIRECTION,
                "endBound" : BoundingType.BLIND,
                "endDepth" : definition.headHeight
        });

        // The extrude consumed the sketch region; remove the remaining sketch body.
        opDeleteBodies(context, id + "deleteHeadProfile", {
                "entities" : qCreatedBy(headProfileId, EntityType.BODY)
        });

        // Chamfer only the six outer edges lying in the head's top plane.
        const headTopPlane = plane(vector(0, 0, 1) * headTop, Z_DIRECTION);
        opChamfer(context, id + "headChamfer", {
                "entities" : qCoincidesWithPlane(qCreatedBy(headExtrudeId, EntityType.EDGE), headTopPlane),
                "chamferType" : ChamferType.EQUAL_OFFSETS,
                "width" : definition.headChamfer
        });

        // Merge the chamfered head with the shank into one new body.
        opBoolean(context, id + "union", {
                "tools" : qUnion([
                        qCreatedBy(id + "shank", EntityType.BODY),
                        qCreatedBy(headExtrudeId, EntityType.BODY)
                ]),
                "operationType" : BooleanOperationType.UNION
        });
    });

// ========================================================================
// Example 02 — example-02-l-bracket.fs
// ========================================================================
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

// ========================================================================
// Example 03 — example-03-v-groove-pulley.fs
// ========================================================================
/*
 * Parametric V-groove pulley.
 *
 * A solid of revolution about the world Z axis. The radial half-profile is a
 * closed polygon: bore wall, two end faces, and an outer rim carrying a row of
 * V-shaped notches. Revolving that profile 360 degrees produces the pulley
 * body with a central through bore and no extra booleans.
 */

const OUTER_DIAMETER_BOUNDS =
{
    (meter) : [0.01, 0.08, 0.5],
    (centimeter) : 8,
    (millimeter) : 80,
    (inch) : 3.15,
    (foot) : 0.262,
    (yard) : 0.0873
} as LengthBoundSpec;

const BORE_DIAMETER_BOUNDS =
{
    (meter) : [0.001, 0.02, 0.2],
    (centimeter) : 2,
    (millimeter) : 20,
    (inch) : 0.787,
    (foot) : 0.0656,
    (yard) : 0.0219
} as LengthBoundSpec;

const WIDTH_BOUNDS =
{
    (meter) : [0.001, 0.03, 0.2],
    (centimeter) : 3,
    (millimeter) : 30,
    (inch) : 1.18,
    (foot) : 0.0984,
    (yard) : 0.0328
} as LengthBoundSpec;

const GROOVE_DEPTH_BOUNDS =
{
    (meter) : [0.0001, 0.003, 0.02],
    (centimeter) : 0.3,
    (millimeter) : 3,
    (inch) : 0.118,
    (foot) : 0.00984,
    (yard) : 0.00328
} as LengthBoundSpec;

const GROOVE_TOP_WIDTH_BOUNDS =
{
    (meter) : [0.0001, 0.005, 0.05],
    (centimeter) : 0.5,
    (millimeter) : 5,
    (inch) : 0.197,
    (foot) : 0.0164,
    (yard) : 0.00547
} as LengthBoundSpec;

const GROOVE_COUNT_BOUNDS =
{
    (unitless) : [1, 3, 50]
} as IntegerBoundSpec;

annotation { "Feature Type Name" : "V-Groove Pulley",
        "Feature Type Description" : "Revolved pulley rim with a row of V-shaped grooves and a central through bore." }
export const vGroovePulley = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Outer diameter" }
        isLength(definition.outerDiameter, OUTER_DIAMETER_BOUNDS);

        annotation { "Name" : "Bore diameter" }
        isLength(definition.boreDiameter, BORE_DIAMETER_BOUNDS);

        annotation { "Name" : "Width" }
        isLength(definition.width, WIDTH_BOUNDS);

        annotation { "Name" : "Groove count" }
        isInteger(definition.grooveCount, GROOVE_COUNT_BOUNDS);

        annotation { "Name" : "Groove depth" }
        isLength(definition.grooveDepth, GROOVE_DEPTH_BOUNDS);

        annotation { "Name" : "Groove top width" }
        isLength(definition.grooveTopWidth, GROOVE_TOP_WIDTH_BOUNDS);
    }
    {
        const outerRadius = definition.outerDiameter / 2;
        const boreRadius = definition.boreDiameter / 2;
        const halfWidth = definition.width / 2;
        const pitch = definition.width / definition.grooveCount;
        const grooveTopHalf = definition.grooveTopWidth / 2;

        if (definition.width <= 0 * meter)
        {
            throw regenError("Width must be greater than zero.", ["width"]);
        }
        if (definition.grooveCount < 1)
        {
            throw regenError("Groove count must be at least one.", ["grooveCount"]);
        }
        if (definition.boreDiameter >= definition.outerDiameter)
        {
            throw regenError("Bore diameter must be smaller than outer diameter.", ["boreDiameter", "outerDiameter"]);
        }
        if (definition.grooveDepth >= outerRadius - boreRadius)
        {
            throw regenError("Groove depth must leave material between the groove root and the bore.", ["grooveDepth", "outerDiameter", "boreDiameter"]);
        }
        if (definition.grooveTopWidth >= pitch)
        {
            throw regenError("Groove top width must be smaller than the groove pitch (width divided by groove count).", ["grooveTopWidth", "width", "grooveCount"]);
        }

        /*
         * Sketch coordinates on the XZ plane: local x is the world Z axis
         * (axial), local y is the world X axis (radial). The profile therefore
         * has radial coordinate >= boreRadius > 0 and never touches the axis.
         */
        const sketchId = id + "profile";
        const sketch = newSketchOnPlane(context, sketchId, {
                "sketchPlane" : XZ_PLANE
        });

        var points = [vector(-halfWidth, boreRadius)];
        points = append(points, vector(-halfWidth, outerRadius));
        for (var i = 0; i < definition.grooveCount; i += 1)
        {
            const grooveCenter = -halfWidth + pitch * (i + 0.5);
            points = append(points, vector(grooveCenter - grooveTopHalf, outerRadius));
            points = append(points, vector(grooveCenter, outerRadius - definition.grooveDepth));
            points = append(points, vector(grooveCenter + grooveTopHalf, outerRadius));
        }
        points = append(points, vector(halfWidth, outerRadius));
        points = append(points, vector(halfWidth, boreRadius));

        const pointCount = size(points);
        for (var i = 0; i < pointCount; i += 1)
        {
            skLineSegment(sketch, "edge." ~ i, {
                    "start" : points[i],
                    "end" : points[(i + 1) % pointCount]
            });
        }
        skSolve(sketch);

        opRevolve(context, id + "revolve", {
                "entities" : qCreatedBy(sketchId, EntityType.FACE),
                "axis" : line(WORLD_ORIGIN, Z_DIRECTION),
                "angleForward" : 360 * degree
        });

        opDeleteBodies(context, id + "deleteProfile", {
                "entities" : qCreatedBy(sketchId, EntityType.BODY)
        });
    });

// ========================================================================
// Example 04 — example-04-keyed-shaft-collar.fs
// ========================================================================
// Dialog bounds. The first entry carries [minimum, default, maximum] in millimeters;
// the remaining entries are the dialog default for each other length unit.
const BORE_BOUNDS =
{
    (millimeter) : [1, 20, 200],
    (meter) : 0.02,
    (centimeter) : 2,
    (inch) : 0.79,
    (foot) : 0.066,
    (yard) : 0.022
} as LengthBoundSpec;

const OUTER_BOUNDS =
{
    (millimeter) : [2, 35, 500],
    (meter) : 0.035,
    (centimeter) : 3.5,
    (inch) : 1.4,
    (foot) : 0.115,
    (yard) : 0.0385
} as LengthBoundSpec;

const COLLAR_WIDTH_BOUNDS =
{
    (millimeter) : [0.5, 15, 500],
    (meter) : 0.015,
    (centimeter) : 1.5,
    (inch) : 0.6,
    (foot) : 0.05,
    (yard) : 0.0165
} as LengthBoundSpec;

const KEY_WIDTH_BOUNDS =
{
    (millimeter) : [0.5, 6, 50],
    (meter) : 0.006,
    (centimeter) : 0.6,
    (inch) : 0.24,
    (foot) : 0.02,
    (yard) : 0.0066
} as LengthBoundSpec;

const KEY_DEPTH_BOUNDS =
{
    (millimeter) : [0.2, 2.5, 25],
    (meter) : 0.0025,
    (centimeter) : 0.25,
    (inch) : 0.1,
    (foot) : 0.0082,
    (yard) : 0.00275
} as LengthBoundSpec;

const SET_SCREW_BOUNDS =
{
    (millimeter) : [0.5, 4, 25],
    (meter) : 0.004,
    (centimeter) : 0.4,
    (inch) : 0.16,
    (foot) : 0.013,
    (yard) : 0.0044
} as LengthBoundSpec;

annotation { "Feature Type Name" : "Keyed Shaft Collar", "Feature Type Description" : "Ring with a bored keyway and a radial set-screw hole." }
export const keyedShaftCollar = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Bore diameter" }
        isLength(definition.boreDiameter, BORE_BOUNDS);

        annotation { "Name" : "Outer diameter" }
        isLength(definition.outerDiameter, OUTER_BOUNDS);

        annotation { "Name" : "Collar width" }
        isLength(definition.width, COLLAR_WIDTH_BOUNDS);

        annotation { "Name" : "Key width" }
        isLength(definition.keyWidth, KEY_WIDTH_BOUNDS);

        annotation { "Name" : "Key depth" }
        isLength(definition.keyDepth, KEY_DEPTH_BOUNDS);

        annotation { "Name" : "Set screw diameter" }
        isLength(definition.setScrewDiameter, SET_SCREW_BOUNDS);
    }
    {
        const boreRadius = definition.boreDiameter / 2;
        const outerRadius = definition.outerDiameter / 2;
        const halfWidth = definition.width / 2;
        const wallThickness = outerRadius - boreRadius;

        if (definition.width <= 0 * meter)
        {
            throw regenError("Collar width must be greater than zero.", ["width"]);
        }

        if (definition.boreDiameter >= definition.outerDiameter)
        {
            throw regenError("Bore diameter must be smaller than outer diameter.", ["boreDiameter", "outerDiameter"]);
        }

        // The keyway rectangle reaches its largest radius at its outer corners.
        const keywayOuterRadius = sqrt((definition.keyWidth / 2)^2 + (boreRadius + definition.keyDepth)^2);
        if (definition.keyWidth >= definition.boreDiameter || keywayOuterRadius >= outerRadius)
        {
            throw regenError("Key width and key depth must fit inside the collar wall.", ["keyWidth", "keyDepth", "boreDiameter", "outerDiameter"]);
        }

        if (definition.setScrewDiameter >= wallThickness || definition.setScrewDiameter >= definition.width)
        {
            throw regenError("Set screw diameter must fit the collar rim and width.", ["setScrewDiameter", "boreDiameter", "outerDiameter", "width"]);
        }

        // Outer ring.
        fCylinder(context, id + "outer", {
                "bottomCenter" : vector(0, 0, 0) * meter,
                "topCenter" : vector(0, 0, 1) * definition.width,
                "radius" : outerRadius
        });

        // Bore tool, extended past both faces for a clean through cut.
        fCylinder(context, id + "bore", {
                "bottomCenter" : vector(0, 0, -1) * halfWidth,
                "topCenter" : vector(0, 0, 1) * (definition.width + halfWidth),
                "radius" : boreRadius
        });

        // Keyway tool: rectangular slot from the bore center plane out to the key bottom.
        fCuboid(context, id + "keyway", {
                "corner1" : vector(-definition.keyWidth / 2, 0 * meter, -halfWidth),
                "corner2" : vector(definition.keyWidth / 2, boreRadius + definition.keyDepth, definition.width + halfWidth)
        });

        // Radial set-screw tool through the rim on the +X side.
        const rimMargin = definition.setScrewDiameter;
        fCylinder(context, id + "setScrew", {
                "bottomCenter" : vector(boreRadius - rimMargin, 0 * meter, halfWidth),
                "topCenter" : vector(outerRadius + rimMargin, 0 * meter, halfWidth),
                "radius" : definition.setScrewDiameter / 2
        });

        opBoolean(context, id + "collar", {
                "tools" : qUnion([
                        qCreatedBy(id + "bore", EntityType.BODY),
                        qCreatedBy(id + "keyway", EntityType.BODY),
                        qCreatedBy(id + "setScrew", EntityType.BODY)
                ]),
                "targets" : qCreatedBy(id + "outer", EntityType.BODY),
                "operationType" : BooleanOperationType.SUBTRACTION
        });
    });

// ========================================================================
// Example 05 — example-05-heatsink.fs
// ========================================================================
/*
 * Parametric finned heatsink.
 *
 * A rectangular base plate carries a row of thin fins that run the full length
 * of the base and stand on its top face. The fins are spaced evenly across the
 * base width, patterned from a single seed fin, and fused with the base into a
 * single solid body.
 */

const BASE_LENGTH_BOUNDS =
{
    (meter) : [0.02, 0.08, 0.3],
    (millimeter) : 80,
    (inch) : 3
} as LengthBoundSpec;

const BASE_WIDTH_BOUNDS =
{
    (meter) : [0.02, 0.06, 0.3],
    (millimeter) : 60,
    (inch) : 2.5
} as LengthBoundSpec;

const BASE_THICKNESS_BOUNDS =
{
    (meter) : [0.001, 0.005, 0.05],
    (millimeter) : 5,
    (inch) : 0.2
} as LengthBoundSpec;

const FIN_COUNT_BOUNDS =
{
    (unitless) : [1, 7, 50]
} as IntegerBoundSpec;

const FIN_HEIGHT_BOUNDS =
{
    (meter) : [0.002, 0.025, 0.1],
    (millimeter) : 25,
    (inch) : 1
} as LengthBoundSpec;

const FIN_THICKNESS_BOUNDS =
{
    (meter) : [0.0005, 0.0015, 0.01],
    (millimeter) : 1.5,
    (inch) : 0.06
} as LengthBoundSpec;

annotation { "Feature Type Name" : "Finned Heatsink",
             "Feature Type Description" : "Rectangular base plate with evenly spaced vertical fins, fused into one body." }
export const finnedHeatsink = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Base length" }
        isLength(definition.baseLength, BASE_LENGTH_BOUNDS);

        annotation { "Name" : "Base width" }
        isLength(definition.baseWidth, BASE_WIDTH_BOUNDS);

        annotation { "Name" : "Base thickness" }
        isLength(definition.baseThickness, BASE_THICKNESS_BOUNDS);

        annotation { "Name" : "Fin count" }
        isInteger(definition.finCount, FIN_COUNT_BOUNDS);

        annotation { "Name" : "Fin height" }
        isLength(definition.finHeight, FIN_HEIGHT_BOUNDS);

        annotation { "Name" : "Fin thickness" }
        isLength(definition.finThickness, FIN_THICKNESS_BOUNDS);
    }
    {
        if (definition.baseLength <= 0 * meter)
        {
            throw regenError("Base length must be greater than zero.", ["baseLength"]);
        }
        if (definition.baseWidth <= 0 * meter)
        {
            throw regenError("Base width must be greater than zero.", ["baseWidth"]);
        }
        if (definition.baseThickness <= 0 * meter)
        {
            throw regenError("Base thickness must be greater than zero.", ["baseThickness"]);
        }
        if (definition.finHeight <= 0 * meter)
        {
            throw regenError("Fin height must be greater than zero.", ["finHeight"]);
        }
        if (definition.finThickness <= 0 * meter)
        {
            throw regenError("Fin thickness must be greater than zero.", ["finThickness"]);
        }
        if (definition.finCount < 1)
        {
            throw regenError("Fin count must be at least one.", ["finCount"]);
        }

        const finPitch = definition.baseWidth / definition.finCount;
        if (finPitch <= definition.finThickness)
        {
            throw regenError("Fin thickness times fin count must leave a positive margin across the base width.",
                             ["finThickness", "finCount", "baseWidth"]);
        }

        const remainingTransform = getRemainderPatternTransform(context, { "references" : qNothing() });

        const halfLength = definition.baseLength / 2;
        const halfWidth = definition.baseWidth / 2;
        const baseTop = definition.baseThickness;

        const baseId = id + "base";
        fCuboid(context, baseId, {
                "corner1" : vector(-halfLength, -halfWidth, 0 * meter),
                "corner2" : vector(halfLength, halfWidth, baseTop)
        });

        // First fin sits half a pitch from the base edge, leaving the same
        // margin on both sides and a constant gap between neighbouring fins.
        const firstFinCenter = finPitch / 2 - halfWidth;
        const finId = id + "fin0";
        fCuboid(context, finId, {
                "corner1" : vector(-halfLength, firstFinCenter - definition.finThickness / 2, baseTop),
                "corner2" : vector(halfLength, firstFinCenter + definition.finThickness / 2,
                                   baseTop + definition.finHeight)
        });

        var finBodies = qCreatedBy(finId, EntityType.BODY);
        if (definition.finCount > 1)
        {
            var transforms = [];
            var instanceNames = [];
            for (var i = 1; i < definition.finCount; i += 1)
            {
                transforms = append(transforms, transform(vector(0 * meter, i * finPitch, 0 * meter)));
                instanceNames = append(instanceNames, "fin" ~ i);
            }

            const patternId = id + "finPattern";
            opPattern(context, patternId, {
                    "entities" : qCreatedBy(finId, EntityType.BODY),
                    "transforms" : transforms,
                    "instanceNames" : instanceNames
            });
            finBodies = qUnion([finBodies, qCreatedBy(patternId, EntityType.BODY)]);
        }

        // Fuse every new body in one union. Naming the base as a `target` instead of a
        // tool left the patterned fins unconsumed, and the studio reported eight
        // separate solids (observed in Onshape, 2026-12-10); a tools-only union merges.
        const allBodies = qUnion([qCreatedBy(baseId, EntityType.BODY), finBodies]);
        opBoolean(context, id + "fuse", {
                "tools" : allBodies,
                "operationType" : BooleanOperationType.UNION
        });

        transformResultIfNecessary(context, id, remainingTransform);
    });
