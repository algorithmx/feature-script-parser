FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// Parametric H-section beam with independent stroke depths.
//
// The H cross-section is drawn in the world XY plane and each stroke is extruded
// along +Z by its own depth from the base plane z = 0. Two upright strokes (long
// in Y, thin in X) stand at the left and right extremes; one crossbar stroke (long
// in X, thin in Y) is centered on `crossbarPosition` and spans the full distance
// between the uprights' outer faces. The three boxes are merged with one tools-only
// UNION. An optional end chamfer on the uprights' free ends is skipped when zero.

// Dialog bounds. The first unit entry sets the minimum, default and maximum.
const OVERALL_HEIGHT_BOUNDS =
{
    (millimeter) : [20, 100, 400],
    (inch) : 4
} as LengthBoundSpec;
const UPRIGHT_THICKNESS_BOUNDS =
{
    (millimeter) : [1, 10, 60],
    (inch) : 0.4
} as LengthBoundSpec;
const LEFT_UPRIGHT_DEPTH_BOUNDS =
{
    (millimeter) : [5, 60, 200],
    (inch) : 2.4
} as LengthBoundSpec;
const RIGHT_UPRIGHT_DEPTH_BOUNDS =
{
    (millimeter) : [5, 80, 200],
    (inch) : 3.15
} as LengthBoundSpec;
const CROSSBAR_WIDTH_BOUNDS =
{
    (millimeter) : [30, 120, 400],
    (inch) : 5
} as LengthBoundSpec;
const CROSSBAR_THICKNESS_BOUNDS =
{
    (millimeter) : [2, 8, 60],
    (inch) : 0.3
} as LengthBoundSpec;
const CROSSBAR_POSITION_BOUNDS =
{
    (millimeter) : [-150, 0, 150],
    (inch) : 0
} as LengthBoundSpec;
const CROSSBAR_DEPTH_BOUNDS =
{
    (millimeter) : [5, 40, 200],
    (inch) : 1.6
} as LengthBoundSpec;
const END_CHAMFER_BOUNDS =
{
    (millimeter) : [0, 1, 5],
    (inch) : 0.04
} as LengthBoundSpec;

annotation { "Feature Type Name" : "H-Section Beam",
        "Feature Type Description" : "H cross-section extruded along +Z with independent upright and crossbar depths, plus an optional end chamfer." }
export const hSectionBeam = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Overall height" }
        isLength(definition.overallHeight, OVERALL_HEIGHT_BOUNDS);

        annotation { "Name" : "Upright thickness" }
        isLength(definition.uprightThickness, UPRIGHT_THICKNESS_BOUNDS);

        annotation { "Name" : "Left upright depth" }
        isLength(definition.leftUprightDepth, LEFT_UPRIGHT_DEPTH_BOUNDS);

        annotation { "Name" : "Right upright depth" }
        isLength(definition.rightUprightDepth, RIGHT_UPRIGHT_DEPTH_BOUNDS);

        annotation { "Name" : "Crossbar width" }
        isLength(definition.crossbarWidth, CROSSBAR_WIDTH_BOUNDS);

        annotation { "Name" : "Crossbar thickness" }
        isLength(definition.crossbarThickness, CROSSBAR_THICKNESS_BOUNDS);

        annotation { "Name" : "Crossbar position" }
        isLength(definition.crossbarPosition, CROSSBAR_POSITION_BOUNDS);

        annotation { "Name" : "Crossbar depth" }
        isLength(definition.crossbarDepth, CROSSBAR_DEPTH_BOUNDS);

        annotation { "Name" : "End chamfer" }
        isLength(definition.endChamfer, END_CHAMFER_BOUNDS);
    }
    {
        const overallHeight = definition.overallHeight;
        const uprightThickness = definition.uprightThickness;
        const leftUprightDepth = definition.leftUprightDepth;
        const rightUprightDepth = definition.rightUprightDepth;
        const crossbarWidth = definition.crossbarWidth;
        const crossbarThickness = definition.crossbarThickness;
        const crossbarPosition = definition.crossbarPosition;
        const crossbarDepth = definition.crossbarDepth;
        const endChamfer = definition.endChamfer;

        if (overallHeight <= 0 * millimeter)
        {
            throw regenError("Overall height must be greater than zero.", ["overallHeight"]);
        }
        if (uprightThickness <= 0 * millimeter)
        {
            throw regenError("Upright thickness must be greater than zero.", ["uprightThickness"]);
        }
        if (leftUprightDepth <= 0 * millimeter)
        {
            throw regenError("Left upright depth must be greater than zero.", ["leftUprightDepth"]);
        }
        if (rightUprightDepth <= 0 * millimeter)
        {
            throw regenError("Right upright depth must be greater than zero.", ["rightUprightDepth"]);
        }
        if (crossbarWidth <= 0 * millimeter || crossbarThickness <= 0 * millimeter || crossbarDepth <= 0 * millimeter)
        {
            throw regenError("Crossbar width, thickness and depth must be greater than zero.",
                    ["crossbarWidth", "crossbarThickness", "crossbarDepth"]);
        }
        if (crossbarWidth <= 2 * uprightThickness)
        {
            throw regenError("Crossbar width must be greater than twice the upright thickness so a gap remains between the uprights.",
                    ["crossbarWidth", "uprightThickness"]);
        }
        if (crossbarPosition - crossbarThickness / 2 <= -overallHeight / 2 ||
            crossbarPosition + crossbarThickness / 2 >= overallHeight / 2)
        {
            throw regenError("Crossbar must stay inside the uprights' Y range with margin.",
                    ["crossbarPosition", "crossbarThickness", "overallHeight"]);
        }
        if (endChamfer < 0 * millimeter)
        {
            throw regenError("End chamfer must not be negative.", ["endChamfer"]);
        }
        if (!tolerantEqualsZero(endChamfer))
        {
            if (endChamfer >= uprightThickness / 2 || endChamfer >= leftUprightDepth / 2 || endChamfer >= rightUprightDepth / 2)
            {
                throw regenError("End chamfer must be less than half the upright thickness and half each upright depth.",
                        ["endChamfer", "uprightThickness", "leftUprightDepth", "rightUprightDepth"]);
            }
        }

        const halfHeight = overallHeight / 2;
        const halfWidth = crossbarWidth / 2;
        const leftOuterX = -halfWidth;
        const leftInnerX = -halfWidth + uprightThickness;
        const rightInnerX = halfWidth - uprightThickness;
        const rightOuterX = halfWidth;

        // Left upright stroke: thin in X, long in Y, extruded along +Z by its own depth.
        fCuboid(context, id + "leftUpright", {
                "corner1" : vector(leftOuterX, -halfHeight, 0 * meter),
                "corner2" : vector(leftInnerX, halfHeight, leftUprightDepth)
        });

        // Right upright stroke: independent depth, same Y extent.
        fCuboid(context, id + "rightUpright", {
                "corner1" : vector(rightInnerX, -halfHeight, 0 * meter),
                "corner2" : vector(rightOuterX, halfHeight, rightUprightDepth)
        });

        // Crossbar stroke: long in X, thin in Y, centered on crossbarPosition.
        fCuboid(context, id + "crossbar", {
                "corner1" : vector(leftOuterX, crossbarPosition - crossbarThickness / 2, 0 * meter),
                "corner2" : vector(rightOuterX, crossbarPosition + crossbarThickness / 2, crossbarDepth)
        });

        // Chamfer the free-end edges of each upright before the union. Both Y ends
        // of each upright are free; the crossbar's X ends are fused to the uprights.
        if (!tolerantEqualsZero(endChamfer))
        {
            const negativeYPlane = plane(vector(0 * meter, -halfHeight, 0 * meter), Y_DIRECTION);
            const positiveYPlane = plane(vector(0 * meter, halfHeight, 0 * meter), Y_DIRECTION);

            opChamfer(context, id + "leftUprightChamfer", {
                    "entities" : qUnion([
                            qCoincidesWithPlane(qCreatedBy(id + "leftUpright", EntityType.EDGE), negativeYPlane),
                            qCoincidesWithPlane(qCreatedBy(id + "leftUpright", EntityType.EDGE), positiveYPlane)
                    ]),
                    "chamferType" : ChamferType.EQUAL_OFFSETS,
                    "width" : endChamfer
            });

            opChamfer(context, id + "rightUprightChamfer", {
                    "entities" : qUnion([
                            qCoincidesWithPlane(qCreatedBy(id + "rightUpright", EntityType.EDGE), negativeYPlane),
                            qCoincidesWithPlane(qCreatedBy(id + "rightUpright", EntityType.EDGE), positiveYPlane)
                    ]),
                    "chamferType" : ChamferType.EQUAL_OFFSETS,
                    "width" : endChamfer
            });
        }

        // One tools-only union merges the three overlapping strokes into a new body.
        // No target is selected, so no pre-existing material is consumed. A tools-only
        // UNION keeps the first tool's identity, so never query qCreatedBy on the union id.
        opBoolean(context, id + "union", {
                "tools" : qUnion([
                        qCreatedBy(id + "leftUpright", EntityType.BODY),
                        qCreatedBy(id + "rightUpright", EntityType.BODY),
                        qCreatedBy(id + "crossbar", EntityType.BODY)
                ]),
                "operationType" : BooleanOperationType.UNION
        });
    });
