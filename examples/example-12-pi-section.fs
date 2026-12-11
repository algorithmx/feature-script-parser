FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// Parametric Pi-section beam with independent stroke depths.
//
// The Pi cross-section is drawn in the world XY plane and each stroke is extruded
// along +Z by its own depth from the base plane z = 0. The horizontal crossbar is
// wide in X and thin in Y at the top of the letter; the two vertical legs are thin
// in X and long in Y, inset from the crossbar ends so the crossbar end faces stay
// free, and they overlap the crossbar over its full thickness. The three boxes are
// merged with one tools-only UNION, and an optional end chamfer is applied to the
// free ends of every stroke before the union.

// Dialog bounds. The first unit entry sets the minimum, default and maximum; the
// later entries only override the default shown for that unit.
const CROSSBAR_WIDTH_BOUNDS = {
        (millimeter) : [20, 80, 300], (inch) : 3.15
} as LengthBoundSpec;
const CROSSBAR_THICKNESS_BOUNDS = {
        (millimeter) : [2, 10, 60], (inch) : 0.394
} as LengthBoundSpec;
const CROSSBAR_DEPTH_BOUNDS = {
        (millimeter) : [10, 40, 200], (inch) : 1.57
} as LengthBoundSpec;
const LEG_THICKNESS_BOUNDS = {
        (millimeter) : [2, 8, 40], (inch) : 0.315
} as LengthBoundSpec;
const LEG_LENGTH_BOUNDS = {
        (millimeter) : [20, 60, 300], (inch) : 2.36
} as LengthBoundSpec;
const INNER_GAP_BOUNDS = {
        (millimeter) : [5, 56, 300], (inch) : 2.2
} as LengthBoundSpec;
const LEFT_LEG_DEPTH_BOUNDS = {
        (millimeter) : [10, 30, 200], (inch) : 1.18
} as LengthBoundSpec;
const RIGHT_LEG_DEPTH_BOUNDS = {
        (millimeter) : [10, 20, 200], (inch) : 0.787
} as LengthBoundSpec;
const END_CHAMFER_BOUNDS = {
        (millimeter) : [0, 1, 5], (inch) : 0.0394
} as LengthBoundSpec;

annotation { "Feature Type Name" : "Pi-Section Beam",
        "Feature Type Description" : "Pi cross-section extruded along +Z with independent crossbar and leg depths, plus an optional end chamfer." }
export const piSectionBeam = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Crossbar width" }
        isLength(definition.crossbarWidth, CROSSBAR_WIDTH_BOUNDS);

        annotation { "Name" : "Crossbar thickness" }
        isLength(definition.crossbarThickness, CROSSBAR_THICKNESS_BOUNDS);

        annotation { "Name" : "Crossbar depth" }
        isLength(definition.crossbarDepth, CROSSBAR_DEPTH_BOUNDS);

        annotation { "Name" : "Leg thickness" }
        isLength(definition.legThickness, LEG_THICKNESS_BOUNDS);

        annotation { "Name" : "Leg length" }
        isLength(definition.legLength, LEG_LENGTH_BOUNDS);

        annotation { "Name" : "Inner gap" }
        isLength(definition.innerGap, INNER_GAP_BOUNDS);

        annotation { "Name" : "Left leg depth" }
        isLength(definition.leftLegDepth, LEFT_LEG_DEPTH_BOUNDS);

        annotation { "Name" : "Right leg depth" }
        isLength(definition.rightLegDepth, RIGHT_LEG_DEPTH_BOUNDS);

        annotation { "Name" : "End chamfer" }
        isLength(definition.endChamfer, END_CHAMFER_BOUNDS);
    }
    {
        const crossbarWidth = definition.crossbarWidth;
        const crossbarThickness = definition.crossbarThickness;
        const crossbarDepth = definition.crossbarDepth;
        const legThickness = definition.legThickness;
        const legLength = definition.legLength;
        const innerGap = definition.innerGap;
        const leftLegDepth = definition.leftLegDepth;
        const rightLegDepth = definition.rightLegDepth;
        const endChamfer = definition.endChamfer;

        if (crossbarWidth <= 0 * millimeter || crossbarThickness <= 0 * millimeter || crossbarDepth <= 0 * millimeter)
        {
            throw regenError("Crossbar width, thickness and depth must be greater than zero.",
                    ["crossbarWidth", "crossbarThickness", "crossbarDepth"]);
        }
        if (legThickness <= 0 * millimeter || legLength <= 0 * millimeter || innerGap <= 0 * millimeter)
        {
            throw regenError("Leg thickness, leg length and inner gap must be greater than zero.",
                    ["legThickness", "legLength", "innerGap"]);
        }
        if (leftLegDepth <= 0 * millimeter || rightLegDepth <= 0 * millimeter)
        {
            throw regenError("Left and right leg depths must be greater than zero.",
                    ["leftLegDepth", "rightLegDepth"]);
        }
        if (endChamfer < 0 * millimeter)
        {
            throw regenError("End chamfer must not be negative.", ["endChamfer"]);
        }

        const halfWidth = crossbarWidth / 2;
        const halfGap = innerGap / 2;
        const endOverhang = halfWidth - halfGap - legThickness;

        // The legs are inset from the crossbar ends by `endOverhang` on each side,
        // which keeps the crossbar end faces free for the chamfer and leaves the
        // clear inner gap between the legs.
        if (endOverhang <= 0 * millimeter)
        {
            throw regenError("The legs must fit inside the crossbar width with a positive end margin.",
                    ["crossbarWidth", "innerGap", "legThickness"]);
        }
        if (legLength <= crossbarThickness)
        {
            throw regenError("Leg length must exceed the crossbar thickness so the legs protrude below the crossbar.",
                    ["legLength", "crossbarThickness"]);
        }
        if (!tolerantEqualsZero(endChamfer))
        {
            if (endChamfer >= endOverhang)
            {
                throw regenError("End chamfer must be smaller than the crossbar end overhang.",
                        ["endChamfer", "crossbarWidth", "innerGap", "legThickness"]);
            }
            if (endChamfer >= crossbarThickness / 2 || endChamfer >= crossbarDepth / 2)
            {
                throw regenError("End chamfer must be less than half the crossbar thickness and half the crossbar depth.",
                        ["endChamfer", "crossbarThickness", "crossbarDepth"]);
            }
            if (endChamfer >= legThickness / 2 || endChamfer >= leftLegDepth / 2 || endChamfer >= rightLegDepth / 2)
            {
                throw regenError("End chamfer must be less than half the leg thickness and half each leg depth.",
                        ["endChamfer", "legThickness", "leftLegDepth", "rightLegDepth"]);
            }
            if (endChamfer >= legLength)
            {
                throw regenError("End chamfer must be smaller than the leg length.",
                        ["endChamfer", "legLength"]);
            }
        }

        // Crossbar stroke: wide in X, thin in Y, sitting on the base plane z = 0.
        fCuboid(context, id + "crossbar", {
                "corner1" : vector(-halfWidth, 0 * meter, 0 * meter),
                "corner2" : vector(halfWidth, crossbarThickness, crossbarDepth)
        });

        // Leg strokes: thin in X, long in Y, tops flush with the crossbar top face
        // so they overlap the crossbar over its full thickness. Each leg carries
        // its own depth, which is the point of the example.
        fCuboid(context, id + "leftLeg", {
                "corner1" : vector(-halfGap - legThickness, crossbarThickness - legLength, 0 * meter),
                "corner2" : vector(-halfGap, crossbarThickness, leftLegDepth)
        });
        fCuboid(context, id + "rightLeg", {
                "corner1" : vector(halfGap, crossbarThickness - legLength, 0 * meter),
                "corner2" : vector(halfGap + legThickness, crossbarThickness, rightLegDepth)
        });

        // Chamfer the free-end edges of each stroke while they are still separate
        // bodies, before the union. The crossbar end faces at X = +/- halfWidth and
        // the leg bottom faces at Y = crossbarThickness - legLength are the free
        // ends; the leg tops are buried in the crossbar.
        if (!tolerantEqualsZero(endChamfer))
        {
            const crossbarEndEdges = qUnion([
                    qCoincidesWithPlane(qCreatedBy(id + "crossbar", EntityType.EDGE),
                            plane(vector(halfWidth, 0 * meter, 0 * meter), X_DIRECTION)),
                    qCoincidesWithPlane(qCreatedBy(id + "crossbar", EntityType.EDGE),
                            plane(vector(-halfWidth, 0 * meter, 0 * meter), X_DIRECTION))
            ]);
            opChamfer(context, id + "crossbarChamfer", {
                    "entities" : crossbarEndEdges,
                    "chamferType" : ChamferType.EQUAL_OFFSETS,
                    "width" : endChamfer
            });

            const legBottomPlane = plane(vector(0 * meter, crossbarThickness - legLength, 0 * meter), Y_DIRECTION);
            opChamfer(context, id + "leftLegChamfer", {
                    "entities" : qCoincidesWithPlane(qCreatedBy(id + "leftLeg", EntityType.EDGE), legBottomPlane),
                    "chamferType" : ChamferType.EQUAL_OFFSETS,
                    "width" : endChamfer
            });
            opChamfer(context, id + "rightLegChamfer", {
                    "entities" : qCoincidesWithPlane(qCreatedBy(id + "rightLeg", EntityType.EDGE), legBottomPlane),
                    "chamferType" : ChamferType.EQUAL_OFFSETS,
                    "width" : endChamfer
            });
        }

        // One tools-only union merges the three overlapping strokes into a new body.
        // No target is selected, so no pre-existing material is consumed. Do not
        // query qCreatedBy on the union id: a tools-only UNION keeps the identity
        // of the first tool in its query.
        opBoolean(context, id + "union", {
                "tools" : qUnion([
                        qCreatedBy(id + "crossbar", EntityType.BODY),
                        qCreatedBy(id + "leftLeg", EntityType.BODY),
                        qCreatedBy(id + "rightLeg", EntityType.BODY)
                ]),
                "operationType" : BooleanOperationType.UNION
        });
    });
