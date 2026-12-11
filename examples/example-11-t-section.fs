FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// Parametric T-section beam with independent stroke depths.
//
// The T cross-section is drawn in the world XY plane and each stroke is extruded
// along +Z by its own depth from the base plane z = 0. The horizontal crossbar is
// wide in X and thin in Y; the vertical web is thin in X and long in Y, centered on
// the crossbar's X mid-plane so the two boxes overlap. The two boxes are merged
// with one tools-only UNION. An optional end chamfer is applied to the free-end
// edges of each stroke before the union, and is skipped when it is tolerantly zero.

// Dialog bounds. The first unit entry sets the minimum, default and maximum; the
// later entries only override the default shown for that unit.
const CROSSBAR_WIDTH_BOUNDS =
{
    (millimeter) : [20, 80, 300],
    (inch) : 3.15
} as LengthBoundSpec;

const CROSSBAR_THICKNESS_BOUNDS =
{
    (millimeter) : [2, 10, 60],
    (inch) : 0.394
} as LengthBoundSpec;

const CROSSBAR_DEPTH_BOUNDS =
{
    (millimeter) : [10, 40, 200],
    (inch) : 1.57
} as LengthBoundSpec;

const WEB_LENGTH_BOUNDS =
{
    (millimeter) : [20, 60, 300],
    (inch) : 2.36
} as LengthBoundSpec;

const WEB_THICKNESS_BOUNDS =
{
    (millimeter) : [2, 8, 40],
    (inch) : 0.315
} as LengthBoundSpec;

const WEB_DEPTH_BOUNDS =
{
    (millimeter) : [10, 30, 200],
    (inch) : 1.18
} as LengthBoundSpec;

const END_CHAMFER_BOUNDS =
{
    (millimeter) : [0, 1, 5],
    (inch) : 0.0394
} as LengthBoundSpec;

annotation { "Feature Type Name" : "T-Section Beam",
        "Feature Type Description" : "T cross-section extruded along +Z with independent crossbar and web depths, plus an optional end chamfer." }
export const tSectionBeam = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Crossbar width" }
        isLength(definition.crossbarWidth, CROSSBAR_WIDTH_BOUNDS);

        annotation { "Name" : "Crossbar thickness" }
        isLength(definition.crossbarThickness, CROSSBAR_THICKNESS_BOUNDS);

        annotation { "Name" : "Crossbar depth" }
        isLength(definition.crossbarDepth, CROSSBAR_DEPTH_BOUNDS);

        annotation { "Name" : "Web length" }
        isLength(definition.webLength, WEB_LENGTH_BOUNDS);

        annotation { "Name" : "Web thickness" }
        isLength(definition.webThickness, WEB_THICKNESS_BOUNDS);

        annotation { "Name" : "Web depth" }
        isLength(definition.webDepth, WEB_DEPTH_BOUNDS);

        annotation { "Name" : "End chamfer" }
        isLength(definition.endChamfer, END_CHAMFER_BOUNDS);
    }
    {
        const crossbarWidth = definition.crossbarWidth;
        const crossbarThickness = definition.crossbarThickness;
        const crossbarDepth = definition.crossbarDepth;
        const webLength = definition.webLength;
        const webThickness = definition.webThickness;
        const webDepth = definition.webDepth;
        const endChamfer = definition.endChamfer;

        if (crossbarWidth <= 0 * millimeter || crossbarThickness <= 0 * millimeter || crossbarDepth <= 0 * millimeter)
        {
            throw regenError("Crossbar width, thickness and depth must be greater than zero.",
                    ["crossbarWidth", "crossbarThickness", "crossbarDepth"]);
        }
        if (webLength <= 0 * millimeter || webThickness <= 0 * millimeter || webDepth <= 0 * millimeter)
        {
            throw regenError("Web length, thickness and depth must be greater than zero.",
                    ["webLength", "webThickness", "webDepth"]);
        }
        if (webThickness > crossbarWidth)
        {
            throw regenError("Web thickness must not exceed the crossbar width.",
                    ["webThickness", "crossbarWidth"]);
        }
        if (endChamfer < 0 * millimeter)
        {
            throw regenError("End chamfer must not be negative.", ["endChamfer"]);
        }
        if (!tolerantEqualsZero(endChamfer))
        {
            if (endChamfer >= crossbarThickness / 2 || endChamfer >= crossbarDepth / 2)
            {
                throw regenError("End chamfer must be less than half the crossbar thickness and half the crossbar depth.",
                        ["endChamfer", "crossbarThickness", "crossbarDepth"]);
            }
            if (endChamfer >= webThickness / 2 || endChamfer >= webDepth / 2)
            {
                throw regenError("End chamfer must be less than half the web thickness and half the web depth.",
                        ["endChamfer", "webThickness", "webDepth"]);
            }
        }

        const halfCrossbarWidth = crossbarWidth / 2;
        const halfWebThickness = webThickness / 2;

        // Crossbar stroke: wide in X, thin in Y, sitting on the base plane z = 0.
        fCuboid(context, id + "crossbar", {
                "corner1" : vector(-halfCrossbarWidth, 0 * meter, 0 * meter),
                "corner2" : vector(halfCrossbarWidth, crossbarThickness, crossbarDepth)
        });

        // Web stroke: thin in X, long in Y, centered on the crossbar's X
        // mid-plane. Its top face lies on the crossbar's Y mid-plane, so the two
        // boxes overlap over the lower half of the crossbar.
        fCuboid(context, id + "web", {
                "corner1" : vector(-halfWebThickness, -webLength, 0 * meter),
                "corner2" : vector(halfWebThickness, crossbarThickness / 2, webDepth)
        });

        // Chamfer the free-end edges of each stroke while they are still
        // separate bodies, before the union.
        if (!tolerantEqualsZero(endChamfer))
        {
            const crossbarEndEdges = qUnion([
                    qCoincidesWithPlane(qCreatedBy(id + "crossbar", EntityType.EDGE),
                            plane(vector(halfCrossbarWidth, 0 * meter, 0 * meter), X_DIRECTION)),
                    qCoincidesWithPlane(qCreatedBy(id + "crossbar", EntityType.EDGE),
                            plane(vector(-halfCrossbarWidth, 0 * meter, 0 * meter), X_DIRECTION))
            ]);
            opChamfer(context, id + "crossbarChamfer", {
                    "entities" : crossbarEndEdges,
                    "chamferType" : ChamferType.EQUAL_OFFSETS,
                    "width" : endChamfer
            });

            const webEndEdges = qCoincidesWithPlane(qCreatedBy(id + "web", EntityType.EDGE),
                    plane(vector(0 * meter, -webLength, 0 * meter), Y_DIRECTION));
            opChamfer(context, id + "webChamfer", {
                    "entities" : webEndEdges,
                    "chamferType" : ChamferType.EQUAL_OFFSETS,
                    "width" : endChamfer
            });
        }

        // One tools-only union merges the two overlapping strokes into a new body.
        // No target is selected, so no pre-existing material is consumed. Do not
        // query qCreatedBy on the union id: a tools-only UNION keeps the identity
        // of the first tool in its query.
        opBoolean(context, id + "union", {
                "tools" : qUnion([
                        qCreatedBy(id + "crossbar", EntityType.BODY),
                        qCreatedBy(id + "web", EntityType.BODY)
                ]),
                "operationType" : BooleanOperationType.UNION
        });
    });
